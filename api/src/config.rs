use std::env;

use rand::RngCore;

/// Application configuration loaded from environment variables.
/// Never log or serialize secret values such as `database_url` or crypto keys.
#[derive(Clone, Debug)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: Option<String>,
    pub allow_dev_actor_headers: bool,
    pub vault_aead_key: [u8; 32],
    pub vault_hmac_key: [u8; 32],
}

impl AppConfig {
    pub fn from_env() -> Result<Self, String> {
        let host = env::var("APP_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port_raw = env::var("APP_PORT").unwrap_or_else(|_| "8080".to_string());
        let port = port_raw
            .parse::<u16>()
            .map_err(|e| format!("invalid APP_PORT '{port_raw}': {e}"))?;

        let database_url = env::var("DATABASE_URL")
            .ok()
            .map(|v| v.trim().to_string())
            .filter(|v| !v.is_empty());

        let allow_dev_actor_headers = matches!(
            env::var("PRAGYA_DEV_CONTEXT").as_deref(),
            Ok("true") | Ok("1")
        );

        let vault_aead_key = decode_32_byte_env("VAULT_AEAD_KEY_V1", allow_dev_actor_headers)?;
        let vault_hmac_key = decode_32_byte_env("VAULT_HMAC_KEY_V1", allow_dev_actor_headers)?;

        Ok(Self {
            host,
            port,
            database_url,
            allow_dev_actor_headers,
            vault_aead_key,
            vault_hmac_key,
        })
    }
}

fn decode_32_byte_env(var_name: &str, allow_ephemeral_dev: bool) -> Result<[u8; 32], String> {
    use base64::Engine as _;
    match env::var(var_name) {
        Ok(raw) if !raw.trim().is_empty() && !raw.starts_with("CHANGE_ME_") => {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(raw.trim())
                .map_err(|e| format!("{var_name} must be valid base64: {e}"))?;
            bytes
                .try_into()
                .map_err(|_| format!("{var_name} must decode to exactly 32 bytes"))
        }
        _ if allow_ephemeral_dev => {
            let mut key = [0u8; 32];
            rand::rngs::OsRng.fill_bytes(&mut key);
            Ok(key)
        }
        _ => {
            // Standalone Phase 1 health-check mode without DB/dev flags still uses ephemeral non-persisted keys
            if env::var("DATABASE_URL").unwrap_or_default().trim().is_empty() {
                let mut key = [0u8; 32];
                rand::rngs::OsRng.fill_bytes(&mut key);
                Ok(key)
            } else {
                Err(format!(
                    "{var_name} must be set to a base64-encoded 32-byte key when DATABASE_URL is configured"
                ))
            }
        }
    }
}
