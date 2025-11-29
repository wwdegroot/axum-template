mod core;

use std::str::FromStr;

use axum::{Router, routing::get};
use tower_http::{
    LatencyUnit,
    trace::{DefaultMakeSpan, DefaultOnRequest, DefaultOnResponse, TraceLayer},
};
use tracing::{Level, Span};

// crate imports
use crate::core::{config::AppConfig, handlers::health::health_check, tracing::setup_tracing};

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let config = AppConfig::from_env()?;
    // initialize tracing
    setup_tracing(&config.log_level, &config.structured_logs);

    // build our application with a route
    let app = create_router(config.clone());

    let listener = tokio::net::TcpListener::bind(format!("{}:{}", config.host, config.port))
        .await
        .unwrap();
    axum::serve(listener, app).await?;
    Ok(())
}

fn create_router(config: AppConfig) -> Router {
    let level = Level::from_str(&config.log_level).unwrap_or(Level::TRACE);
    Router::new()
        // `GET /` goes to `root`
        .route("/", get(root))
        // 'GET /healthz' goes to healthz
        .route("/healthz", get(health_check))
        .layer(
            TraceLayer::new_for_http()
                // Log when request is received
                .make_span_with(DefaultMakeSpan::new().level(level))
                // Log when response is sent
                .on_response(
                    DefaultOnResponse::new()
                        .level(Level::from_str(&config.log_level).unwrap_or(Level::TRACE))
                        .latency_unit(LatencyUnit::Millis),
                )
                // Log request body (optional, be careful with sensitive data)
                //.on_request(DefaultOnRequest::new().level(level))
                // Log on failure
                .on_failure(|error, latency, _span: &Span| {
                    tracing::error!(
                        error = %error,
                        latency = ?latency,
                        "request failed"
                    );
                }),
        )
}
// basic handler that responds with a static string
async fn root() -> &'static str {
    "Hello, World!"
}

// TESTS
#[cfg(test)]
mod tests {
    use super::*;
    use axum::body::Body;
    use axum::http::{Request, StatusCode};
    use tower::ServiceExt;

    #[tokio::test]
    async fn test_health_check() {
        let config = AppConfig {
            host: "127.0.0.1".to_string(),
            port: 3000,
            log_level: "debug".to_string(),
            structured_logs: false,
        };
        let app = create_router(config);

        let response = app
            .oneshot(
                Request::builder()
                    .uri("/healthz")
                    .body(Body::empty())
                    .unwrap(),
            )
            .await
            .unwrap();

        assert_eq!(response.status(), StatusCode::OK);
    }
}
