//! Non-blocking launch session and background worker orchestration.
//!
//! [`LaunchSession::begin_request`] spawns a worker thread and returns immediately. All HTTP,
//! hashing, file I/O, extraction, runtime installation and process handling happen on that worker.
//! [`LaunchSession::poll`] only drains worker events with `try_recv()`, and [`LaunchSession::stop`]
//! sets cancellation flags / kills the child promptly.

use std::collections::VecDeque;
use std::fs;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, Sender, TryRecvError, channel};
use std::sync::{Arc, Mutex};
use std::thread;

use less_core::{Instance, Loader, LogLevel};
use less_error::Result;
use less_minecraft::{
    AssetIndex, DownloadTask, LaunchOptions, LaunchPaths, Platform,
};

use less_auth::resolve_auth;
use less_http_client::HttpClient;
use less_logging::LogFactory;
use less_paths::{AppPaths, safe_join};

use crate::download::download_task;
use crate::error::{check_cancelled, is_cancelled};
use crate::loader::{ensure_loader_supported, profile_version_id};
use crate::model::{
    LaunchPhase, LaunchRequest, LaunchStage, LaunchUpdate, LaunchUpdateKind, ProgressSnapshot,
    STEP_DELAY, format_bytes,
};
use crate::natives::{extract_natives, native_archives};
use crate::plan::{
    asset_object_tasks, base_tasks, known_total_bytes, read_asset_index_file,
    resolve_selected_version,
};
use crate::process::{ChildSlot, kill_child, spawn_game};
use crate::reporter::Reporter;
use crate::runtime::{ensure_java_executable, resolve_java_runtime};

#[derive(Clone, Debug, PartialEq)]
struct Step {
    phase: LaunchPhase,
    level: LogLevel,
    message: String,
}

/// Launch state machine and real background worker handle.
#[derive(Debug)]
pub struct LaunchSession {
    phase: LaunchPhase,
    /// Legacy simulated flow fields (kept for scenes/tests compatibility).
    next_step: usize,
    next_at: f64,
    steps: Vec<Step>,
    simulated: bool,
    instance_name: String,
    /// Real worker event receiver, if a launch is active.
    rx: Option<Receiver<LaunchUpdate>>,
    cancel: Option<Arc<AtomicBool>>,
    child: Option<ChildSlot>,
    progress: Option<ProgressSnapshot>,
}

impl Default for LaunchSession {
    fn default() -> Self {
        LaunchSession {
            phase: LaunchPhase::Idle,
            next_step: 0,
            next_at: 0.0,
            steps: Vec::new(),
            simulated: true,
            instance_name: String::new(),
            rx: None,
            cancel: None,
            child: None,
            progress: None,
        }
    }
}

impl LaunchSession {
    pub fn new() -> Self {
        Self::default()
    }

    pub const fn phase(&self) -> LaunchPhase {
        self.phase
    }

    /// Overall progress percentage.
    ///
    /// Real launches use downloaded byte progress while busy (capped at 99%) and return 100 once
    /// running; the legacy simulation returns the phase milestones.
    pub fn progress(&self) -> u8 {
        if self.simulated {
            return self.phase.progress();
        }
        if self.phase == LaunchPhase::Running {
            return 100;
        }
        if let Some(snapshot) = &self.progress
            && snapshot.total_bytes > 0
        {
            let percent = (snapshot.ratio() * 100.0).round() as u8;
            return if self.phase.is_busy() {
                percent.min(99)
            } else {
                percent
            };
        }
        self.phase.progress()
    }

    pub fn progress_snapshot(&self) -> Option<&ProgressSnapshot> {
        self.progress.as_ref()
    }

    /// Clock time of the next scheduled legacy step, if one is pending.
    pub fn next_due(&self) -> Option<f64> {
        if self.simulated {
            self.phase.is_busy().then_some(self.next_at)
        } else {
            None
        }
    }

    /// True while a real worker still holds a channel or the session is not idle.
    pub fn is_active(&self) -> bool {
        if self.simulated {
            self.phase != LaunchPhase::Idle
        } else {
            self.phase != LaunchPhase::Idle || self.rx.is_some()
        }
    }

