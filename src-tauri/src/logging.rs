//! Logging: daily rolling file in the app log directory plus stderr, with
//! secrets redacted from every line before it is written.

use regex::Regex;
use std::collections::BTreeMap;
use std::io::{self, Write};
use std::path::Path;
use std::sync::{LazyLock, RwLock};
use tracing_appender::non_blocking::WorkerGuard;
use tracing_appender::rolling::{RollingFileAppender, Rotation};
use tracing_subscriber::fmt::MakeWriter;
use tracing_subscriber::prelude::*;
use tracing_subscriber::EnvFilter;

pub const REDACTED: &str = "[REDACTED]";
/// Prefix of the app's own log files (`gigexpand.YYYY-MM-DD.log`).
pub const LOG_FILE_PREFIX: &str = "gigexpand";
/// Number of daily app log files kept.
pub const LOG_FILES_KEPT: usize = 14;

/// Secrets known at run time (for example the current rc password), by key.
static SECRETS: LazyLock<RwLock<BTreeMap<String, String>>> =
    LazyLock::new(|| RwLock::new(BTreeMap::new()));

/// Patterns for secrets whose value is not known in advance.
static PATTERNS: LazyLock<Vec<(Regex, &'static str)>> = LazyLock::new(|| {
    let p = |re: &str| Regex::new(re).expect("valid redaction regex");
    vec![
        // URL credentials: scheme://user:password@host
        (
            p(r"(?i)([a-z][a-z0-9+.-]*://)[^/\s:@]+:[^/\s@]+@"),
            "${1}[REDACTED]@",
        ),
        // HTTP authorization values.
        (
            p(r"(?i)\b(bearer|basic)\s+[A-Za-z0-9._~+/=-]{6,}"),
            "${1} [REDACTED]",
        ),
        // Environment-style secrets: RCLONE_RC_PASS=..., RCLONE_CONFIG_PASS=...
        (
            p(r"(?i)\b(RCLONE_[A-Z0-9_]*(?:PASS|PASSWORD|TOKEN|SECRET))=\S+"),
            "${1}=[REDACTED]",
        ),
        // Command-line flags: --rc-pass x, --password=x, --client-secret x
        (
            p(r"(?i)(--(?:rc-pass|pass|password|client-secret|token)(?:=|\s+))\S+"),
            "${1}[REDACTED]",
        ),
        // key=value / "key": "value" pairs (JSON, query strings, Debug output).
        (
            p(
                r#"(?i)\b(access_token|refresh_token|id_token|client_secret|password|passwd|pass|token|secret|rc_pass)("?\s*[:=]\s*"?)([^"\s,;&}]+)"#,
            ),
            "${1}${2}[REDACTED]",
        ),
    ]
});

/// Registers (or replaces) a secret that must never appear in logs.
pub fn set_secret(key: &str, value: &str) {
    if value.len() < 4 {
        return; // too short to redact without mangling normal text
    }
    if let Ok(mut s) = SECRETS.write() {
        s.insert(key.to_string(), value.to_string());
    }
}

/// Removes every occurrence of a known secret and of secret-looking values.
pub fn redact(input: &str) -> String {
    let mut out = input.to_string();
    if let Ok(secrets) = SECRETS.read() {
        for value in secrets.values() {
            if out.contains(value.as_str()) {
                out = out.replace(value.as_str(), REDACTED);
            }
        }
    }
    for (re, replacement) in PATTERNS.iter() {
        if re.is_match(&out) {
            out = re.replace_all(&out, *replacement).into_owned();
        }
    }
    out
}

/// `io::Write` adapter that redacts each formatted log record.
///
/// `tracing_subscriber::fmt` formats a whole record into a buffer and writes it
/// with a single `write_all`, so each call here sees complete lines.
pub struct RedactingWriter<W: Write>(pub W);

impl<W: Write> Write for RedactingWriter<W> {
    fn write(&mut self, buf: &[u8]) -> io::Result<usize> {
        let text = String::from_utf8_lossy(buf);
        self.0.write_all(redact(&text).as_bytes())?;
        Ok(buf.len())
    }

    fn flush(&mut self) -> io::Result<()> {
        self.0.flush()
    }
}

/// `MakeWriter` adapter producing [`RedactingWriter`]s.
pub struct Redacting<M>(pub M);

impl<'a, M: MakeWriter<'a>> MakeWriter<'a> for Redacting<M> {
    type Writer = RedactingWriter<M::Writer>;

    fn make_writer(&'a self) -> Self::Writer {
        RedactingWriter(self.0.make_writer())
    }
}

/// Keeps the background log writer alive; logs are flushed when it is dropped.
pub struct LogGuard {
    _file: Option<WorkerGuard>,
}

fn filter() -> EnvFilter {
    EnvFilter::try_from_env("GIGEXPAND_LOG").unwrap_or_else(|_| EnvFilter::new("info"))
}

