//! RELIQ licensed analysis server binary.

use std::net::SocketAddr;
use std::sync::Arc;

use reliq_auth::AuthService;
use reliq_config::{Environment, load_config};
use reliq_logging::init_logging;
use reliq_server::build_router;

#[tokio::main]
async fn main() {
    let _ = dotenvy::dotenv();
    let environment = std::env::var("RELIQ_ENV")
        .ok()
        .and_then(|v| Environment::parse(&v))
        .unwrap_or(Environment::Production);

    let config = load_config(environment).expect("load config");
    init_logging(&config.logging).expect("init logging");

    let auth = Arc::new(AuthService::new());
    let app = build_router(auth.clone());

    let host = std::env::var("RELIQ_SERVER_HOST").unwrap_or_else(|_| "0.0.0.0".into());
    let port: u16 = std::env::var("RELIQ_SERVER_PORT")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(8787);
    let addr: SocketAddr = format!("{host}:{port}")
        .parse()
        .expect("valid bind address");

    tracing::info!(
        %addr,
        auth_required = auth.auth_required(),
        licensing = auth.license().licensing_enabled(),
        "RELIQ server listening"
    );

    let listener = tokio::net::TcpListener::bind(addr)
        .await
        .expect("bind listener");
    axum::serve(listener, app).await.expect("server error");
}
