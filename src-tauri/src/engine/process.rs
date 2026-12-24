//! Building and spawning the engine process, with platform-specific safety nets
//! so that the engine never outlives the app.

use std::io;
use std::net::{Ipv4Addr, TcpListener};
use std::path::PathBuf;
use std::process::Stdio;
use tokio::process::{Child, Command};

/// Everything needed to launch one engine session.
#[derive(Clone)]
pub struct LaunchSpec {
    pub binary: PathBuf,
    pub config_file: PathBuf,
    pub cache_dir: PathBuf,
    pub log_file: PathBuf,
    pub log_level: String,
    pub port: u16,
    pub rc_user: String,
    pub rc_pass: String,
}

impl std::fmt::Debug for LaunchSpec {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("LaunchSpec")
            .field("binary", &self.binary)
            .field("config_file", &self.config_file)
            .field("cache_dir", &self.cache_dir)
            .field("log_file", &self.log_file)
            .field("port", &self.port)
            .field("rc_user", &self.rc_user)
            .field("rc_pass", &"[REDACTED]")
            .finish()
    }
}

impl LaunchSpec {
    /// Command-line arguments. Credentials are *not* included: they are passed
    /// through environment variables so they do not show up in process listings.
    pub fn args(&self) -> Vec<String> {
        vec![
            "rcd".into(),
            "--rc-addr".into(),
            format!("127.0.0.1:{}", self.port),
            "--config".into(),
            self.config_file.display().to_string(),
            "--cache-dir".into(),
            self.cache_dir.display().to_string(),
            "--log-file".into(),
            self.log_file.display().to_string(),
            "--log-level".into(),
            self.log_level.clone(),
            "--log-file-max-size".into(),
            "10M".into(),
            "--log-file-max-backups".into(),
            "5".into(),
        ]
    }

    /// Environment for the child. rclone maps every flag to `RCLONE_<FLAG>`.
    pub fn env(&self) -> Vec<(&'static str, String)> {
        vec![
            ("RCLONE_RC_USER", self.rc_user.clone()),
            ("RCLONE_RC_PASS", self.rc_pass.clone()),
        ]
    }

    /// Builds the command with all safety settings applied.
    pub fn command(&self) -> Command {
        let mut cmd = Command::new(&self.binary);
        cmd.args(self.args())
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::piped())
            // Last-resort cleanup if the supervisor task is dropped.
            .kill_on_drop(true);
        // Do not let a user's own rclone environment change the engine's behaviour.
        for (key, _) in std::env::vars_os() {
            if key
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("RCLONE_")
            {
                cmd.env_remove(key);
            }
        }
        for (k, v) in self.env() {
            cmd.env(k, v);
        }
        platform::configure(&mut cmd);
        cmd
    }

    /// Spawns the engine and attaches it to the platform's "kill with parent" mechanism.
    pub fn spawn(&self) -> io::Result<Child> {
        let child = self.command().spawn()?;
        platform::after_spawn(&child);
        Ok(child)
    }
}

/// Finds a free TCP port on 127.0.0.1.
///
/// There is a small window between releasing the port and the engine binding it;
/// if another process grabs it, the engine exits and the supervisor retries with a new port.
pub fn free_local_port() -> io::Result<u16> {
    let listener = TcpListener::bind((Ipv4Addr::LOCALHOST, 0))?;
    Ok(listener.local_addr()?.port())
}

/// Random hex token from the OS CSPRNG.
pub fn random_token(bytes: usize) -> String {
    let mut buf = vec![0u8; bytes];
    getrandom::fill(&mut buf).expect("OS random number generator is available");
    buf.iter().map(|b| format!("{b:02x}")).collect()
}

#[cfg(target_os = "linux")]
mod platform {
    use tokio::process::{Child, Command};

    pub fn configure(cmd: &mut Command) {
        // Own process group: a Ctrl+C in a terminal goes to the app, which then
        // stops the engine itself, instead of both racing.
        cmd.process_group(0);
        let parent = std::process::id() as libc::pid_t;
        // SAFETY: only async-signal-safe libc calls between fork and exec.
        unsafe {
            cmd.pre_exec(move || {
                // Kill the engine if the app dies without cleaning up (crash, SIGKILL).
                if libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGKILL, 0, 0, 0) != 0 {
                    return Err(std::io::Error::last_os_error());
                }
                // The parent may already have died before prctl took effect.
                if libc::getppid() != parent {
                    return Err(std::io::Error::other("parent exited"));
                }
                Ok(())
            });
        }
    }

    pub fn after_spawn(_child: &Child) {}
}

