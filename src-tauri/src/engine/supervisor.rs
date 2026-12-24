//! Engine supervisor.
//!
//! One background task (the *actor*) owns the engine process. Everything else
//! talks to it through a [`Supervisor`] handle (commands over a channel, status
//! through a watch channel). This keeps all process handling on one task, so
//! there are no races between "stop", "health check failed" and "process exited".

use super::backoff::{Backoff, BackoffPolicy};
use super::process::{free_local_port, random_token, LaunchSpec};
use super::rc::RcClient;
use super::state::{transition, EngineEvent, EngineState};
use serde::Serialize;
use std::path::PathBuf;
use std::process::ExitStatus;
use std::sync::{Arc, Mutex};
use std::time::{Duration, SystemTime, UNIX_EPOCH};
use tokio::io::{AsyncBufReadExt, BufReader};
use tokio::process::Child;
use tokio::sync::{mpsc, oneshot, watch};
use tokio::time::{sleep_until, timeout, Instant};

/// Name of the rc user for every session (the password is random per session).
const RC_USER: &str = "gigexpand";
/// Key under which the current rc password is registered for log redaction.
const SECRET_KEY: &str = "engine-rc-pass";

/// Called (on the supervisor task) after every status change.
pub type Notifier = Arc<dyn Fn(&EngineStatus) + Send + Sync>;

/// Static configuration of the engine and of the supervision policy.
#[derive(Debug, Clone)]
pub struct EngineConfig {
    pub binary: PathBuf,
    pub config_file: PathBuf,
    pub cache_dir: PathBuf,
    pub log_file: PathBuf,
    pub log_level: String,
    /// Interval between health checks while running.
    pub health_interval: Duration,
    /// Interval between probes while starting.
    pub startup_probe_interval: Duration,
    /// Timeout of a single rc call used as a health check.
    pub health_timeout: Duration,
    /// The engine must answer within this time after spawning, or it is killed.
    pub startup_timeout: Duration,
    /// Consecutive failed health checks after which a running engine is killed and restarted.
    pub unhealthy_kill_after: u32,
    /// Time allowed for a graceful `core/quit` before the process is killed.
    pub stop_timeout: Duration,
    pub auto_restart: bool,
    pub backoff: BackoffPolicy,
}

impl EngineConfig {
    pub fn new(
        binary: PathBuf,
        config_file: PathBuf,
        cache_dir: PathBuf,
        log_file: PathBuf,
    ) -> Self {
        Self {
            binary,
            config_file,
            cache_dir,
            log_file,
            log_level: "INFO".into(),
            health_interval: Duration::from_secs(5),
            startup_probe_interval: Duration::from_millis(200),
            health_timeout: Duration::from_secs(3),
            startup_timeout: Duration::from_secs(30),
            unhealthy_kill_after: 4,
            stop_timeout: Duration::from_secs(10),
            auto_restart: true,
            backoff: BackoffPolicy::default(),
        }
    }
}

/// Snapshot of the engine, sent to the UI.
#[derive(Debug, Clone, Serialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct EngineStatus {
    pub state: EngineState,
    /// Engine version reported by `core/version`.
    pub version: Option<String>,
    /// rc address, without credentials.
    pub rc_url: Option<String>,
    pub pid: Option<u32>,
    /// When the engine became healthy (Unix epoch, milliseconds).
    pub started_at_ms: Option<u64>,
    /// Seconds since the engine became healthy (computed when the snapshot is taken).
    pub uptime_secs: Option<u64>,
    /// Automatic restarts after crashes plus explicit restarts, in this app session.
    pub restart_count: u32,
    pub consecutive_failures: u32,
    /// Set while an automatic restart is scheduled.
    pub next_restart_in_ms: Option<u64>,
    pub last_error: Option<String>,
    #[serde(skip)]
    running_since: Option<Instant>,
}

impl Default for EngineStatus {
    fn default() -> Self {
        Self {
            state: EngineState::Stopped,
            version: None,
            rc_url: None,
            pid: None,
            started_at_ms: None,
            uptime_secs: None,
            restart_count: 0,
            consecutive_failures: 0,
            next_restart_in_ms: None,
            last_error: None,
            running_since: None,
        }
    }
}

impl EngineStatus {
    fn snapshot(&self) -> Self {
        let mut s = self.clone();
        s.uptime_secs = self.running_since.map(|t| t.elapsed().as_secs());
        s
    }
}

#[derive(Debug, thiserror::Error)]
pub enum SupervisorError {
    #[error("the engine supervisor is not running")]
    Gone,
}

