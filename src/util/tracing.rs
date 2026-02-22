use tracing::Level;
use tracing_subscriber::{
    fmt::{self, format::FmtSpan},
    EnvFilter,
};

pub fn init() {
    let app_name = env!("CARGO_PKG_NAME").replace('-', "_");

    let default_level = if cfg!(debug_assertions) {
        Level::TRACE
    } else {
        Level::WARN
    };

    let default_filter_str = format!("{}={}", app_name, default_level);

    let filter =
        EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new(&default_filter_str));

    let span_events = if cfg!(debug_assertions) {
        FmtSpan::NEW | FmtSpan::CLOSE
    } else {
        FmtSpan::NONE
    };

    fmt::Subscriber::builder()
        .with_env_filter(filter)
        .with_span_events(span_events)
        .init();

    tracing::trace!("Tracing subscriber initialized successfully in `init()` function.");
}
