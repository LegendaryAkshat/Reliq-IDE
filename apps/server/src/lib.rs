//! RELIQ licensed analysis server library.

use std::collections::HashMap;
use std::sync::Arc;

use axum::{
    Json, Router,
    body::Bytes,
    extract::{Query, State},
    http::{HeaderMap, Method, StatusCode},
    response::{IntoResponse, Response},
    routing::{any, post},
};
use reliq_api::dispatch;
use reliq_auth::{AuthError, AuthService};
use serde::Deserialize;
use serde_json::{Value, json};
use tower_http::cors::{Any, CorsLayer};
use tower_http::trace::TraceLayer;

#[derive(Clone)]
pub struct AppState {
    pub auth: Arc<AuthService>,
}

#[derive(Debug, Deserialize)]
pub struct TokenRequest {
    pub license_key: String,
    #[serde(default = "default_subject")]
    pub subject: String,
}

fn default_subject() -> String {
    "desktop-client".into()
}

/// Build the HTTP router for the RELIQ analysis server.
///
/// CORS is controlled by `RELIQ_CORS_ORIGIN`:
/// - unset or `*` — allow any origin (development default)
/// - comma-separated list — allow only those origins (recommended for production)
pub fn build_router(auth: Arc<AuthService>) -> Router {
    let state = AppState { auth };
    let cors = cors_layer_from_env();

    Router::new()
        .route("/v1/auth/token", post(issue_token))
        .route("/v1/auth/validate", post(validate_token))
        .fallback(any(api_dispatch))
        .layer(TraceLayer::new_for_http())
        .layer(cors)
        .with_state(state)
}

fn cors_layer_from_env() -> CorsLayer {
    let raw = std::env::var("RELIQ_CORS_ORIGIN").unwrap_or_else(|_| "*".into());
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed == "*" {
        return CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
    }
    let origins: Vec<_> = trimmed
        .split(',')
        .filter_map(|o| o.trim().parse::<axum::http::HeaderValue>().ok())
        .collect();
    if origins.is_empty() {
        return CorsLayer::new()
            .allow_origin(Any)
            .allow_methods(Any)
            .allow_headers(Any);
    }
    CorsLayer::new()
        .allow_origin(origins)
        .allow_methods(Any)
        .allow_headers(Any)
}

async fn issue_token(
    State(state): State<AppState>,
    Json(req): Json<TokenRequest>,
) -> Result<Json<Value>, ApiFailure> {
    let token = state
        .auth
        .issue_token_for_license(&req.license_key, &req.subject)?;
    reliq_auth::append_event(
        "login",
        &req.subject,
        "auth/token",
        json!({ "tenant": state.auth.license().tenant_id }),
        "ok",
    );
    Ok(Json(json!({
        "access_token": token,
        "token_type": "Bearer",
        "tenant_id": state.auth.license().tenant_id,
        "features": state.auth.license().features,
    })))
}

