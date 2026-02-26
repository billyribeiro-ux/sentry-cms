use sentry_rust_api::{app, config::Config, telemetry};
use tracing::info;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Load configuration
    let config = Config::from_env()?;

    // Initialize telemetry (tracing/logging)
    let _guard = telemetry::init(&config);

    info!(
        "Starting Sentry Rust API server on {}:{}",
        config.server.host, config.server.port
    );

    // Build and run the application
    let app = app::build(config).await?;

    // Start server
    let listener = tokio::net::TcpListener::bind(&format!(
        "{}:{}",
        app.config.server.host, app.config.server.port
    ))
    .await?;

    info!("Server listening on {}", listener.local_addr()?);

    axum::serve(listener, app.router)
        .with_graceful_shutdown(shutdown_signal())
        .await?;

    info!("Server shutting down gracefully");

    Ok(())
}

async fn shutdown_signal() {
    use tokio::signal;

    let ctrl_c = async {
        signal::ctrl_c()
            .await
            .expect("failed to install Ctrl+C handler");
    };

    #[cfg(unix)]
    let terminate = async {
        signal::unix::signal(signal::unix::SignalKind::terminate())
            .expect("failed to install signal handler")
            .recv()
            .await;
    };

    #[cfg(not(unix))]
    let terminate = std::future::pending::<()>();

    tokio::select! {
        _ = ctrl_c => tracing::info!("Received Ctrl+C signal"),
        _ = terminate => tracing::info!("Received SIGTERM signal"),
    }
}