enum Command {
    Start(oneshot::Sender<()>),
    Stop(oneshot::Sender<()>),
    Restart(oneshot::Sender<()>),
    SetCacheDir(PathBuf, oneshot::Sender<()>),
    Shutdown(oneshot::Sender<()>),
}

/// Cheap, cloneable handle to the supervisor task.
#[derive(Clone)]
pub struct Supervisor {
    tx: mpsc::Sender<Command>,
    status: watch::Receiver<EngineStatus>,
}

impl Supervisor {
    /// Spawns the supervisor task. Must be called from within a Tokio runtime.
    /// The engine is *not* started automatically.
    pub fn spawn(config: EngineConfig, notifier: Option<Notifier>) -> Self {
        let (tx, rx) = mpsc::channel(16);
        let (status_tx, status_rx) = watch::channel(EngineStatus::default());
        let actor = Actor {
            backoff: Backoff::new(config.backoff.clone()),
            cfg: config,
            rx,
            status_tx,
            status: EngineStatus::default(),
            notifier,
            session: None,
            restart_at: None,
            next_health: Instant::now(),
        };
        tokio::spawn(actor.run());
        Self {
            tx,
            status: status_rx,
        }
    }

    pub fn status(&self) -> EngineStatus {
        self.status.borrow().snapshot()
    }

    pub fn subscribe(&self) -> watch::Receiver<EngineStatus> {
        self.status.clone()
    }

    async fn request(
        &self,
        make: impl FnOnce(oneshot::Sender<()>) -> Command,
    ) -> Result<(), SupervisorError> {
        let (done_tx, done_rx) = oneshot::channel();
        self.tx
            .send(make(done_tx))
            .await
            .map_err(|_| SupervisorError::Gone)?;
        done_rx.await.map_err(|_| SupervisorError::Gone)
    }

    /// Starts the engine. Returns once the process is spawned (state `Starting`),
    /// or immediately if it is already running.
    pub async fn start(&self) -> Result<(), SupervisorError> {
        self.request(Command::Start).await
    }

    /// Stops the engine gracefully (rc `core/quit`, then kill after the timeout).
    /// Cancels any scheduled automatic restart.
    pub async fn stop(&self) -> Result<(), SupervisorError> {
        self.request(Command::Stop).await
    }

    pub async fn restart(&self) -> Result<(), SupervisorError> {
        self.request(Command::Restart).await
    }

    /// Changes the cache directory used from the next engine start.
    pub async fn set_cache_dir(&self, dir: PathBuf) -> Result<(), SupervisorError> {
        self.request(|tx| Command::SetCacheDir(dir, tx)).await
    }

    /// Stops the engine and ends the supervisor task. Safe to call more than once.
    pub async fn shutdown(&self) {
        let _ = self.request(Command::Shutdown).await;
    }

    /// Waits until the state satisfies `pred`, or the timeout elapses
    /// (then returns the last status as the error).
    pub async fn wait_for(
        &self,
        pred: impl Fn(&EngineStatus) -> bool,
        within: Duration,
    ) -> Result<EngineStatus, EngineStatus> {
        let mut rx = self.status.clone();
        let res = timeout(within, async {
            loop {
                if pred(&rx.borrow_and_update()) {
                    return true;
                }
                if rx.changed().await.is_err() {
                    return pred(&rx.borrow());
                }
            }
        })
        .await;
        match res {
            Ok(true) => Ok(self.status()),
            _ => Err(self.status()),
        }
    }
}

/// A running engine process.
struct Session {
    child: Child,
    rc: RcClient,
    spawned_at: Instant,
    health_failures: u32,
    stderr_tail: Arc<Mutex<Option<String>>>,
}

struct Actor {
    cfg: EngineConfig,
    rx: mpsc::Receiver<Command>,
    status_tx: watch::Sender<EngineStatus>,
    status: EngineStatus,
    notifier: Option<Notifier>,
    backoff: Backoff,
    session: Option<Session>,
    restart_at: Option<Instant>,
    next_health: Instant,
}

async fn wait_exit(session: &mut Option<Session>) -> std::io::Result<ExitStatus> {
    match session {
        Some(s) => s.child.wait().await,
        None => std::future::pending().await,
    }
}

fn far_future() -> Instant {
    Instant::now() + Duration::from_secs(86_400 * 365)
}

fn epoch_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis() as u64)
        .unwrap_or(0)
}

