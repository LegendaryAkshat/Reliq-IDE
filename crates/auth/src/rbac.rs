//! Role-based access control stubs (Viewer / Analyst / Admin).

use crate::AuthError;
use crate::jwt::TokenClaims;

/// Coarse roles for enterprise RBAC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum Role {
    Viewer = 1,
    Analyst = 2,
    Admin = 3,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Viewer => "viewer",
            Role::Analyst => "analyst",
            Role::Admin => "admin",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "viewer" | "read" | "readonly" => Some(Role::Viewer),
            "analyst" | "user" | "editor" => Some(Role::Analyst),
            "admin" | "administrator" | "owner" => Some(Role::Admin),
            _ => None,
        }
    }
}

/// Resolve the highest role from JWT claims (`role` feature or features list).
pub fn role_from_claims(claims: &TokenClaims) -> Role {
    let mut best = Role::Viewer;
    for f in &claims.features {
        if let Some(r) = Role::parse(f)
            && r > best
        {
            best = r;
        }
    }
    // Convention: subject prefix admin@ → Admin
    if claims.sub.to_ascii_lowercase().starts_with("admin") {
        best = best.max(Role::Admin);
    }
    best
}

/// Require at least `min` role. Returns Ok(role) or AuthError::Forbidden.
pub fn require_role(claims: &TokenClaims, min: Role) -> Result<Role, AuthError> {
    let role = role_from_claims(claims);
    if role >= min {
        Ok(role)
    } else {
        Err(AuthError::Forbidden(format!(
            "requires role {} (have {})",
            min.as_str(),
            role.as_str()
        )))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn require_admin_rejects_viewer() {
        let claims = TokenClaims {
            sub: "user".into(),
            tenant_id: "t".into(),
            features: vec!["viewer".into()],
            exp: u64::MAX,
            iat: 0,
        };
        assert!(require_role(&claims, Role::Admin).is_err());
        assert!(require_role(&claims, Role::Viewer).is_ok());
    }

    #[test]
    fn analyst_from_features() {
        let claims = TokenClaims {
            sub: "u".into(),
            tenant_id: "t".into(),
            features: vec!["analyst".into()],
            exp: u64::MAX,
            iat: 0,
        };
        assert_eq!(role_from_claims(&claims), Role::Analyst);
    }
}
