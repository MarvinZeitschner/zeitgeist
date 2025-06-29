use tracing::Level;
use tracing_subscriber::{
    fmt::{self, format::FmtSpan},
    EnvFilter,
};

pub fn init() {
    let app_name = env!("CARGO_PKG_NAME").replace('-', "_");

    let default_filter_str = format!("{}={}", app_name, Level::TRACE);

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&default_filter_str));

    fmt::Subscriber::builder()
        .with_env_filter(filter)
        .with_span_events(FmtSpan::NEW | FmtSpan::CLOSE)
        .init();

    tracing::trace!("Tracing subscriber initialized successfully in `init()` function.");
}