    pub fn instance_name(&self) -> &str {
        &self.instance_name
    }

    fn build_steps(inst: &Instance) -> Vec<Step> {
        let auth = if inst.loader == Loader::Vanilla {
            String::new()
        } else {
            format!(" (loader {})", inst.loader)
        };
        vec![
            Step {
                phase: LaunchPhase::Preparing,
                level: LogLevel::Info,
                message: format!(
                    "[Launcher] Verifying configuration files for {} ({}{})...",
                    inst.name, inst.version, auth
                ),
            },
            Step {
                phase: LaunchPhase::Resources,
                level: LogLevel::Info,
                message: "[Assets] Checking 3,412 sound and texture objects...".into(),
            },
            Step {
                phase: LaunchPhase::StartingJvm,
                level: LogLevel::Info,
                message: format!(
                    "[JVM] Allocating -Xmx{}G -XX:+UseG1GC with JDK 21...",
                    inst.ram_gb
                ),
            },
            Step {
                phase: LaunchPhase::Running,
                level: LogLevel::Info,
                message: format!(
                    "[Client] Minecraft {} ({}) launched successfully!",
                    inst.version, inst.loader
                ),
            },
        ]
    }

    /// Legacy timed simulation used by scene snapshots and existing tests.
    ///
    /// For the real manifest-driven launch use [`LaunchSession::begin_request`].
    pub fn begin(&mut self, now: f64, inst: &Instance) -> Option<LaunchUpdate> {
        if self.phase != LaunchPhase::Idle {
            return None;
        }
        self.simulated = true;
        self.rx = None;
        self.cancel = None;
        self.child = None;
        self.progress = None;
        self.steps = Self::build_steps(inst);
        self.instance_name.clone_from(&inst.name);
        self.next_step = 0;
        let first = self.fire_next();
        self.next_at = now + STEP_DELAY;
        first
    }

    /// Starts the real manifest-driven launch on a worker thread.
    ///
    /// Returns immediately with a `Preparing` update. Progress and logs arrive through
    /// [`LaunchSession::poll`].
    pub fn begin_request(&mut self, _now: f64, request: LaunchRequest) -> Option<LaunchUpdate> {
        if self.phase != LaunchPhase::Idle || self.rx.is_some() {
            return None;
        }
        self.simulated = false;
        self.steps.clear();
        self.next_step = 0;
        self.next_at = 0.0;
        self.progress = None;
        self.instance_name = request.instance.name.clone();
        let cancel = Arc::new(AtomicBool::new(false));
        let child: ChildSlot = Arc::new(Mutex::new(None));
        let (tx, rx) = channel();

        let worker_cancel = cancel.clone();
        let worker_child = child.clone();
        let worker_tx = tx.clone();
        let version = request.instance.version.clone();
        let loader = request.instance.loader;
        let name = request.instance.name.clone();
        thread::spawn(move || {
            run_worker(request, worker_tx, worker_cancel, worker_child);
        });

        self.cancel = Some(cancel);
        self.child = Some(child);
        self.rx = Some(rx);
        self.phase = LaunchPhase::Preparing;
        Some(LaunchUpdate::log(
            LaunchPhase::Preparing,
            LogLevel::Info,
            format!("[Launcher] Preparing launch for {name} (Minecraft {version}, {loader})..."),
        ))
    }

    fn fire_next(&mut self) -> Option<LaunchUpdate> {
        let step = self.steps.get(self.next_step)?.clone();
        self.next_step += 1;
        self.phase = step.phase;
        let mut update = LaunchUpdate::log(step.phase, step.level, step.message);
        if step.phase == LaunchPhase::Running {
            update.kind = LaunchUpdateKind::Started;
        }
        Some(update)
    }

