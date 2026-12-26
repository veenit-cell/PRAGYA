//! Separately permissioned encrypted contact vault and masking helpers.
//!
//! Uses XChaCha20-Poly1305 with unique 24-byte random nonces and authenticated context
//! (`tenant_id|lead_id|field`) plus tenant-scoped HMAC-SHA256 equality tokens.
//! Staff routes only ever receive masked contact fields.

use chacha20poly1305::{
    aead::{Aead, AeadCore, KeyInit, OsRng, Payload},
    XChaCha20Poly1305, XNonce,
};
use hmac::{Hmac, Mac};
use sha2::Sha256;
use uuid::Uuid;

type HmacSha256 = Hmac<Sha256>;

/// Sealed contact record stored inside `student_pii`.
#[derive(Clone, Debug)]
pub struct SealedContact {
    pub encrypted_phone: Option<Vec<u8>>,
    pub phone_nonce: Option<Vec<u8>>,
    pub masked_phone: Option<String>,
    pub encrypted_email: Option<Vec<u8>>,
    pub email_nonce: Option<Vec<u8>>,
    pub masked_email: Option<String>,
    pub match_tokens: Vec<String>,
    pub key_version: i32,
}

#[derive(Clone)]
pub struct VaultCrypto {
    aead_key: [u8; 32],
    hmac_key: [u8; 32],
    key_version: i32,
}

impl VaultCrypto {
    pub fn new(aead_key: [u8; 32], hmac_key: [u8; 32], key_version: i32) -> Self {
        Self {
            aead_key,
            hmac_key,
            key_version,
        }
    }

    /// Encrypts and masks phone and email, generating tenant-scoped HMAC-SHA256 equality tokens.
    pub fn seal_contact(
        &self,
        tenant_id: Uuid,
        lead_id: Uuid,
        phone: Option<&str>,
        email: Option<&str>,
    ) -> Result<SealedContact, &'static str> {
        let mut match_tokens = Vec::new();

        let (encrypted_phone, phone_nonce, masked_phone) = match phone {
            Some(raw) if !raw.trim().is_empty() => {
                let normalized = normalize_phone(raw);
                let aad = build_aad(tenant_id, lead_id, "phone");
                let (ct, nonce) = self.encrypt_field(normalized.as_bytes(), &aad)?;
                match_tokens.push(self.match_token(tenant_id, "phone", &normalized));
                (Some(ct), Some(nonce), Some(mask_phone(&normalized)))
            }
            _ => (None, None, None),
        };

        let (encrypted_email, email_nonce, masked_email) = match email {
            Some(raw) if !raw.trim().is_empty() => {
                let normalized = normalize_email(raw);
                let aad = build_aad(tenant_id, lead_id, "email");
                let (ct, nonce) = self.encrypt_field(normalized.as_bytes(), &aad)?;
                match_tokens.push(self.match_token(tenant_id, "email", &normalized));
                (Some(ct), Some(nonce), Some(mask_email(&normalized)))
            }
            _ => (None, None, None),
        };