impl Actor {
    async fn run(mut self) {
        loop {
            let health_due = self.session.is_some() && self.status.state != EngineState::Stopping;
            let restart_at = self.restart_at.unwrap_or_else(far_future);
            tokio::select! {
                cmd = self.rx.recv() => match cmd {
                    Some(cmd) => {
                        if self.handle(cmd).await {
                            break;
                        }
                    }
                    // Every handle was dropped: clean up and end.
                    None => {
                        self.stop_engine().await;
                        break;
                    }
                },
                res = wait_exit(&mut self.session) => {
                    let reason = match res {
                        Ok(status) => format!("engine exited unexpectedly ({status})"),
                        Err(e) => format!("lost track of the engine process: {e}"),
                    };
                    self.on_crash(reason);
                }
                _ = sleep_until(self.next_health), if health_due => self.health_check().await,
                _ = sleep_until(restart_at), if self.restart_at.is_some() => {
                    self.restart_at = None;
                    self.status.restart_count += 1;
                    tracing::info!(target: "engine", attempt = self.backoff.failures(), "automatic restart");
                    self.spawn_engine();
                }
            }
        }
        tracing::debug!(target: "engine", "supervisor finished");
    }

    /// Returns `true` when the actor should end.
    async fn handle(&mut self, cmd: Command) -> bool {
        match cmd {
            Command::Start(done) => {
                match self.status.state {
                    EngineState::Stopped | EngineState::Crashed => {
                        self.restart_at = None;
                        self.backoff.reset();
                        self.spawn_engine();
                    }
                    _ => {
                        tracing::debug!(target: "engine", state = %self.status.state, "start ignored")
                    }
                }
                let _ = done.send(());
            }
            Command::Stop(done) => {
                self.stop_engine().await;
                let _ = done.send(());
            }
            Command::Restart(done) => {
                self.stop_engine().await;
                self.backoff.reset();
                self.status.restart_count += 1;
                self.spawn_engine();
                let _ = done.send(());
            }
            Command::SetCacheDir(dir, done) => {
                self.cfg.cache_dir = dir;
                let _ = done.send(());
            }
            Command::Shutdown(done) => {
                self.stop_engine().await;
                let _ = done.send(());
                return true;
            }
        }
        false
    }

    fn apply(&mut self, event: EngineEvent) {
        let from = self.status.state;
        match transition(from, event) {
            Ok(to) => {
                if to != from {
                    tracing::info!(target: "engine", %from, %to, "engine state changed");
                }
                self.status.state = to;
            }
            Err(e) => {
                tracing::error!(target: "engine", "{e}");
                debug_assert!(false, "{e}");
            }
        }
    }

    fn publish(&mut self) {
        self.status_tx.send_replace(self.status.clone());
        if let Some(notify) = &self.notifier {
            notify(&self.status.snapshot());
        }
    }

    fn spawn_engine(&mut self) {
        self.apply(EngineEvent::Start);
        self.status.next_restart_in_ms = None;
        self.status.version = None;

        let spec = match self.launch_spec() {
            Ok(spec) => spec,
            Err(e) => {
                self.publish();
                self.on_crash(format!("could not prepare the engine: {e}"));
                return;
            }
        };
        crate::logging::set_secret(SECRET_KEY, &spec.rc_pass);
        tracing::info!(target: "engine", binary = %spec.binary.display(), port = spec.port, "starting engine");

        match spec.spawn() {
            Ok(mut child) => {
                let stderr_tail = Arc::new(Mutex::new(None));
                if let Some(stderr) = child.stderr.take() {
                    let tail = stderr_tail.clone();
                    tokio::spawn(async move {
                        let mut lines = BufReader::new(stderr).lines();
                        while let Ok(Some(line)) = lines.next_line().await {
                            tracing::warn!(target: "engine", "engine stderr: {line}");
                            if let Ok(mut t) = tail.lock() {
                                *t = Some(line);
                            }
                        }
                    });
                }
                let rc = RcClient::new(spec.port, spec.rc_user.clone(), spec.rc_pass.clone());
                self.status.pid = child.id();
                self.status.rc_url = Some(rc.base_url().to_string());
                self.session = Some(Session {
                    child,
                    rc,
                    spawned_at: Instant::now(),
                    health_failures: 0,
                    stderr_tail,
                });
                self.next_health = Instant::now() + self.cfg.startup_probe_interval;
                self.publish();
            }
            Err(e) => {
                self.publish();
                self.on_crash(format!(
                    "could not start the engine ({}): {e}",
                    spec.binary.display()
                ));
            }
        }
    }

