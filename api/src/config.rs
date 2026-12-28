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
    pub session_signing_key: [u8; 32],
    pub ml_hmac_key: Option<[u8; 32]>,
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

        let (vault_aead_key, vault_hmac_key) = if database_url.is_some() {
            Self::persistent_vault_keys()?
        } else {
            (
                decode_32_byte_env("VAULT_AEAD_KEY_V1", true)?,
                decode_32_byte_env("VAULT_HMAC_KEY_V1", true)?,
            )
        };

        // Serverless instances must share one stable signing key or users will be
        // randomly logged out when a request lands on a different instance.
        let session_signing_key =
            decode_32_byte_env("SESSION_SIGNING_KEY", database_url.is_none())?;
        let ml_hmac_key = decode_optional_32_byte_env("PRAGYA_ML_HMAC_KEY")?;

        Ok(Self {
            host,
            port,
            database_url,
            allow_dev_actor_headers,
            vault_aead_key,
            vault_hmac_key,
            session_signing_key,
            ml_hmac_key,
        })
    }

    pub fn persistent_vault_keys() -> Result<([u8; 32], [u8; 32]), String> {
        Ok((
            decode_32_byte_env("VAULT_AEAD_KEY_V1", false)?,
            decode_32_byte_env("VAULT_HMAC_KEY_V1", false)?,
        ))
    }
}

fn decode_optional_32_byte_env(var_name: &str) -> Result<Option<[u8; 32]>, String> {
    use base64::Engine as _;
    match env::var(var_name) {
        Ok(raw) if !raw.trim().is_empty() && !raw.starts_with("CHANGE_ME_") => {
            let bytes = base64::engine::general_purpose::STANDARD
                .decode(raw.trim())
                .map_err(|_| format!("{var_name} must be valid base64"))?;
            let key = bytes
                .try_into()
                .map_err(|_| format!("{var_name} must decode to exactly 32 bytes"))?;
            Ok(Some(key))
        }
        Ok(_) | Err(env::VarError::NotPresent) => Ok(None),
        Err(_) => Err(format!("{var_name} cannot be read")),
    }
}

fn decode_32_byte_env(var_name: &str, allow_ephemeral: bool) -> Result<[u8; 32], String> {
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
        _ if allow_ephemeral => {
            let mut key = [0u8; 32];
            rand::rngs::OsRng.fill_bytes(&mut key);
            Ok(key)
        }
        _ => Err(format!("{var_name} must be set to a base64-encoded 32-byte key")),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use base64::Engine as _;

    #[test]
    fn configured_database_requires_stable_session_signing_key() {
        let database = std::env::var_os("DATABASE_URL");
        let session = std::env::var_os("SESSION_SIGNING_KEY");
        let aead = std::env::var_os("VAULT_AEAD_KEY_V1");
        let hmac = std::env::var_os("VAULT_HMAC_KEY_V1");

        std::env::set_var("DATABASE_URL", "postgres://synthetic.invalid/pragya");
        std::env::remove_var("SESSION_SIGNING_KEY");
        let key = base64::engine::general_purpose::STANDARD.encode([0u8; 32]);
        std::env::set_var("VAULT_AEAD_KEY_V1", &key);
        std::env::set_var("VAULT_HMAC_KEY_V1", &key);

        let result = AppConfig::from_env();

        match database {
            Some(value) => std::env::set_var("DATABASE_URL", value),
            None => std::env::remove_var("DATABASE_URL"),
        }
        match session {
            Some(value) => std::env::set_var("SESSION_SIGNING_KEY", value),
            None => std::env::remove_var("SESSION_SIGNING_KEY"),
        }
        match aead {
            Some(value) => std::env::set_var("VAULT_AEAD_KEY_V1", value),
            None => std::env::remove_var("VAULT_AEAD_KEY_V1"),
        }
        match hmac {
            Some(value) => std::env::set_var("VAULT_HMAC_KEY_V1", value),
            None => std::env::remove_var("VAULT_HMAC_KEY_V1"),
        }

        assert!(result
            .expect_err("database mode must reject an ephemeral session key")
            .contains("SESSION_SIGNING_KEY"));
    }
}
