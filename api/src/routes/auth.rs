use axum::{
    extract::State,
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::IntoResponse,
    Json,
};
use chrono::{DateTime, Duration, Utc};
use hmac::Mac;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use uuid::Uuid;

use crate::{
    auth::{
        constant_time_eq, extract_cookie, generate_csrf_token, sign_session_id, verify_csrf_token,
        verify_password, verify_session_token, CSRF_COOKIE_NAME, DEVICE_COOKIE_NAME, SESSION_COOKIE_NAME,
        SESSION_TTL_SECONDS,
    },
    error::ApiError,
    policy::ActorContext,
    AppState,
};

#[derive(Deserialize)]
pub struct LoginRequest {
    pub tenant_slug: String,
    pub email: String,
    pub password: String,
    pub device_token: String,
}

#[derive(Serialize)]
pub struct LoginResponse {
    pub authenticated: bool,
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub team_id: Option<Uuid>,
    pub role: String,
    pub expires_at: DateTime<Utc>,
}

#[derive(Serialize)]
pub struct SessionResponse {
    pub authenticated: bool,
    pub user_id: Uuid,
    pub tenant_id: Uuid,
    pub team_id: Option<Uuid>,
    pub role: String,
    pub expires_at: DateTime<Utc>,
}

fn validate_login_request(req: &LoginRequest) -> Result<(), ApiError> {
    let tenant_slug = req.tenant_slug.trim();
    let email = req.email.trim();
    if tenant_slug.is_empty()
        || tenant_slug.len() > 128
        || email.is_empty()
        || email.len() > 254
        || req.password.is_empty()
        || req.password.len() > 1024
        || req.device_token.is_empty()
    {
        return Err(ApiError::Validation(
            "Staff email and password are required".to_string(),
        ));
    }
    if req.device_token.len() != 64 || hex::decode(&req.device_token).map(|v| v.len()).ok() != Some(32) {
        return Err(ApiError::Validation("Enrolled device token is invalid".to_string()));
    }
    Ok(())
}

