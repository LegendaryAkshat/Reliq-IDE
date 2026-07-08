use std::time::{SystemTime, UNIX_EPOCH};

use jsonwebtoken::{Algorithm, DecodingKey, EncodingKey, Header, Validation, decode, encode};
use serde::{Deserialize, Serialize};

use crate::AuthError;

const DEFAULT_TTL_SECS: u64 = 86_400;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TokenClaims {
    pub sub: String,
    pub tenant_id: String,
    pub features: Vec<String>,
    pub exp: u64,
    pub iat: u64,
}

#[derive(Debug, Clone)]
pub struct JwtConfig {
    pub secret: String,
    pub ttl_secs: u64,
}

impl JwtConfig {
    pub fn from_env() -> Result<Self, AuthError> {
        let secret = std::env::var("RELIQ_JWT_SECRET").map_err(|_| AuthError::JwtSecretMissing)?;
        if secret.trim().len() < 16 {
            return Err(AuthError::JwtSecretMissing);
        }
        let ttl_secs = std::env::var("RELIQ_JWT_TTL_SECS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(DEFAULT_TTL_SECS);
        Ok(Self {
            secret: secret.trim().to_string(),
            ttl_secs,
        })
    }

    pub fn issue(
        &self,
        subject: &str,
        tenant_id: &str,
        features: &[String],
    ) -> Result<String, AuthError> {
        let now = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_err(|e| AuthError::TokenIssueFailed(e.to_string()))?
            .as_secs();
        let claims = TokenClaims {
            sub: subject.to_string(),
            tenant_id: tenant_id.to_string(),
            features: features.to_vec(),
            iat: now,
            exp: now + self.ttl_secs,
        };
        encode(
            &Header::new(Algorithm::HS256),
            &claims,
            &EncodingKey::from_secret(self.secret.as_bytes()),
        )
        .map_err(|e| AuthError::TokenIssueFailed(e.to_string()))
    }

    pub fn validate(&self, token: &str) -> Result<TokenClaims, AuthError> {
        let data = decode::<TokenClaims>(
            token,
            &DecodingKey::from_secret(self.secret.as_bytes()),
            &Validation::new(Algorithm::HS256),
        )
        .map_err(|e| AuthError::TokenInvalid(e.to_string()))?;
        Ok(data.claims)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn issue_and_validate_roundtrip() {
        let cfg = JwtConfig {
            secret: "test-secret-at-least-16-chars".into(),
            ttl_secs: 3600,
        };
        let token = cfg
            .issue("user1", "tenant-a", &["chat".into()])
            .unwrap();
        let claims = cfg.validate(&token).unwrap();
        assert_eq!(claims.tenant_id, "tenant-a");
        assert!(claims.features.contains(&"chat".into()));
    }
}
