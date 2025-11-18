use crate::config::LoggingConfig;
use std::path::PathBuf;
use tracing_subscriber::{fmt, layer::SubscriberExt, util::SubscriberInitExt, EnvFilter};

pub fn init_logging(config: &LoggingConfig) -> anyhow::Result<()> {
    let env_filter = EnvFilter::try_from_default_env()
        .or_else(|_| EnvFilter::try_new(&config.level))
        .unwrap_or_else(|_| EnvFilter::new("info"));

    let fmt_layer = fmt::layer()
        .with_target(true)
        .with_thread_ids(true)
        .with_line_number(true);

    if config.log_to_file {
        if let Some(log_file) = &config.log_file {
            // Ensure log directory exists
            if let Some(parent) = log_file.parent() {
                std::fs::create_dir_all(parent)?;
            }

            let file = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(log_file)?;

            let file_layer = fmt::layer()
                .with_writer(std::sync::Arc::new(std::sync::Mutex::new(file)))
                .with_ansi(false);

            tracing_subscriber::registry()
                .with(env_filter)
                .with(fmt_layer)
                .with(file_layer)
                .init();
        } else {
            tracing_subscriber::registry()
                .with(env_filter)
                .with(fmt_layer)
                .init();
        }
    } else {
        tracing_subscriber::registry()
            .with(env_filter)
            .with(fmt_layer)
            .init();
    }

    tracing::info!("Logging initialized");
    Ok(())
}

#[cfg(windows)]
pub fn log_to_event_log(message: &str, level: EventLogLevel) {
    // Placeholder for Windows Event Log integration
    // This would require the windows-event-log crate or similar
    tracing::info!("Event Log [{}]: {}", level.as_str(), message);
}

#[cfg(not(windows))]
pub fn log_to_event_log(_message: &str, _level: EventLogLevel) {
    // No-op on non-Windows platforms
}

#[derive(Debug, Clone, Copy)]
pub enum EventLogLevel {
    Info,
    Warning,
    Error,
}

impl EventLogLevel {
    pub fn as_str(&self) -> &'static str {
        match self {
            EventLogLevel::Info => "INFO",
            EventLogLevel::Warning => "WARNING",
            EventLogLevel::Error => "ERROR",
        }
    }
}