/// `POST /auth/login` — verify Argon2id password, enrolled device, and create PostgreSQL session.
pub async fn login(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<LoginRequest>,
) -> Result<impl IntoResponse, ApiError> {
    validate_login_request(&req)?;
    let tenant_slug = req.tenant_slug.trim();
    let email = req.email.trim();

    let pool = state.db.as_ref().ok_or(ApiError::DatabaseUnavailable)?;
    let source_ip = approved_source_ip(&headers)?;
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    sqlx::query("DELETE FROM login_rate_limits WHERE window_started_at < now() - interval '1 day'")
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    if !increment_login_rate_limit(
        &mut tx,
        email,
        &source_ip,
        &state.session_signing_key,
    )
    .await?
    {
        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        return Err(ApiError::TooManyRequests);
    }

    let tenant_id = sqlx::query_scalar::<_, Uuid>("SELECT id FROM tenants WHERE slug = $1")
        .bind(tenant_slug)
        .fetch_optional(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?
        .ok_or_else(|| ApiError::Unauthorized);
    let tenant_id = match tenant_id {
        Ok(tenant_id) => tenant_id,
        Err(error) => {
            tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
            return Err(error);
        }
    };

    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    let user = sqlx::query_as::<_, (Uuid, Uuid, Option<Uuid>, String, String, bool)>(
        "SELECT id, tenant_id, team_id, role, password_hash, active
         FROM users
         WHERE tenant_id = $1 AND lower(email) = lower($2)
         LIMIT 1",
    )
    .bind(tenant_id)
    .bind(email)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;

    let Some((user_id, tenant_id, team_id, role, password_hash, active)) = user else {
        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        return Err(ApiError::Unauthorized);
    };

    if !active || !verify_password(&req.password, &password_hash) {
        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        return Err(ApiError::Unauthorized);
    }

    let device_fingerprint = format!(
        "sha256:{}",
        hex::encode(Sha256::digest(req.device_token.as_bytes()))
    );
    let device_id = sqlx::query_scalar::<_, Uuid>(
        "SELECT id
         FROM devices
         WHERE tenant_id = $1 AND user_id = $2 AND certificate_fingerprint = $3
           AND status = 'enrolled' AND revoked_at IS NULL
         LIMIT 1",
    )
    .bind(tenant_id)
    .bind(user_id)
    .bind(device_fingerprint)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;

    let Some(device_id) = device_id else {
        tx.commit().await.map_err(|_| ApiError::DatabaseUnavailable)?;
        return Err(ApiError::Forbidden("enrolled office device required"));
    };

    reset_login_rate_limits(&mut tx, email, &source_ip, &state.session_signing_key).await?;

    // A successful sign-in replaces the browser's previous server-side session.
    if let Some(previous) = extract_cookie(&headers, SESSION_COOKIE_NAME)
        .and_then(|token| verify_session_token(&token, &state.session_signing_key))
    {
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(previous.0.to_string())
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
        sqlx::query(
            "UPDATE sessions SET revoked_at = now()
             WHERE id = $1 AND tenant_id = $2 AND revoked_at IS NULL",
        )
        .bind(previous.1)
        .bind(previous.0)
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
        sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
            .bind(tenant_id.to_string())
            .execute(&mut *tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
    }

    let session_id = Uuid::new_v4();
    let expiry = Utc::now() + Duration::seconds(SESSION_TTL_SECONDS);

    sqlx::query(
        "INSERT INTO sessions (id, tenant_id, user_id, device_id, source_cidr, expiry)
         VALUES ($1, $2, $3, $4, $5, $6)",
    )
    .bind(session_id)
    .bind(tenant_id)
    .bind(user_id)
    .bind(device_id)
    .bind(format!("{source_ip}/32"))
    .bind(expiry.clone())
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;

    tx.commit()
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    let signed_session = sign_session_id(tenant_id, session_id, &state.session_signing_key);
    let csrf_token = generate_csrf_token(tenant_id, session_id, &state.session_signing_key);

    let session_cookie = format!(
        "{SESSION_COOKIE_NAME}={signed_session}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age={SESSION_TTL_SECONDS}"
    );
    let csrf_cookie = format!(
        "{CSRF_COOKIE_NAME}={csrf_token}; Path=/; Secure; SameSite=Lax; Max-Age={SESSION_TTL_SECONDS}"
    );

    let mut headers = HeaderMap::new();
    headers.append(
        header::SET_COOKIE,
        HeaderValue::from_str(&session_cookie).map_err(|_| ApiError::Config)?,
    );
    headers.append(
        header::SET_COOKIE,
        HeaderValue::from_str(&csrf_cookie).map_err(|_| ApiError::Config)?,
    );
    let device_cookie = format!(
        "{DEVICE_COOKIE_NAME}={}; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age={SESSION_TTL_SECONDS}",
        req.device_token
    );
    headers.append(
        header::SET_COOKIE,
        HeaderValue::from_str(&device_cookie).map_err(|_| ApiError::Config)?,
    );

    Ok((
        StatusCode::OK,
        headers,
        Json(LoginResponse {
            authenticated: true,
            user_id,
            tenant_id,
            team_id,
            role,
            expires_at: expiry,
        }),
    ))
}

/// `POST /auth/logout` — revoke PostgreSQL session and clear cookies.
pub async fn logout(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<impl IntoResponse, ApiError> {
    let token = extract_cookie(&headers, SESSION_COOKIE_NAME).ok_or(ApiError::Unauthorized)?;
    let (tenant_id, session_id) =
        verify_session_token(&token, &state.session_signing_key).ok_or(ApiError::Unauthorized)?;

    let csrf_cookie = extract_cookie(&headers, CSRF_COOKIE_NAME)
        .ok_or(ApiError::Forbidden("CSRF token required"))?;
    let csrf_header = headers
        .get("x-csrf-token")
        .and_then(|v| v.to_str().ok())
        .filter(|value| !value.is_empty())
        .ok_or(ApiError::Forbidden("CSRF token required"))?;
    if !constant_time_eq(&csrf_cookie, csrf_header)
        || !verify_csrf_token(
            &csrf_cookie,
            tenant_id,
            session_id,
            &state.session_signing_key,
        )
    {
        return Err(ApiError::Forbidden("invalid CSRF token"));
    }

    let pool = state.db.as_ref().ok_or(ApiError::DatabaseUnavailable)?;
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    sqlx::query(
        "UPDATE sessions SET revoked_at = now()
         WHERE id = $1 AND tenant_id = $2 AND revoked_at IS NULL",
    )
    .bind(session_id)
    .bind(tenant_id)
    .execute(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?;

    tx.commit()
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    let mut out_headers = HeaderMap::new();
    out_headers.append(
        header::SET_COOKIE,
        HeaderValue::from_static(
            "pragya_session=; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=0",
        ),
    );
    out_headers.append(
        header::SET_COOKIE,
        HeaderValue::from_static("pragya_csrf=; Path=/; Secure; SameSite=Lax; Max-Age=0"),
    );
    out_headers.append(
        header::SET_COOKIE,
        HeaderValue::from_static(
            "pragya_device=; Path=/; HttpOnly; Secure; SameSite=Lax; Max-Age=0",
        ),
    );

    Ok((StatusCode::NO_CONTENT, out_headers))
}

/// `GET /auth/me` — return the verified actor and the current server session expiry.
pub async fn current_session(
    State(state): State<AppState>,
    actor: ActorContext,
    headers: HeaderMap,
) -> Result<Json<SessionResponse>, ApiError> {
    let token = extract_cookie(&headers, SESSION_COOKIE_NAME).ok_or(ApiError::Unauthorized)?;
    let (tenant_id, session_id) =
        verify_session_token(&token, &state.session_signing_key).ok_or(ApiError::Unauthorized)?;
    if tenant_id != actor.tenant_id {
        return Err(ApiError::Unauthorized);
    }

    let pool = state.db.as_ref().ok_or(ApiError::Unauthorized)?;
    let mut tx = pool
        .begin()
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    sqlx::query("SELECT set_config('app.current_tenant_id', $1, true)")
        .bind(tenant_id.to_string())
        .execute(&mut *tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
    let expires_at = sqlx::query_scalar::<_, DateTime<Utc>>(
        "SELECT expiry FROM sessions
         WHERE id = $1 AND tenant_id = $2 AND user_id = $3
           AND revoked_at IS NULL AND expiry > now()",
    )
    .bind(session_id)
    .bind(tenant_id)
    .bind(actor.user_id)
    .fetch_optional(&mut *tx)
    .await
    .map_err(|_| ApiError::DatabaseUnavailable)?
    .ok_or(ApiError::Unauthorized)?;
    tx.commit()
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;

    Ok(Json(SessionResponse {
        authenticated: true,
        user_id: actor.user_id,
        tenant_id: actor.tenant_id,
        team_id: actor.team_id,
        role: actor.role.as_str().to_string(),
        expires_at,
    }))
}

pub fn approved_source_ip(headers: &HeaderMap) -> Result<std::net::IpAddr, ApiError> {
    let raw_ip = headers
        .get("x-pragya-client-ip")
        .and_then(|value| value.to_str().ok())
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .ok_or(ApiError::Forbidden("approved source network required"))?;
    let signature = headers
        .get("x-pragya-client-ip-signature")
        .and_then(|value| value.to_str().ok())
        .ok_or(ApiError::Forbidden("trusted source network required"))?;
    let proxy_key = std::env::var("API_CLIENT_IP_SIGNING_KEY")
        .map_err(|_| ApiError::Forbidden("trusted source network required"))?;
    if proxy_key.len() != 64 || !proxy_key.bytes().all(|byte| byte.is_ascii_hexdigit()) {
        return Err(ApiError::Forbidden("trusted source network required"));
    }
    let cidrs = std::env::var("APPROVED_OFFICE_CIDRS")
        .map_err(|_| ApiError::Forbidden("approved source network required"))?;
    verify_signed_source(raw_ip, signature, proxy_key.as_bytes(), &cidrs)
}

fn verify_signed_source(
    raw_ip: &str,
    signature: &str,
    proxy_key: &[u8],
    cidrs: &str,
) -> Result<std::net::IpAddr, ApiError> {
    let ip = raw_ip
        .parse::<std::net::IpAddr>()
        .map_err(|_| ApiError::Forbidden("approved source network required"))?;
    let signature = hex::decode(signature)
        .map_err(|_| ApiError::Forbidden("trusted source network required"))?;
    let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(proxy_key)
        .map_err(|_| ApiError::Forbidden("trusted source network required"))?;
    mac.update(raw_ip.as_bytes());
    mac.verify_slice(&signature)
        .map_err(|_| ApiError::Forbidden("trusted source network required"))?;
    let allowed = cidrs
        .split(',')
        .filter_map(|cidr| parse_cidr(cidr.trim()))
        .any(|(network, prefix)| ip_in_cidr(ip, network, prefix));
    if !allowed {
        return Err(ApiError::Forbidden("source network is not approved"));
    }
    Ok(ip)
}

#[cfg(test)]
mod network_policy_tests {
    use super::*;

    #[test]
    fn cidr_matching_handles_ipv4_and_ipv6_without_widening() {
        assert!(ip_in_cidr(
            "192.0.2.14".parse().unwrap(),
            parse_cidr("192.0.2.0/24").unwrap().0,
            24
        ));
        assert!(!ip_in_cidr(
            "192.0.3.14".parse().unwrap(),
            parse_cidr("192.0.2.0/24").unwrap().0,
            24
        ));
        assert!(ip_in_cidr(
            "2001:db8::7".parse().unwrap(),
            parse_cidr("2001:db8::/32").unwrap().0,
            32
        ));
        assert!(parse_cidr("0.0.0.0/0").is_none());
        assert!(parse_cidr("192.0.2.0/33").is_none());
    }

    #[test]
    fn trusted_proxy_signature_and_office_cidr_are_both_required() {
        let ip = "203.0.113.18";
        let key = [0x4a; 32];
        let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(&key).unwrap();
        mac.update(ip.as_bytes());
        let signature = hex::encode(mac.finalize().into_bytes());

        assert!(verify_signed_source(ip, &signature, &key, "203.0.113.0/24").is_ok());
        assert!(verify_signed_source(ip, &signature, &key, "198.51.100.0/24").is_err());
        assert!(verify_signed_source(ip, "00", &key, "203.0.113.0/24").is_err());
    }
}

fn parse_cidr(raw: &str) -> Option<(std::net::IpAddr, u8)> {
    let (network, prefix) = raw.split_once('/')?;
    let network = network.parse().ok()?;
    let prefix = prefix.parse().ok()?;
    match network {
        std::net::IpAddr::V4(_) if (8..=32).contains(&prefix) => Some((network, prefix)),
        std::net::IpAddr::V6(_) if (16..=128).contains(&prefix) => Some((network, prefix)),
        _ => None,
    }
}

fn ip_in_cidr(ip: std::net::IpAddr, network: std::net::IpAddr, prefix: u8) -> bool {
    match (ip, network) {
        (std::net::IpAddr::V4(ip), std::net::IpAddr::V4(network)) => {
            let mask = if prefix == 0 { 0 } else { u32::MAX << (32 - prefix) };
            u32::from(ip) & mask == u32::from(network) & mask
        }
        (std::net::IpAddr::V6(ip), std::net::IpAddr::V6(network)) => {
            let mask = if prefix == 0 { 0 } else { u128::MAX << (128 - prefix) };
            u128::from(ip) & mask == u128::from(network) & mask
        }
        _ => false,
    }
}

async fn increment_login_rate_limit(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    email: &str,
    ip: &std::net::IpAddr,
    key: &[u8; 32],
) -> Result<bool, ApiError> {
    for (key_hash, limit) in login_rate_keys(email, ip, key) {
        let count = sqlx::query_scalar::<_, i32>(
            "INSERT INTO login_rate_limits (key_hash, attempts, window_started_at)
             VALUES ($1, 1, now())
             ON CONFLICT (key_hash) DO UPDATE SET
               attempts = CASE WHEN login_rate_limits.window_started_at < now() - interval '15 minutes'
                               THEN 1 ELSE login_rate_limits.attempts + 1 END,
               window_started_at = CASE WHEN login_rate_limits.window_started_at < now() - interval '15 minutes'
                                        THEN now() ELSE login_rate_limits.window_started_at END
             RETURNING attempts",
        )
        .bind(key_hash)
        .fetch_one(&mut **tx)
        .await
        .map_err(|_| ApiError::DatabaseUnavailable)?;
        if count > limit {
            return Ok(false);
        }
    }
    Ok(true)
}

async fn reset_login_rate_limits(
    tx: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    email: &str,
    ip: &std::net::IpAddr,
    key: &[u8; 32],
) -> Result<(), ApiError> {
    for (key_hash, _) in login_rate_keys(email, ip, key) {
        sqlx::query("DELETE FROM login_rate_limits WHERE key_hash = $1")
            .bind(key_hash)
            .execute(&mut **tx)
            .await
            .map_err(|_| ApiError::DatabaseUnavailable)?;
    }
    Ok(())
}

fn login_rate_keys(email: &str, ip: &std::net::IpAddr, key: &[u8; 32]) -> [(String, i32); 2] {
    let digest = |value: &str| {
        let mut mac = hmac::Hmac::<sha2::Sha256>::new_from_slice(key)
            .expect("HMAC accepts a 32-byte key");
        mac.update(value.as_bytes());
        hex::encode(mac.finalize().into_bytes())
    };
    [
        (digest(&format!("ip:{ip}")), 20),
        (digest(&format!("email:{}", email.to_ascii_lowercase())), 5),
    ]
}

#[cfg(test)]
mod login_validation_tests {
    use super::*;

    fn valid_request() -> LoginRequest {
        LoginRequest {
            tenant_slug: "nova-2026".to_string(),
            email: "manager@example.org".to_string(),
            password: "synthetic-passphrase-2026".to_string(),
            device_token: "ab".repeat(32),
        }
    }

    #[test]
    fn accepts_bounded_login_credentials() {
        assert!(validate_login_request(&valid_request()).is_ok());
    }

    #[test]
    fn rejects_oversized_or_malformed_login_credentials() {
        let mut request = valid_request();
        request.password = "x".repeat(1025);
        assert!(validate_login_request(&request).is_err());

        let mut request = valid_request();
        request.email = "x".repeat(255);
        assert!(validate_login_request(&request).is_err());

        let mut request = valid_request();
        request.device_token = "not-a-device-token".to_string();
        assert!(validate_login_request(&request).is_err());
    }
}
