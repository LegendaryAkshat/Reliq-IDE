use sha2::{Digest, Sha256};

use crate::AuthError;

/// License configuration loaded from environment.
#[derive(Debug, Clone)]
pub struct LicenseConfig {
    /// Expected license key hash (SHA-256 hex). When unset, licensing is disabled.
    pub license_key_hash: Option<String>,
    /// Tenant identifier embedded in issued tokens.
    pub tenant_id: String,
    /// Feature flags granted to licensed tenants.
    pub features: Vec<String>,
}

impl LicenseConfig {
    pub fn from_env() -> Self {
        let license_key = std::env::var("RELIQ_LICENSE_KEY").ok();
        let license_key_hash = license_key.map(|key| hash_license_key(key.trim()));
        let tenant_id = std::env::var("RELIQ_TENANT_ID").unwrap_or_else(|_| "default".into());
        let features = std::env::var("RELIQ_LICENSE_FEATURES")
            .ok()
            .map(|s| {
                s.split(',')
                    .map(str::trim)
                    .filter(|f| !f.is_empty())
                    .map(String::from)
                    .collect()
            })
            .unwrap_or_else(|| {
                vec![
                    "indexing".into(),
                    "search".into(),
                    "chat".into(),
                    "agents".into(),
                ]
            });
        Self {
            license_key_hash,
            tenant_id,
            features,
        }
    }

    pub fn licensing_enabled(&self) -> bool {
        self.license_key_hash.is_some()
    }

    pub fn validate_license_key(&self, key: &str) -> Result<(), AuthError> {
        let Some(expected) = &self.license_key_hash else {
            return Ok(());
        };
        let provided = hash_license_key(key.trim());
        if constant_time_eq(expected, &provided) {
            Ok(())
        } else {
            Err(AuthError::LicenseInvalid)
        }
    }
}

pub fn hash_license_key(key: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(key.as_bytes());
    format!("{:x}", hasher.finalize())
}

fn constant_time_eq(a: &str, b: &str) -> bool {
    if a.len() != b.len() {
        return false;
    }
    a.bytes()
        .zip(b.bytes())
        .fold(0u8, |acc, (x, y)| acc | (x ^ y))
        == 0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn validates_matching_license() {
        let key = "test-license-123";
        let cfg = LicenseConfig {
            license_key_hash: Some(hash_license_key(key)),
            tenant_id: "t1".into(),
            features: vec!["chat".into()],
        };
        assert!(cfg.validate_license_key(key).is_ok());
        assert!(cfg.validate_license_key("wrong").is_err());
    }
}
