#![forbid(unsafe_code)]

use sea_forge_server::{run, ServerConfig};
use std::ffi::OsString;

const NO_ARGUMENTS_MESSAGE: &str = "sea-forge-server takes no arguments";

/// Refuse accidental flags before loading configuration or touching the cell.
///
/// The server deliberately has no CLI contract. Configuration is supplied via
/// `SEA_FORGE_ROOT`, `SEA_FORGE_SOCKET`, and `<root>/server.yaml` instead.
fn reject_command_line_arguments(
    arguments: impl IntoIterator<Item = OsString>,
) -> Result<(), &'static str> {
    let mut arguments = arguments.into_iter();
    let _program_name = arguments.next();
    if arguments.next().is_some() {
        Err(NO_ARGUMENTS_MESSAGE)
    } else {
        Ok(())
    }
}

/// The server's JSON log subscriber (#142 S6, AC2): span propagation stays ENABLED (the
/// defaults — neither current-span nor span-list reporting is switched off), so events emitted
/// inside a span carry it. Correlation fields ride the events themselves (see
/// `request_correlation` in `lib.rs`); no server path opens spans today, so at the default
/// `info` level enabling spans adds no lines and no per-event fields.
fn init_tracing<W>(writer: W)
where
    W: for<'a> tracing_subscriber::fmt::MakeWriter<'a> + Send + Sync + 'static,
{
    let filter = tracing_subscriber::EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| tracing_subscriber::EnvFilter::new("info"));
    init_tracing_with_filter(writer, filter);
}

fn init_tracing_with_filter<W>(writer: W, filter: tracing_subscriber::EnvFilter)
where
    W: for<'a> tracing_subscriber::fmt::MakeWriter<'a> + Send + Sync + 'static,
{
    tracing_subscriber::fmt()
        .json()
        .flatten_event(true)
        .with_env_filter(filter)
        .with_writer(writer)
        .with_target(false)
        .try_init()
        .ok();
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    init_tracing(std::io::stderr);

    if let Err(message) = reject_command_line_arguments(std::env::args_os()) {
        eprintln!(
            "{message}; configure via SEA_FORGE_ROOT, SEA_FORGE_SOCKET, and <root>/server.yaml"
        );
        std::process::exit(2);
    }

    // One cell contract: the resolved root owns the records *and* the socket.
    // `SEA_FORGE_ROOT` relocates both together; `SEA_FORGE_SOCKET` is the only
    // way to split them, and only on purpose.
    let root = sea_forge_server::resolve_cell_root();
    let config_path = root.join("server.yaml");
    // Fail closed (§8.3 `server_config_error`). An absent `server.yaml` is a
    // first run and yields defaults; a file that *exists* and does not parse or
    // validate blocks the start. Falling back to defaults there would silently
    // run the cell under a configuration the operator never wrote — the wrong
    // agent endpoint, the wrong concurrency, no notify hook — while every log
    // line claimed a healthy server.
    let mut config = ServerConfig::load(&config_path).map_err(|message| {
        tracing::error!(
            config_path = %config_path.display(),
            error_class = "server_config_error",
            "{message}"
        );
        message
    })?;
    // The resolved root always wins over a `root:` key in the file: the file
    // lives *inside* the cell, so it cannot name a different one.
    config.root = root;
    if let Some(socket_override) = sea_forge_server::resolve_socket_override() {
        config.socket_path = socket_override;
    }

    tracing::info!(
        root = %config.root.display(),
        socket = %config.resolved_socket_path().display(),
        max_concurrent = config.max_concurrent_runs,
        "starting sea-forge-server"
    );

    run(config).await
}

#[cfg(test)]
mod tests {
    use super::{init_tracing_with_filter, reject_command_line_arguments, NO_ARGUMENTS_MESSAGE};
    use std::ffi::OsString;
    use std::io::Write;
    use std::sync::{Arc, Mutex};

    #[derive(Clone, Default)]
    struct Buffer(Arc<Mutex<Vec<u8>>>);

    impl Write for Buffer {
        fn write(&mut self, buf: &[u8]) -> std::io::Result<usize> {
            self.0.lock().expect("buffer lock").extend_from_slice(buf);
            Ok(buf.len())
        }

        fn flush(&mut self) -> std::io::Result<()> {
            Ok(())
        }
    }

    impl<'a> tracing_subscriber::fmt::MakeWriter<'a> for Buffer {
        type Writer = Buffer;

        fn make_writer(&'a self) -> Buffer {
            self.clone()
        }
    }

    /// AC2 (#142): the subscriber source keeps span propagation enabled (neither
    /// current-span nor span-list reporting is switched off), and with an explicit
    /// `info` filter (independent of the developer's `RUST_LOG`) one event emitted
    /// outside any span renders as one compact JSON line.
    #[test]
    fn subscriber_keeps_span_propagation_enabled_without_flooding_events() {
        let source = include_str!("main.rs");
        // Needles built by concatenation so this test's own source cannot match itself.
        let current_off = concat!(".with_current_span(", "false", ")");
        let list_off = concat!(".with_span_list(", "false", ")");
        assert!(
            !source.contains(current_off) && !source.contains(list_off),
            "span propagation must stay enabled (AC2)"
        );
        let buffer = Buffer::default();
        init_tracing_with_filter(buffer.clone(), tracing_subscriber::EnvFilter::new("info"));
        tracing::info!(request_id = "probe", "span config probe");
        let captured = String::from_utf8(buffer.0.lock().expect("buffer lock").clone())
            .expect("log output is utf-8");
        let lines: Vec<&str> = captured.lines().filter(|line| !line.is_empty()).collect();
        assert_eq!(lines.len(), 1, "one event, one line: {captured}");
        let event: serde_json::Value =
            serde_json::from_str(lines[0]).expect("the log line is one JSON object");
        assert_eq!(event["request_id"], "probe");
        assert_eq!(event["message"], "span config probe");
    }

    #[test]
    fn accepts_program_name_only() {
        assert_eq!(
            reject_command_line_arguments([OsString::from("sea-forge-server")]),
            Ok(())
        );
    }

    #[test]
    fn rejects_extra_command_line_arguments() {
        let arguments = [
            OsString::from("sea-forge-server"),
            OsString::from("--version"),
        ];

        assert_eq!(
            reject_command_line_arguments(arguments),
            Err(NO_ARGUMENTS_MESSAGE)
        );
    }
}
