//! Integration tests against the real engine binary.
//!
//! Engine location: `GIGEXPAND_ENGINE`, or else the sidecar
//! `src-tauri/binaries/rclone-<target-triple>[.exe]` (created by `engine/build-engine.*`).
//! If neither exists the tests are skipped, unless `GIGEXPAND_REQUIRE_ENGINE=1`
//! (set in CI), in which case they fail.
//!
//! Each test uses its own temporary directory, and the leftover-process check
//! looks for any engine process whose command line mentions that directory.

use gigexpand_lib::engine::backoff::BackoffPolicy;
use gigexpand_lib::engine::rc::RcClient;
use gigexpand_lib::engine::{EngineConfig, EngineState, EngineStatus, Supervisor};
use std::path::{Path, PathBuf};
use std::time::Duration;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System, UpdateKind};
use tempfile::TempDir;

const READY: Duration = Duration::from_secs(30);
const CYCLES: usize = 20;

fn engine_binary() -> Option<PathBuf> {
    if let Some(p) = std::env::var_os("GIGEXPAND_ENGINE").filter(|p| !p.is_empty()) {
        let p = PathBuf::from(p);
        assert!(
            p.is_file(),
            "GIGEXPAND_ENGINE={} does not exist",
            p.display()
        );
        return Some(p);
    }
    let sidecar = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("binaries")
        .join(format!(
            "rclone-{}{}",
            env!("GIGEXPAND_TARGET_TRIPLE"),
            std::env::consts::EXE_SUFFIX
        ));
    if sidecar.is_file() {
        return Some(sidecar);
    }
    if std::env::var("GIGEXPAND_REQUIRE_ENGINE").as_deref() == Ok("1") {
        panic!("engine binary not found: set GIGEXPAND_ENGINE or build the sidecar");
    }
    None
}

macro_rules! require_engine {
    () => {
        match engine_binary() {
            Some(b) => b,
            None => {
                eprintln!("SKIPPED: no engine binary (set GIGEXPAND_ENGINE)");
                return;
            }
        }
    };
}

fn test_config(binary: PathBuf, dir: &TempDir) -> EngineConfig {
    let root = dir.path();
    let mut cfg = EngineConfig::new(
        binary,
        root.join("data").join("engine").join("rclone.conf"),
        root.join("cache"),
        root.join("logs").join("engine.log"),
    );
    cfg.health_interval = Duration::from_millis(250);
    cfg.health_timeout = Duration::from_secs(2);
    cfg.stop_timeout = Duration::from_secs(10);
    cfg.backoff = BackoffPolicy {
        initial: Duration::from_millis(200),
        max: Duration::from_secs(2),
        multiplier: 2,
        stable_after: Duration::from_secs(60),
        max_attempts: Some(5),
    };
    cfg
}

/// Engine processes whose command line refers to `marker` (the test's temp dir).
fn engine_processes(marker: &Path) -> Vec<u32> {
    let mut sys = System::new();
    sys.refresh_processes_specifics(
        ProcessesToUpdate::All,
        true,
        ProcessRefreshKind::nothing().with_cmd(UpdateKind::Always),
    );
    let marker = marker.to_string_lossy().to_string();
    sys.processes()
        .iter()
        .filter(|(_, p)| {
            !matches!(p.status(), sysinfo::ProcessStatus::Zombie)
                && p.cmd()
                    .iter()
                    .any(|a| a.to_string_lossy().contains(&marker))
        })
        .map(|(pid, _)| pid.as_u32())
        .collect()
}

fn process_alive(pid: u32) -> bool {
    let mut sys = System::new();
    let pid = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    sys.process(pid)
        .is_some_and(|p| !matches!(p.status(), sysinfo::ProcessStatus::Zombie))
}

fn kill_process(pid: u32) {
    let mut sys = System::new();
    let pid = Pid::from_u32(pid);
    sys.refresh_processes_specifics(
        ProcessesToUpdate::Some(&[pid]),
        true,
        ProcessRefreshKind::nothing(),
    );
    let p = sys.process(pid).expect("engine process exists");
    assert!(p.kill(), "kill signal sent");
}

async fn wait_state(sup: &Supervisor, want: EngineState) -> EngineStatus {
    sup.wait_for(|s| s.state == want, READY)
        .await
        .unwrap_or_else(|last| panic!("expected {want}, last status: {last:#?}"))
}

async fn assert_no_leftovers(dir: &TempDir) {
    // Allow the OS a moment to tear the process down.
    for _ in 0..50 {
        if engine_processes(dir.path()).is_empty() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(100)).await;
    }
    panic!(
        "leftover engine processes: {:?}",
        engine_processes(dir.path())
    );
}

fn port_of(status: &EngineStatus) -> u16 {
    let url = status.rc_url.as_deref().expect("rc url while running");
    url.trim_end_matches('/')
        .rsplit(':')
        .next()
        .and_then(|p| p.parse().ok())
        .expect("port in rc url")
}