    fn launch_spec(&self) -> std::io::Result<LaunchSpec> {
        for dir in [
            self.cfg.config_file.parent(),
            Some(self.cfg.cache_dir.as_path()),
            self.cfg.log_file.parent(),
        ]
        .into_iter()
        .flatten()
        {
            std::fs::create_dir_all(dir)?;
        }
        Ok(LaunchSpec {
            binary: self.cfg.binary.clone(),
            config_file: self.cfg.config_file.clone(),
            cache_dir: self.cfg.cache_dir.clone(),
            log_file: self.cfg.log_file.clone(),
            log_level: self.cfg.log_level.clone(),
            port: free_local_port()?,
            rc_user: RC_USER.into(),
            rc_pass: random_token(24),
        })
    }

    /// The process is gone (or could not be started). Schedules a restart if allowed.
    fn on_crash(&mut self, reason: String) {
        let (ran_for, tail) = match self.session.take() {
            Some(s) => {
                let tail = s.stderr_tail.lock().ok().and_then(|t| t.clone());
                (s.spawned_at.elapsed(), tail)
            }
            None => (Duration::ZERO, None),
        };
        let mut error = reason;
        if let Some(tail) = tail {
            error.push_str(": ");
            error.push_str(&tail);
        }
        tracing::error!(target: "engine", "{error}");

        self.apply(EngineEvent::Exited);
        self.status.pid = None;
        self.status.rc_url = None;
        self.status.running_since = None;
        self.status.started_at_ms = None;

        if self.cfg.auto_restart {
            match self.backoff.on_failure(ran_for) {
                Some(delay) => {
                    self.restart_at = Some(Instant::now() + delay);
                    self.status.next_restart_in_ms = Some(delay.as_millis() as u64);
                    tracing::info!(target: "engine", delay_ms = delay.as_millis() as u64, "restart scheduled");
                }
                None => {
                    self.restart_at = None;
                    self.status.next_restart_in_ms = None;
                    error.push_str(&format!(
                        " (gave up after {} consecutive failures)",
                        self.backoff.failures() - 1
                    ));
                }
            }
        }
        self.status.consecutive_failures = self.backoff.failures();
        self.status.last_error = Some(error);
        self.publish();
    }

    async fn health_check(&mut self) {
        let state = self.status.state;
        let Some(session) = self.session.as_mut() else {
            return;
        };
        let timeout_ = self.cfg.health_timeout;

        if state == EngineState::Starting {
            match session.rc.version(timeout_).await {
                Ok(version) => {
                    session.health_failures = 0;
                    self.status.version = Some(version);
                    self.status.running_since = Some(Instant::now());
                    self.status.started_at_ms = Some(epoch_ms());
                    self.status.last_error = None;
                    self.status.consecutive_failures = self.backoff.failures();
                    self.apply(EngineEvent::HealthOk);
                    self.next_health = Instant::now() + self.cfg.health_interval;
                    self.publish();
                }
                Err(e) => {
                    if session.spawned_at.elapsed() >= self.cfg.startup_timeout {
                        let reason = format!(
                            "engine did not become ready within {} s ({e})",
                            self.cfg.startup_timeout.as_secs()
                        );
                        self.kill_and_crash(reason).await;
                    } else {
                        self.next_health = Instant::now() + self.cfg.startup_probe_interval;
                    }
                }
            }
            return;
        }

        match session.rc.noop(timeout_).await {
            Ok(()) => {
                session.health_failures = 0;
                self.next_health = Instant::now() + self.cfg.health_interval;
                if self.status.state != EngineState::Running {
                    self.status.last_error = None;
                    self.apply(EngineEvent::HealthOk);
                    self.publish();
                }
            }
            Err(e) => {
                session.health_failures += 1;
                let failures = session.health_failures;
                tracing::warn!(target: "engine", failures, "health check failed: {e}");
                if failures >= self.cfg.unhealthy_kill_after {
                    self.kill_and_crash(format!(
                        "engine stopped responding ({failures} failed health checks)"
                    ))
                    .await;
                    return;
                }
                self.next_health = Instant::now() + self.cfg.health_interval;
                self.status.last_error = Some(format!("health check failed: {e}"));
                self.apply(EngineEvent::HealthFailed);
                self.publish();
            }
        }
    }

    async fn kill_and_crash(&mut self, reason: String) {
        if let Some(session) = self.session.as_mut() {
            let _ = session.child.start_kill();
            let _ = session.child.wait().await;
        }
        self.on_crash(reason);
    }

