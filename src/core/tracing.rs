use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

pub fn setup_tracing(log_level: &str, structured_logs: &bool) {
    let base = tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| {
        format!(
            "{}={},tower_http={},axum::rejection=trace",
            env!("CARGO_PKG_NAME"),
            log_level,
            log_level
        )
        .into()
    });
    let json_format = tracing_subscriber::fmt::layer().json();
    let pretty_format = tracing_subscriber::fmt::layer().pretty();

    if *structured_logs {
        tracing_subscriber::registry()
            .with(base)
            .with(json_format)
            .init();
    } else {
        tracing_subscriber::registry()
            .with(base)
            .with(pretty_format)
            .init();
    }
}