#[tokio::test(flavor = "multi_thread")]
async fn start_stop_cycles_are_reliable() {
    let binary = require_engine!();
    let dir = TempDir::new().unwrap();
    let sup = Supervisor::spawn(test_config(binary, &dir), None);

    let mut pids = Vec::new();
    for cycle in 1..=CYCLES {
        sup.start().await.unwrap();
        let st = wait_state(&sup, EngineState::Running).await;
        let version = st.version.clone().expect("version after health check");
        assert!(version.starts_with('v'), "cycle {cycle}: version {version}");
        let pid = st.pid.expect("pid while running");
        assert!(process_alive(pid), "cycle {cycle}: engine process alive");
        assert!(st
            .rc_url
            .as_deref()
            .unwrap()
            .starts_with("http://127.0.0.1:"));
        pids.push(pid);

        sup.stop().await.unwrap();
        let st = sup.status();
        assert_eq!(st.state, EngineState::Stopped, "cycle {cycle}");
        assert_eq!(st.pid, None);
        assert!(
            !process_alive(pid),
            "cycle {cycle}: engine process gone after stop"
        );
    }
    pids.sort_unstable();
    pids.dedup();
    assert_eq!(pids.len(), CYCLES, "every cycle ran a new process");
    assert_eq!(sup.status().restart_count, 0);

    sup.shutdown().await;
    assert_no_leftovers(&dir).await;

    // The engine wrote its own log into the configured location.
    assert!(dir.path().join("logs").join("engine.log").is_file());
}

#[tokio::test(flavor = "multi_thread")]
async fn crashed_engine_is_restarted_automatically() {
    let binary = require_engine!();
    let dir = TempDir::new().unwrap();
    let sup = Supervisor::spawn(test_config(binary, &dir), None);

    sup.start().await.unwrap();
    let first = wait_state(&sup, EngineState::Running).await;
    let first_pid = first.pid.unwrap();

    for round in 1..=3u32 {
        let pid = sup.status().pid.unwrap();
        let mut rx = sup.subscribe();
        kill_process(pid);

        // The supervisor notices the crash ...
        let crashed = tokio::time::timeout(READY, async {
            loop {
                rx.changed().await.unwrap();
                let s = rx.borrow_and_update().clone();
                if s.state == EngineState::Crashed {
                    return s;
                }
            }
        })
        .await
        .expect("crash detected");
        assert!(crashed.next_restart_in_ms.is_some(), "restart scheduled");
        assert!(crashed.last_error.unwrap().contains("exited unexpectedly"));

        // ... and brings the engine back.
        let st = sup
            .wait_for(
                |s| s.state == EngineState::Running && s.pid != Some(pid),
                READY,
            )
            .await
            .expect("engine restarted");
        assert_eq!(st.restart_count, round);
        assert!(!process_alive(pid));
        assert!(process_alive(st.pid.unwrap()));
    }
    assert_ne!(sup.status().pid, Some(first_pid));

    sup.stop().await.unwrap();
    sup.shutdown().await;
    assert_no_leftovers(&dir).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn restart_command_replaces_the_process() {
    let binary = require_engine!();
    let dir = TempDir::new().unwrap();
    let sup = Supervisor::spawn(test_config(binary, &dir), None);
    sup.start().await.unwrap();
    let before = wait_state(&sup, EngineState::Running).await;

    sup.restart().await.unwrap();
    let after = wait_state(&sup, EngineState::Running).await;
    assert_ne!(before.pid, after.pid);
    assert_eq!(after.restart_count, 1);
    assert!(!process_alive(before.pid.unwrap()));

    sup.shutdown().await;
    assert_no_leftovers(&dir).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn rc_requires_the_session_password() {
    let binary = require_engine!();
    let dir = TempDir::new().unwrap();
    let sup = Supervisor::spawn(test_config(binary, &dir), None);
    sup.start().await.unwrap();
    let st = wait_state(&sup, EngineState::Running).await;

    let intruder = RcClient::new(port_of(&st), "gigexpand".into(), "wrong-password".into());
    let err = intruder
        .noop(Duration::from_secs(2))
        .await
        .expect_err("wrong password is rejected");
    assert!(err.to_string().contains("401"), "{err}");

    sup.shutdown().await;
    assert_no_leftovers(&dir).await;
}

#[tokio::test(flavor = "multi_thread")]
async fn dropping_the_supervisor_stops_the_engine() {
    let binary = require_engine!();
    let dir = TempDir::new().unwrap();
    let sup = Supervisor::spawn(test_config(binary, &dir), None);
    sup.start().await.unwrap();
    let pid = wait_state(&sup, EngineState::Running).await.pid.unwrap();
    drop(sup);
    assert_no_leftovers(&dir).await;
    assert!(!process_alive(pid));
}

#[cfg(unix)]
#[tokio::test(flavor = "multi_thread")]
async fn hung_engine_becomes_unhealthy_and_is_replaced() {
    let binary = require_engine!();
    let dir = TempDir::new().unwrap();
    let mut cfg = test_config(binary, &dir);
    cfg.health_timeout = Duration::from_millis(300);
    cfg.unhealthy_kill_after = 3;
    let sup = Supervisor::spawn(cfg, None);
    sup.start().await.unwrap();
    let pid = wait_state(&sup, EngineState::Running).await.pid.unwrap();

    // Freeze the process: it stays alive but stops answering.
    let mut sys = System::new();
    sys.refresh_processes(ProcessesToUpdate::Some(&[Pid::from_u32(pid)]), true);
    sys.process(Pid::from_u32(pid))
        .unwrap()
        .kill_with(sysinfo::Signal::Stop)
        .expect("SIGSTOP supported");

    wait_state(&sup, EngineState::Unhealthy).await;
    let st = sup
        .wait_for(
            |s| s.state == EngineState::Running && s.pid != Some(pid),
            READY,
        )
        .await
        .expect("replaced by a fresh engine");
    assert_eq!(st.restart_count, 1);
    assert!(!process_alive(pid));

    sup.shutdown().await;
    assert_no_leftovers(&dir).await;
}
