/// Initialise the application-wide logger.
/// Uses `env_logger` with a custom format suited for the assistant.
/// Log level can be overridden with the `RUST_LOG` environment variable.
pub fn init() {
    env_logger::Builder::from_env(env_logger::Env::default().default_filter_or("info"))
        .format_timestamp_secs()
        .init();
}
