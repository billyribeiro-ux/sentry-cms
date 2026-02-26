use crate::config::Config;
use tracing::Level;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter, Layer};

pub fn init(config: &Config) {
    let log_level = match config.telemetry.log_level.as_str() {
        "trace" => Level::TRACE,
        "debug" => Level::DEBUG,
        "info" => Level::INFO,
        "warn" => Level::WARN,
        "error" => Level::ERROR,
        _ => Level::INFO,
    };

    // Console layer
    let console_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_thread_names(true)
        .with_filter(EnvFilter::new(format!("{},hyper=warn", log_level)));

    // JSON layer for production
    let json_layer = if config.telemetry.log_level == "json" {
        Some(
            fmt::layer()
                .json()
                .with_target(true)
                .with_filter(EnvFilter::new("info")),
        )
    } else {
        None
    };

    // Initialize subscriber
    if let Some(json) = json_layer {
        tracing_subscriber::registry()
            .with(console_layer)
            .with(json)
            .init();
    } else {
        tracing_subscriber::registry().with(console_layer).init();
    }

    // Initialize metrics if enabled
    if config.telemetry.enable_prometheus {
        init_metrics(config.telemetry.prometheus_port);
    }
}

fn init_metrics(port: u16) {
    use metrics_exporter_prometheus::PrometheusBuilder;

    let builder = PrometheusBuilder::new();
    if let Err(e) = builder.install_recorder() {
        tracing::warn!("Failed to install Prometheus recorder: {}", e);
    } else {
        tracing::info!("Prometheus metrics exposed on port {}", port);
    }
}
