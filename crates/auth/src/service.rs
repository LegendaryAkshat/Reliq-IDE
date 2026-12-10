use crate::jwt::{JwtConfig, TokenClaims};
use crate::license::LicenseConfig;

/// Authentication and licensing service.
#[derive(Debug, Clone)]
pub struct AuthService {
    status: String,
    auth_required: bool,
    license: LicenseConfig,
    jwt: Option<JwtConfig>,
}

impl AuthService {
    pub fn new() -> Self {
        let auth_required = std::env::var("RELIQ_AUTH_REQUIRED")
            .ok()
            .map(|v| {
                matches!(
                    v.trim().to_ascii_lowercase().as_str(),
                    "1" | "true" | "yes" | "on"
                )
            })
            .unwrap_or(false);
        let license = LicenseConfig::from_env();
        let jwt = JwtConfig::from_env().ok();
        if auth_required && jwt.is_none() {
            tracing::warn!(
                "RELIQ_AUTH_REQUIRED is set but RELIQ_JWT_SECRET is missing; \
                 token validation will reject all protected requests"
            );
        }
        Self {
            status: String::from("ready"),
            auth_required,
            license,
            jwt,
        }
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn auth_required(&self) -> bool {
        self.auth_required
    }

    pub fn license(&self) -> &LicenseConfig {
        &self.license
    }

    /// Exchange a license key for a JWT (on-prem / device activation).
    pub fn issue_token_for_license(
        &self,
        license_key: &str,
        subject: &str,
    ) -> Result<String, crate::AuthError> {
        self.license.validate_license_key(license_key)?;
        let jwt = self
            .jwt
            .as_ref()
            .ok_or(crate::AuthError::JwtSecretMissing)?;
        jwt.issue(subject, &self.license.tenant_id, &self.license.features)
    }

    /// Validate bearer token from `Authorization` header value.
    pub fn validate_bearer(
        &self,
        authorization: Option<&str>,
    ) -> Result<TokenClaims, crate::AuthError> {
        if !self.auth_required {
            return Ok(TokenClaims {
                sub: "anonymous".into(),
                tenant_id: self.license.tenant_id.clone(),
                features: self.license.features.clone(),
                exp: u64::MAX,
                iat: 0,
            });
        }
        let jwt = self
            .jwt
            .as_ref()
            .ok_or(crate::AuthError::JwtSecretMissing)?;
        let header = authorization.ok_or(crate::AuthError::Unauthorized)?;
        let token = header
            .strip_prefix("Bearer ")
            .ok_or(crate::AuthError::Unauthorized)?;
        jwt.validate(token)
    }

    /// Paths that do not require authentication.
    pub fn is_public_path(method: &str, path: &str) -> bool {
        if path == "/health" {
            return true;
        }
        if path == "/v1/settings/auth" && method == "GET" {
            return true;
        }
        if path == "/v1/auth/token" && method == "POST" {
            return true;
        }
        false
    }
}

impl Default for AuthService {
    fn default() -> Self {
        Self::new()
    }
}