async fn validate_token(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Json<Value>, ApiFailure> {
    let auth_header = headers
        .get("authorization")
        .and_then(|v| v.to_str().ok());
    let claims = state.auth.validate_bearer(auth_header)?;
    Ok(Json(json!({
        "valid": true,
        "sub": claims.sub,
        "tenant_id": claims.tenant_id,
        "features": claims.features,
        "exp": claims.exp,
    })))
}

async fn api_dispatch(
    State(state): State<AppState>,
    method: Method,
    uri: axum::http::Uri,
    Query(query): Query<HashMap<String, String>>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, ApiFailure> {
    let path = uri.path().to_string();
    let mut actor = "anonymous".to_string();
    if !AuthService::is_public_path(method.as_str(), &path) {
        let auth_header = headers
            .get("authorization")
            .and_then(|v| v.to_str().ok());
        let claims = match state.auth.validate_bearer(auth_header) {
            Ok(c) => c,
            Err(e) => {
                reliq_auth::append_event(
                    "auth_denied",
                    "anonymous",
                    &path,
                    json!({ "error": e.to_string() }),
                    "denied",
                );
                return Err(e.into());
            }
        };
        actor = claims.sub.clone();
        if state.auth.auth_required()
            && let Err(e) = reliq_auth::enforce_oidc_stub(&claims.features)
        {
            reliq_auth::append_event(
                "oidc_denied",
                &actor,
                &path,
                json!({ "error": e.to_string() }),
                "denied",
            );
            return Err(e.into());
        }
        // Optional RBAC: mutating analysis requires Analyst when auth is on.
        if state.auth.auth_required()
            && method == Method::POST
            && (path.contains("/analyze/")
                || path.ends_with("/impact/field")
                || path.ends_with("/impact_analysis")
                || path.ends_with("/agents/execute"))
        {
            if let Err(e) = reliq_auth::require_role(&claims, reliq_auth::Role::Analyst) {
                reliq_auth::append_event(
                    "rbac_denied",
                    &actor,
                    &path,
                    json!({ "required": "analyst", "error": e.to_string() }),
                    "denied",
                );
                return Err(e.into());
            }
        }
    }

    let query_opt = if query.is_empty() {
        None
    } else {
        Some(query)
    };

    let body_json = if body.is_empty() {
        None
    } else {
        Some(serde_json::from_slice(&body).map_err(|e| {
            ApiFailure::bad_request(format!("invalid JSON body: {e}"))
        })?)
    };

    let audit_action = audit_action_for(&method, &path);
    let path_for_audit = path.clone();
    let actor_for_audit = actor.clone();

    let result = tokio::task::spawn_blocking(move || {
        dispatch(method.to_string(), path, query_opt, body_json)
    })
    .await
    .map_err(|e| ApiFailure::internal(format!("dispatch panicked: {e}")))?;

    match result {
        Ok(value) => {
            if let Some(action) = audit_action {
                reliq_auth::append_event(
                    action,
                    &actor_for_audit,
                    &path_for_audit,
                    json!({}),
                    "ok",
                );
            }
            Ok(Json(value).into_response())
        }
        Err(message) => {
            let status = if message.contains("not found") {
                StatusCode::NOT_FOUND
            } else if message.contains("not allowed") {
                StatusCode::METHOD_NOT_ALLOWED
            } else {
                StatusCode::BAD_REQUEST
            };
            if let Some(action) = audit_action {
                reliq_auth::append_event(
                    action,
                    &actor_for_audit,
                    &path_for_audit,
                    json!({ "error": message }),
                    "error",
                );
            }
            Err(ApiFailure { status, message })
        }
    }
}

fn audit_action_for(method: &Method, path: &str) -> Option<&'static str> {
    if path.contains("/investigations") {
        return Some(if *method == Method::GET {
            "investigation_read"
        } else if *method == Method::DELETE {
            "investigation_delete"
        } else {
            "investigation_write"
        });
    }
    if path.contains("impact") {
        return Some("impact");
    }
    if path.ends_with("/export") || path.contains("neo4j-export") {
        return Some("export");
    }
    if path.contains("/agents/execute") {
        return Some("agents_execute");
    }
    if path.contains("/analyze/") {
        return Some("analyze");
    }
    None
}

struct ApiFailure {
    status: StatusCode,
    message: String,
}

impl ApiFailure {
    fn bad_request(message: String) -> Self {
        Self {
            status: StatusCode::BAD_REQUEST,
            message,
        }
    }

    fn internal(message: String) -> Self {
        Self {
            status: StatusCode::INTERNAL_SERVER_ERROR,
            message,
        }
    }
}

impl From<AuthError> for ApiFailure {
    fn from(err: AuthError) -> Self {
        let status = match err {
            AuthError::Unauthorized | AuthError::TokenInvalid(_) | AuthError::LicenseInvalid => {
                StatusCode::UNAUTHORIZED
            }
            AuthError::Forbidden(_) => StatusCode::FORBIDDEN,
            AuthError::JwtSecretMissing => StatusCode::SERVICE_UNAVAILABLE,
            _ => StatusCode::BAD_REQUEST,
        };
        Self {
            status,
            message: err.to_string(),
        }
    }
}

impl IntoResponse for ApiFailure {
    fn into_response(self) -> Response {
        (
            self.status,
            Json(json!({ "error": self.message })),
        )
            .into_response()
    }
}