    /// Advances the session and returns every update currently available.
    ///
    /// In real mode this only calls `try_recv()` and never blocks; `now` is used by the legacy
    /// simulated flow.
    pub fn poll(&mut self, now: f64) -> Vec<LaunchUpdate> {
        if self.simulated {
            return self.poll_simulated(now);
        }
        let mut updates = Vec::new();
        let mut disconnected = false;
        {
            let mut drained = Vec::new();
            if let Some(rx) = &self.rx {
                loop {
                    match rx.try_recv() {
                        Ok(update) => drained.push(update),
                        Err(TryRecvError::Empty) => break,
                        Err(TryRecvError::Disconnected) => {
                            disconnected = true;
                            break;
                        }
                    }
                }
            }
            for update in drained {
                self.apply_event(&update);
                updates.push(update);
            }
        }
        if disconnected {
            self.rx = None;
            self.cancel = None;
            self.child = None;
            if self.phase != LaunchPhase::Idle {
                self.phase = LaunchPhase::Idle;
                updates.push(LaunchUpdate::failed(
                    "[Launcher] Launch worker stopped unexpectedly.",
                ));
            }
        }
        updates
    }

    fn poll_simulated(&mut self, now: f64) -> Vec<LaunchUpdate> {
        let mut updates = Vec::new();
        if !self.phase.is_busy() {
            return updates;
        }
        while now + 1e-9 >= self.next_at {
            let Some(update) = self.fire_next() else {
                break;
            };
            updates.push(update);
            if !self.phase.is_busy() {
                break;
            }
            self.next_at += STEP_DELAY;
        }
        updates
    }

    fn apply_event(&mut self, update: &LaunchUpdate) {
        self.phase = update.phase;
        if let Some(snapshot) = &update.progress {
            self.progress = Some(snapshot.clone());
        }
        if matches!(update.kind, LaunchUpdateKind::Finished | LaunchUpdateKind::Failed) {
            self.rx = None;
            self.cancel = None;
            self.child = None;
        }
    }

    /// Stops a running session, or cancels a launch still in progress, without blocking.
    pub fn stop(&mut self) -> Option<LaunchUpdate> {
        if self.phase == LaunchPhase::Idle {
            return None;
        }
        let was_launching = self.phase.is_busy();
        let message = if was_launching {
            format!("[Launcher] Launch cancelled for {}.", self.instance_name)
        } else {
            "[Process] User requested closing the Minecraft client (code 0).".to_string()
        };
        if !self.simulated {
            if let Some(cancel) = &self.cancel {
                cancel.store(true, Ordering::SeqCst);
            }
            if let Some(child) = &self.child {
                kill_child(child);
            }
            self.rx = None;
            self.cancel = None;
            self.child = None;
        }
        self.phase = LaunchPhase::Idle;
        self.steps.clear();
        self.next_step = 0;
        self.next_at = 0.0;
        self.progress = None;
        Some(LaunchUpdate::finished(
            LaunchPhase::Idle,
            LogLevel::Warn,
            message,
        ))
    }
}

fn run_worker(
    request: LaunchRequest,
    tx: Sender<LaunchUpdate>,
    cancel: Arc<AtomicBool>,
    child_slot: ChildSlot,
) {
    let mut reporter = Reporter::new(tx.clone(), LaunchPhase::Preparing, LaunchStage::Preparing);
    if let Err(err) = execute_launch(&request, &tx, &cancel, &child_slot, &mut reporter) {
        if is_cancelled(&err) || cancel.load(Ordering::SeqCst) {
            return;
        }
        reporter.failed(format!("[Launcher] Launch failed: {err}"));
    }
}