        Ok(SealedContact {
            encrypted_phone,
            phone_nonce,
            masked_phone,
            encrypted_email,
            email_nonce,
            masked_email,
            match_tokens,
            key_version: self.key_version,
        })
    }

    /// Decrypts a single contact field inside authorized communication processing only.
    pub fn unseal_field(
        &self,
        tenant_id: Uuid,
        lead_id: Uuid,
        field: &str,
        ciphertext: &[u8],
        nonce_bytes: &[u8],
    ) -> Result<String, &'static str> {
        if nonce_bytes.len() != 24 {
            return Err("invalid XChaCha20 nonce length");
        }
        let cipher = XChaCha20Poly1305::new((&self.aead_key).into());
        let nonce = XNonce::from_slice(nonce_bytes);
        let aad = build_aad(tenant_id, lead_id, field);
        let plaintext = cipher
            .decrypt(
                nonce,
                Payload {
                    msg: ciphertext,
                    aad: &aad,
                },
            )
            .map_err(|_| "AEAD decryption failed")?;
        String::from_utf8(plaintext).map_err(|_| "decrypted contact is not valid UTF-8")
    }

    fn encrypt_field(
        &self,
        plaintext: &[u8],
        aad: &[u8],
    ) -> Result<(Vec<u8>, Vec<u8>), &'static str> {
        let cipher = XChaCha20Poly1305::new((&self.aead_key).into());
        let nonce = XChaCha20Poly1305::generate_nonce(&mut OsRng);
        let ciphertext = cipher
            .encrypt(
                &nonce,
                Payload {
                    msg: plaintext,
                    aad,
                },
            )
            .map_err(|_| "AEAD encryption failed")?;
        Ok((ciphertext, nonce.to_vec()))
    }

    pub fn match_token(&self, tenant_id: Uuid, field: &str, normalized_value: &str) -> String {
        let mut mac = <HmacSha256 as Mac>::new_from_slice(&self.hmac_key)
            .expect("HMAC accepts 32-byte key");
        mac.update(tenant_id.as_bytes());
        mac.update(b"|");
        mac.update(field.as_bytes());
        mac.update(b"|");
        mac.update(normalized_value.as_bytes());
        let digest = mac.finalize().into_bytes();
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        format!("v{}:{field}:{hex}", self.key_version)
    }
}

fn build_aad(tenant_id: Uuid, lead_id: Uuid, field: &str) -> Vec<u8> {
    format!("{tenant_id}|{lead_id}|{field}").into_bytes()
}

pub fn normalize_phone(raw: &str) -> String {
    let trimmed = raw.trim();
    let has_plus = trimmed.starts_with('+');
    let digits: String = trimmed.chars().filter(|c| c.is_ascii_digit()).collect();
    if has_plus {
        format!("+{digits}")
    } else {
        digits
    }
}

pub fn normalize_email(raw: &str) -> String {
    raw.trim().to_ascii_lowercase()
}

/// Masks phone identifiers leaving at most the last 4 digits visible.
pub fn mask_phone(normalized_phone: &str) -> String {
    let digits: String = normalized_phone
        .chars()
        .filter(|c| c.is_ascii_digit())
        .collect();
    if digits.len() <= 4 {
        return "****".to_string();
    }
    let tail = &digits[digits.len() - 4..];
    if normalized_phone.starts_with('+') && digits.len() > 6 {
        let cc = &digits[..2];
        format!("+{cc}-******{tail}")
    } else {
        format!("******{tail}")
    }
}

/// Masks email identifiers leaving only the first character and domain.
pub fn mask_email(normalized_email: &str) -> String {
    let Some((local, domain)) = normalized_email.split_once('@') else {
        return "***".to_string();
    };
    let first = local.chars().next().unwrap_or('*');
    format!("{first}***@{domain}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn seal_and_unseal_round_trip_with_aad_binding() {
        let crypto = VaultCrypto::new([0x41; 32], [0x52; 32], 1);
        let tenant = Uuid::from_u128(1);
        let lead = Uuid::from_u128(2);

        let sealed = crypto
            .seal_contact(
                tenant,
                lead,
                Some("+91-00000-00101"),
                Some("Aarav.Demo@example.edu"),
            )
            .expect("seal");

        assert_eq!(sealed.masked_phone.as_deref(), Some("+91-******0101"));
        assert_eq!(sealed.masked_email.as_deref(), Some("a***@example.edu"));
        assert_eq!(sealed.match_tokens.len(), 2);

        let ct = sealed.encrypted_phone.as_ref().unwrap();
        let nonce = sealed.phone_nonce.as_ref().unwrap();
        let plain = crypto
            .unseal_field(tenant, lead, "phone", ct, nonce)
            .expect("unseal");
        assert_eq!(plain, "+910000000101");

        // Swapping lead_id AAD must fail authentication
        let wrong_lead = Uuid::from_u128(999);
        assert!(crypto
            .unseal_field(tenant, wrong_lead, "phone", ct, nonce)
            .is_err());
    }
}