#[cfg(windows)]
mod platform {
    use std::sync::OnceLock;
    use tokio::process::{Child, Command};
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::System::JobObjects::{
        AssignProcessToJobObject, CreateJobObjectW, JobObjectExtendedLimitInformation,
        SetInformationJobObject, JOBOBJECT_EXTENDED_LIMIT_INFORMATION,
        JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE,
    };
    use windows_sys::Win32::System::Threading::CREATE_NO_WINDOW;

    pub fn configure(cmd: &mut Command) {
        // The engine is a console program; never flash a console window.
        cmd.creation_flags(CREATE_NO_WINDOW);
    }

    /// A job object that kills every assigned process when the app's handle to it
    /// is closed, which Windows does automatically when the app exits or is killed.
    struct Job(HANDLE);
    // SAFETY: a job handle is a kernel object handle usable from any thread.
    unsafe impl Send for Job {}
    unsafe impl Sync for Job {}

    static JOB: OnceLock<Option<Job>> = OnceLock::new();

    fn job() -> Option<&'static Job> {
        JOB.get_or_init(|| {
            // SAFETY: plain Win32 calls with valid pointers; the handle is intentionally
            // kept open for the lifetime of the process.
            unsafe {
                let handle = CreateJobObjectW(std::ptr::null(), std::ptr::null());
                if handle.is_null() {
                    tracing::warn!(
                        "CreateJobObjectW failed: {}",
                        std::io::Error::last_os_error()
                    );
                    return None;
                }
                let mut info: JOBOBJECT_EXTENDED_LIMIT_INFORMATION = std::mem::zeroed();
                info.BasicLimitInformation.LimitFlags = JOB_OBJECT_LIMIT_KILL_ON_JOB_CLOSE;
                let ok = SetInformationJobObject(
                    handle,
                    JobObjectExtendedLimitInformation,
                    &info as *const JOBOBJECT_EXTENDED_LIMIT_INFORMATION
                        as *const core::ffi::c_void,
                    std::mem::size_of::<JOBOBJECT_EXTENDED_LIMIT_INFORMATION>() as u32,
                );
                if ok == 0 {
                    tracing::warn!(
                        "SetInformationJobObject failed: {}",
                        std::io::Error::last_os_error()
                    );
                    CloseHandle(handle);
                    return None;
                }
                Some(Job(handle))
            }
        })
        .as_ref()
    }

    pub fn after_spawn(child: &Child) {
        let (Some(job), Some(raw)) = (job(), child.raw_handle()) else {
            return;
        };
        // SAFETY: both handles are valid for the duration of the call.
        let ok = unsafe { AssignProcessToJobObject(job.0, raw as HANDLE) };
        if ok == 0 {
            tracing::warn!(
                "AssignProcessToJobObject failed: {}",
                std::io::Error::last_os_error()
            );
        }
    }
}

#[cfg(not(any(target_os = "linux", windows)))]
mod platform {
    use tokio::process::{Child, Command};

    pub fn configure(cmd: &mut Command) {
        cmd.process_group(0);
    }

    pub fn after_spawn(_child: &Child) {}
}

#[cfg(test)]
mod tests {
    use super::*;

    fn spec() -> LaunchSpec {
        LaunchSpec {
            binary: PathBuf::from("rclone"),
            config_file: PathBuf::from("/cfg/rclone.conf"),
            cache_dir: PathBuf::from("/cache"),
            log_file: PathBuf::from("/logs/engine.log"),
            log_level: "INFO".into(),
            port: 40123,
            rc_user: "gigexpand".into(),
            rc_pass: "topsecretpassword".into(),
        }
    }

    #[test]
    fn args_bind_loopback_and_use_private_paths() {
        let args = spec().args();
        assert_eq!(args[0], "rcd");
        let joined = args.join(" ");
        assert!(joined.contains("--rc-addr 127.0.0.1:40123"));
        assert!(joined.contains("--config /cfg/rclone.conf"));
        assert!(joined.contains("--cache-dir /cache"));
        assert!(joined.contains("--log-file /logs/engine.log"));
    }

    #[test]
    fn password_is_never_on_the_command_line_or_in_debug() {
        let s = spec();
        assert!(!s.args().join(" ").contains("topsecretpassword"));
        assert!(!format!("{s:?}").contains("topsecretpassword"));
        assert!(s
            .env()
            .iter()
            .any(|(k, v)| *k == "RCLONE_RC_PASS" && v == "topsecretpassword"));
    }

    #[test]
    fn free_port_is_nonzero() {
        assert_ne!(free_local_port().unwrap(), 0);
    }

    #[test]
    fn random_tokens_are_hex_and_unique() {
        let a = random_token(24);
        let b = random_token(24);
        assert_eq!(a.len(), 48);
        assert!(a.chars().all(|c| c.is_ascii_hexdigit()));
        assert_ne!(a, b);
    }
}