fn execute_launch(
    request: &LaunchRequest,
    tx: &Sender<LaunchUpdate>,
    cancel: &Arc<AtomicBool>,
    child_slot: &ChildSlot,
    reporter: &mut Reporter,
) -> Result<()> {
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let paths = AppPaths::resolve(request.data_root.as_deref())?;
    let log_factory = LogFactory::new(paths.logs_dir().join("client.log"))?;
    reporter.set_log_factory(Some(log_factory));
    ensure_loader_supported(request.instance.loader)?;
    let client = HttpClient::new();
    let mut platform = request.platform.clone().unwrap_or_else(Platform::current);
    if request.resolution.is_some() {
        platform
            .features
            .insert("has_custom_resolution".to_string(), true);
    }

    let version_id = profile_version_id(&request.instance.version, request.instance.loader);
    reporter.log(
        LogLevel::Info,
        format!("[Launcher] Fetching version manifest and Minecraft {version_id}..."),
    );
    let resolved = resolve_selected_version(
        &client,
        &request.endpoints.manifest_url,
        version_id,
        &platform,
    )?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    reporter.log(
        LogLevel::Info,
        format!(
            "[Launcher] Resolved Minecraft {} (Java {}, {} libraries)",
            resolved.id,
            resolved.java_major,
            resolved.libraries.len()
        ),
    );

    // --- Resources: downloads, verification, natives and runtime ---
    reporter.set_phase(LaunchPhase::Resources);
    reporter.log(
        LogLevel::Info,
        format!(
            "[Resources] Downloading files under {}...",
            paths.root().display()
        ),
    );

    let mut queue: VecDeque<DownloadTask> = base_tasks(&resolved).into();
    let index_path = resolved
        .asset_index
        .as_ref()
        .map(|index| format!("assets/indexes/{}.json", index.id));
    if let Some(index_path) = &index_path
        && let Some(position) = queue.iter().position(|task| &task.path == index_path)
        && let Some(task) = queue.remove(position)
    {
        // The asset index must be parsed before asset object tasks can be queued.
        queue.push_front(task);
    }
    let initial_tasks: Vec<DownloadTask> = queue.iter().cloned().collect();
    reporter.set_total(known_total_bytes(&initial_tasks));
    reporter.set_stage(LaunchStage::Downloading, true);
    reporter.emit(true);

    let mut loaded_index: Option<AssetIndex> = None;
    while let Some(task) = queue.pop_front() {
        check_cancelled(|| cancel.load(Ordering::SeqCst))?;
        let is_index = index_path.as_deref() == Some(task.path.as_str());
        download_task(
            &client,
            &paths,
            &task,
            cancel,
            request.verify_every_launch,
            reporter,
        )?;
        if is_index {
            let target = safe_join(paths.root(), &task.path)?;
            let index = read_asset_index_file(&target)?;
            let objects = asset_object_tasks(&index, &request.endpoints.resources_base_url);
            let bytes = known_total_bytes(&objects);
            reporter.add_total(bytes);
            reporter.log(
                LogLevel::Info,
                format!(
                    "[Assets] Queued {} asset objects ({})",
                    objects.len(),
                    format_bytes(bytes)
                ),
            );
            queue.extend(objects);
            loaded_index = Some(index);
        }
    }
    let _ = loaded_index;

    // --- Java runtime ---
    let java = resolve_java_runtime(
        &client,
        &paths,
        request,
        resolved.java_major,
        resolved.java_component.as_deref(),
        cancel,
        reporter,
    )?;
    ensure_java_executable(&java)?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    // --- Natives extraction ---
    let archives = native_archives(&resolved, paths.root())?;
    let natives_dir = paths.natives_dir(&request.instance.id)?;
    extract_natives(&paths, &archives, &natives_dir, cancel, reporter)?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    // --- Auth ---
    let auth = resolve_auth(
        &client,
        &request.auth,
        &request.microsoft,
        cancel,
        reporter,
    )?;
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;

    // --- Command line ---
    let game_dir = paths.game_dir(&request.instance.id)?;
    fs::create_dir_all(&game_dir)?;
    let launch_paths = LaunchPaths::new(java.clone(), paths.root(), game_dir.clone())
        .with_natives_dir(natives_dir);
    let mut options = LaunchOptions::new(request.instance.version.clone(), launch_paths)
        .with_auth(auth)
        .with_platform(platform)
        .with_ram_mb(request.ram_mb);
    if let Some((width, height)) = request.resolution {
        options = options.with_resolution(width, height);
    }
    options.extra_jvm_args = request.jvm_args.clone();
    options.extra_game_args = request.extra_game_args.clone();
    let command = less_minecraft::build_launch_command(&resolved, &options)?;

    // --- Spawn JVM ---
    reporter.set_phase(LaunchPhase::StartingJvm);
    reporter.set_stage(LaunchStage::Starting, true);
    reporter.log(
        LogLevel::Info,
        format!(
            "[JVM] Starting Java {} for {} with -Xmx{}M...",
            resolved.java_major,
            request.instance.name,
            request.ram_mb
        ),
    );
    check_cancelled(|| cancel.load(Ordering::SeqCst))?;
    let running = spawn_game(
        &command,
        &game_dir,
        child_slot.clone(),
        tx.clone(),
        reporter.game_log(),
    )?;
    if cancel.load(Ordering::SeqCst) {
        // Cancellation raced with spawn: kill/reap quietly without reporting Running.
        let _ = running.wait(cancel.clone());
        return Ok(());
    }

    reporter.set_phase(LaunchPhase::Running);
    reporter.started(format!(
        "[Client] Minecraft {} ({}) launched successfully!",
        request.instance.version, request.instance.loader
    ));
    reporter.set_stage(LaunchStage::Running, true);

    match running.wait(cancel.clone())? {
        Some(exit) => {
            let level = if exit.success {
                LogLevel::Info
            } else {
                LogLevel::Warn
            };
            reporter.finished(
                LaunchPhase::Idle,
                level,
                format!("[Process] Minecraft {}.", exit.describe()),
            );
        }
        None => {
            // Cancelled: stop() already reported Idle to the UI.
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use less_core::seed_instances;

    #[test]
    fn legacy_simulation_still_progresses_through_four_steps() {
        let inst = seed_instances().remove(0);
        let mut session = LaunchSession::new();
        let first = session.begin(10.0, &inst).expect("first step fires immediately");
        assert_eq!(first.phase, LaunchPhase::Preparing);
        assert_eq!(session.progress(), 25);
        assert!(session.poll(10.5).is_empty());
        let updates = session.poll(10.9);
        assert_eq!(updates.len(), 1);
        assert_eq!(updates[0].phase, LaunchPhase::Resources);
        let updates = session.poll(12.8);
        assert_eq!(updates.len(), 2);
        assert_eq!(updates[1].phase, LaunchPhase::Running);
        assert_eq!(session.progress(), 100);
    }

    #[test]
    fn stop_returns_to_idle_immediately() {
        let inst = seed_instances().remove(0);
        let mut session = LaunchSession::new();
        session.begin(0.0, &inst);
        assert!(session.stop().is_some());
        assert_eq!(session.phase(), LaunchPhase::Idle);
        assert!(session.stop().is_none());
    }

    #[test]
    fn real_begin_returns_immediately_and_poll_is_non_blocking() {
        let root = std::env::temp_dir().join(format!(
            "less-launch-session-nonblocking-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mut inst = seed_instances().remove(0);
        inst.version = "1.21.4".into();
        // Unroutable local port: the worker would block on network if the UI thread did I/O.
        let mut endpoints = crate::LaunchEndpoints::default();
        endpoints.manifest_url = "http://127.0.0.1:9/never".into();
        let request = LaunchRequest::new(inst, crate::LaunchAuth::offline("Steve", "uuid"))
            .with_data_root(&root)
            .with_endpoints(endpoints);
        let mut session = LaunchSession::new();
        let started = std::time::Instant::now();
        let update = session.begin_request(0.0, request).unwrap();
        assert_eq!(update.phase, LaunchPhase::Preparing);
        assert!(
            started.elapsed() < std::time::Duration::from_millis(150),
            "begin_request blocked the caller"
        );
        let started = std::time::Instant::now();
        let _ = session.poll(0.0);
        assert!(
            started.elapsed() < std::time::Duration::from_millis(100),
            "poll blocked the caller"
        );
        assert!(session.stop().is_some());
        assert_eq!(session.phase(), LaunchPhase::Idle);
        let _ = fs::remove_dir_all(&root);

    }
}