/// Installs the global subscriber. If the log directory can't be used, logs go
/// to stderr only (and the problem is logged).
pub fn init(log_dir: &Path) -> LogGuard {
    let stderr_layer = tracing_subscriber::fmt::layer()
        .with_ansi(false)
        .with_writer(Redacting(io::stderr));

    let file = std::fs::create_dir_all(log_dir).and_then(|_| {
        RollingFileAppender::builder()
            .rotation(Rotation::DAILY)
            .filename_prefix(LOG_FILE_PREFIX)
            .filename_suffix("log")
            .max_log_files(LOG_FILES_KEPT)
            .build(log_dir)
            .map_err(io::Error::other)
    });

    match file {
        Ok(appender) => {
            let (writer, guard) = tracing_appender::non_blocking(appender);
            let file_layer = tracing_subscriber::fmt::layer()
                .with_ansi(false)
                .with_writer(Redacting(writer));
            let _ = tracing_subscriber::registry()
                .with(filter())
                .with(stderr_layer)
                .with(file_layer)
                .try_init();
            LogGuard { _file: Some(guard) }
        }
        Err(e) => {
            let _ = tracing_subscriber::registry()
                .with(filter())
                .with(stderr_layer)
                .try_init();
            tracing::error!(
                "file logging disabled, cannot use {}: {e}",
                log_dir.display()
            );
            LogGuard { _file: None }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    #[test]
    fn registered_secret_is_removed() {
        set_secret("test-key-1", "f00dbabe1234deadbeef");
        let out = redact("connecting with f00dbabe1234deadbeef now, again f00dbabe1234deadbeef");
        assert_eq!(out, "connecting with [REDACTED] now, again [REDACTED]");
    }

    #[test]
    fn replacing_a_secret_redacts_the_new_value() {
        set_secret("test-key-2", "first-secret-value");
        set_secret("test-key-2", "second-secret-value");
        assert!(!redact("x second-secret-value y").contains("second-secret-value"));
    }

    #[test]
    fn short_secrets_are_ignored() {
        set_secret("test-key-3", "ab");
        assert_eq!(redact("about a tab"), "about a tab");
    }

    #[test]
    fn oauth_tokens_in_json_are_removed() {
        let line = r#"token = {"access_token":"ya29.a0AfH6SM","token_type":"Bearer","refresh_token":"1//0gLk-xyz","expiry":"2027-01-01"}"#;
        let out = redact(line);
        assert!(!out.contains("ya29.a0AfH6SM"), "{out}");
        assert!(!out.contains("1//0gLk-xyz"), "{out}");
        assert!(out.contains(r#""token_type":"Bearer""#), "{out}");
        assert!(out.contains("2027-01-01"), "{out}");
    }

    #[test]
    fn headers_flags_env_and_urls_are_removed() {
        let cases = [
            ("Authorization: Bearer abc.def.ghi-123", "abc.def.ghi-123"),
            (
                "Authorization: Basic Z2lnZXhwYW5kOnNlY3JldA==",
                "Z2lnZXhwYW5kOnNlY3JldA==",
            ),
            ("rclone rcd --rc-pass hunter2hunter2", "hunter2hunter2"),
            ("rclone rcd --rc-pass=hunter3hunter3", "hunter3hunter3"),
            ("env RCLONE_RC_PASS=zzz999zzz", "zzz999zzz"),
            ("env RCLONE_CONFIG_PASS=cfgpass777", "cfgpass777"),
            (
                "GET http://gigexpand:pw12345@127.0.0.1:5572/core/version",
                "pw12345",
            ),
            ("client_secret=GOCSPX-abcdef", "GOCSPX-abcdef"),
            ("password: \"p@ssw0rd!\"", "p@ssw0rd!"),
        ];
        for (input, secret) in cases {
            let out = redact(input);
            assert!(!out.contains(secret), "{input:?} -> {out:?}");
            assert!(out.contains(REDACTED), "{input:?} -> {out:?}");
        }
    }

    #[test]
    fn ordinary_text_is_unchanged() {
        for s in [
            "engine state changed from=starting to=running",
            "rc address http://127.0.0.1:5572/",
            "tokens are refreshed automatically",
            "Passing the health check",
        ] {
            assert_eq!(redact(s), s);
        }
    }

    #[derive(Clone, Default)]
    struct Buf(Arc<Mutex<Vec<u8>>>);
    impl Write for Buf {
        fn write(&mut self, b: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(b);
            Ok(b.len())
        }
        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    #[test]
    fn subscriber_output_is_redacted() {
        set_secret("test-key-4", "subscriber-secret-42");
        let buf = Buf::default();
        let b2 = buf.clone();
        let subscriber = tracing_subscriber::fmt()
            .with_ansi(false)
            .with_writer(Redacting(move || b2.clone()))
            .finish();
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!(
                pass = "subscriber-secret-42",
                "rc password is subscriber-secret-42"
            );
            tracing::warn!("upstream said refresh_token=abc123def");
        });
        let text = String::from_utf8(buf.0.lock().unwrap().clone()).unwrap();
        assert!(!text.contains("subscriber-secret-42"), "{text}");
        assert!(!text.contains("abc123def"), "{text}");
        assert_eq!(text.matches(REDACTED).count(), 3, "{text}");
    }
}
