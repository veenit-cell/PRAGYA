//! Authentication, Argon2id password verification, and HMAC-signed session tokens (Phase 3).

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::http::HeaderMap;
use hmac::{Hmac, Mac};
use rand::rngs::OsRng;
use sha2::Sha256;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

pub const SESSION_COOKIE_NAME: &str = "pragya_session";
pub const CSRF_COOKIE_NAME: &str = "pragya_csrf";
pub const DEVICE_COOKIE_NAME: &str = "pragya_device";
pub const SESSION_TTL_SECONDS: i64 = 8 * 60 * 60;

/// Hash a password with Argon2id using a random cryptographic salt.
pub fn hash_password(password: &str) -> Result<String, String> {
    let salt = SaltString::generate(&mut OsRng);
    Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map(|h| h.to_string())
        .map_err(|e| format!("Argon2id hashing failed: {e}"))
}

/// Verify a cleartext password against a stored Argon2id PHC hash string.
pub fn verify_password(password: &str, stored_hash: &str) -> bool {
    let Ok(parsed) = PasswordHash::new(stored_hash) else {
        return false;
    };
    Argon2::default()
        .verify_password(password.as_bytes(), &parsed)
        .is_ok()
}

/// Sign a PostgreSQL session UUID with HMAC-SHA256 (`<uuid>.<hex_sig>`).
pub fn sign_session_id(tenant_id: Uuid, session_id: Uuid, key: &[u8; 32]) -> String {
    let id_str = format!("{tenant_id}.{session_id}");
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts 32-byte key");
    mac.update(id_str.as_bytes());
    let sig = hex::encode(mac.finalize().into_bytes());
    format!("{id_str}.{sig}")
}

/// Verify a signed session cookie value and return its tenant and session UUIDs.
pub fn verify_session_token(token: &str, key: &[u8; 32]) -> Option<(Uuid, Uuid)> {
    let (id_str, sig_hex) = token.trim().rsplit_once('.')?;
    let (tenant, session) = id_str.split_once('.')?;
    let tenant_id = Uuid::parse_str(tenant).ok()?;
    let session_id = Uuid::parse_str(session).ok()?;
    let sig_bytes = hex::decode(sig_hex).ok()?;
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts 32-byte key");
    mac.update(id_str.as_bytes());
    mac.verify_slice(&sig_bytes).ok()?;
    Some((tenant_id, session_id))
}

/// Generate a CSRF token that can only be valid for one tenant-bound session.
pub fn generate_csrf_token(tenant_id: Uuid, session_id: Uuid, key: &[u8; 32]) -> String {
    let payload = format!("pragya-csrf-v1:{tenant_id}:{session_id}");
    let mut mac = HmacSha256::new_from_slice(key).expect("HMAC accepts 32-byte key");
    mac.update(payload.as_bytes());
    hex::encode(mac.finalize().into_bytes())
}

/// Verify a CSRF token against the authenticated tenant and server-side session.
pub fn verify_csrf_token(
    token: &str,
    tenant_id: Uuid,
    session_id: Uuid,
    key: &[u8; 32],
) -> bool {
    constant_time_eq(token, &generate_csrf_token(tenant_id, session_id, key))
}

/// Extract a named cookie from HTTP `Cookie` headers.
pub fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for header_val in headers.get_all(axum::http::header::COOKIE) {
        let Ok(raw) = header_val.to_str() else {
            continue;
        };
        for part in raw.split(';') {
            let trimmed = part.trim();
            if let Some((k, v)) = trimmed.split_once('=') {
                if k.trim() == name && !v.trim().is_empty() {
                    return Some(v.trim().to_string());
                }
            }
        }
    }
    None
}

/// Constant-time string comparison for CSRF token verification.
pub fn constant_time_eq(a: &str, b: &str) -> bool {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return false;
    }
    let mut diff = 0u8;
    for (&x, &y) in ab.iter().zip(bb.iter()) {
        diff |= x ^ y;
    }
    diff == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn argon2_hash_and_verify_roundtrip() {
        let hash = hash_password("Synthetic-Test-Pass-2026!").expect("hash");
        assert!(verify_password("Synthetic-Test-Pass-2026!", &hash));
        assert!(!verify_password("wrong-password", &hash));
        assert!(!verify_password(
            "anything",
            "$argon2id$v=19$m=19456,t=2,p=1$SEED_DISABLED_LOGIN"
        ));
    }

    #[test]
    fn session_token_sign_and_verify() {
        let key = [0x55; 32];
        let sid = Uuid::new_v4();
        let tenant = Uuid::new_v4();
        let token = sign_session_id(tenant, sid, &key);
        assert_eq!(verify_session_token(&token, &key), Some((tenant, sid)));
        assert_eq!(verify_session_token(&token, &[0x99; 32]), None);
        assert_eq!(verify_session_token("invalid.token", &key), None);
    }

    #[test]
    fn csrf_check_rejects_missing_or_mismatched_credentials() {
        assert!(constant_time_eq("token", "token"));
        assert!(!constant_time_eq("token", "other"));
        assert!(!constant_time_eq("token", ""));

        let key = [0x31; 32];
        let tenant = Uuid::new_v4();
        let session = Uuid::new_v4();
        let token = generate_csrf_token(tenant, session, &key);
        assert!(verify_csrf_token(&token, tenant, session, &key));
        assert!(!verify_csrf_token(&token, tenant, Uuid::new_v4(), &key));
        assert!(!verify_csrf_token(&token, Uuid::new_v4(), session, &key));
    }
}
