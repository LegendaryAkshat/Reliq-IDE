use std::sync::Arc;

use axum::body::Body;
use axum::http::{Request, StatusCode};
use reliq_auth::AuthService;
use reliq_server::build_router;
use tower::ServiceExt;

#[tokio::test]
async fn health_over_http() {
    let auth = Arc::new(AuthService::new());
    let app = build_router(auth);

    let response = app
        .oneshot(
            Request::builder()
                .uri("/health")
                .body(Body::empty())
                .unwrap(),
        )
        .await
        .unwrap();

    assert_eq!(response.status(), StatusCode::OK);
}