    /// Graceful stop; also cancels a scheduled restart.
    async fn stop_engine(&mut self) {
        self.restart_at = None;
        self.backoff.reset();
        self.status.next_restart_in_ms = None;
        self.status.consecutive_failures = 0;

        let Some(mut session) = self.session.take() else {
            if self.status.state != EngineState::Stopped {
                self.apply(EngineEvent::Stop);
                self.publish();
            }
            return;
        };

        self.apply(EngineEvent::Stop);
        self.publish();
        tracing::info!(target: "engine", "stopping engine");

        // Ask nicely first. If the rc call fails the engine can't be asked, so
        // only give it a short grace period before killing it.
        let grace = match session.rc.quit(self.cfg.health_timeout).await {
            Ok(()) => self.cfg.stop_timeout,
            Err(e) => {
                tracing::warn!(target: "engine", "core/quit failed: {e}");
                Duration::from_secs(1).min(self.cfg.stop_timeout)
            }
        };
        match timeout(grace, session.child.wait()).await {
            Ok(Ok(status)) => tracing::info!(target: "engine", %status, "engine exited"),
            Ok(Err(e)) => tracing::warn!(target: "engine", "waiting for engine failed: {e}"),
            Err(_) => {
                tracing::warn!(target: "engine", "engine did not exit in time; killing it");
                let _ = session.child.start_kill();
                let _ = session.child.wait().await;
            }
        }

        self.apply(EngineEvent::Exited);
        self.status.pid = None;
        self.status.rc_url = None;
        self.status.running_since = None;
        self.status.started_at_ms = None;
        self.status.last_error = None;
        self.publish();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(binary: &str, tmp: &tempfile::TempDir) -> EngineConfig {
        let dir = tmp.path();
        let mut cfg = EngineConfig::new(
            PathBuf::from(binary),
            dir.join("rclone.conf"),
            dir.join("cache"),
            dir.join("engine.log"),
        );
        cfg.backoff = BackoffPolicy {
            initial: Duration::from_millis(20),
            max: Duration::from_millis(50),
            multiplier: 2,
            stable_after: Duration::from_secs(60),
            max_attempts: Some(3),
        };
        cfg
    }

    #[tokio::test]
    async fn missing_binary_crashes_then_gives_up() {
        let tmp = tempfile::TempDir::new().unwrap();
        let sup = Supervisor::spawn(config("/nonexistent/gigexpand-engine", &tmp), None);
        assert_eq!(sup.status().state, EngineState::Stopped);
        sup.start().await.unwrap();
        let st = sup
            .wait_for(
                |s| s.state == EngineState::Crashed && s.next_restart_in_ms.is_none(),
                Duration::from_secs(5),
            )
            .await
            .expect("gives up");
        assert_eq!(st.restart_count, 3);
        assert!(st.last_error.unwrap().contains("gave up"));
        sup.stop().await.unwrap();
        assert_eq!(sup.status().state, EngineState::Stopped);
        sup.shutdown().await;
        // After shutdown, commands report that the supervisor is gone.
        assert!(sup.start().await.is_err());
    }

    #[tokio::test]
    async fn stop_cancels_scheduled_restart() {
        let tmp = tempfile::TempDir::new().unwrap();
        let mut cfg = config("/nonexistent/gigexpand-engine", &tmp);
        cfg.backoff.initial = Duration::from_secs(30);
        cfg.backoff.max = Duration::from_secs(30);
        let sup = Supervisor::spawn(cfg, None);
        sup.start().await.unwrap();
        let st = sup
            .wait_for(|s| s.state == EngineState::Crashed, Duration::from_secs(5))
            .await
            .unwrap();
        assert_eq!(st.next_restart_in_ms, Some(30_000));
        sup.stop().await.unwrap();
        let st = sup.status();
        assert_eq!(st.state, EngineState::Stopped);
        assert_eq!(st.next_restart_in_ms, None);
        sup.shutdown().await;
    }

    #[tokio::test]
    async fn notifier_sees_every_change() {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let s2 = seen.clone();
        let notifier: Notifier =
            Arc::new(move |st: &EngineStatus| s2.lock().unwrap().push(st.state));
        let tmp = tempfile::TempDir::new().unwrap();
        let mut cfg = config("/nonexistent/gigexpand-engine", &tmp);
        cfg.auto_restart = false;
        let sup = Supervisor::spawn(cfg, Some(notifier));
        sup.start().await.unwrap();
        sup.stop().await.unwrap();
        sup.shutdown().await;
        let seen = seen.lock().unwrap().clone();
        assert_eq!(
            seen,
            vec![
                EngineState::Starting,
                EngineState::Crashed,
                EngineState::Stopped
            ]
        );
    }
}
