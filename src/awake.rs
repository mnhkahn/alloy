//! Opt-in task monitoring runs independently of rendering, focus and lock state.
mod codex;
mod command;
mod herdr;
mod native;
pub use native::install_integrations;
mod kimi;
mod power;
use serde::Serialize;
use std::{
    sync::{Arc, Condvar, Mutex},
    thread::{self, JoinHandle},
    time::Duration,
};

#[derive(Clone, Debug, Default, Eq, PartialEq, Serialize)]
pub struct Agent {
    pub id: String,
    pub name: String,
    pub title: String,
    pub project: String,
    pub source: String,
}

#[derive(Clone, Default, Eq, PartialEq, Serialize)]
pub struct Status {
    pub enabled: bool,
    pub active: bool,
    pub agents: Vec<Agent>,
    pub error: String,
}
#[derive(Default)]
struct State {
    status: Status,
    assertion: Option<power::Assertion>,
    generation: u64,
    version: u64,
    stop: bool,
}
#[derive(Default)]
struct Shared {
    state: Mutex<State>,
    wake: Condvar,
    status_changed: Condvar,
}
#[derive(Clone)]
pub struct AwakeWatcher {
    shared: Arc<Shared>,
}
impl AwakeWatcher {
    pub fn snapshot(&self) -> (u64, Status) {
        let state = self.shared.state.lock().unwrap();
        (state.version, state.status.clone())
    }
    /// Block until `Status` changes beyond `seen_version`, or return `None` when stopped.
    pub fn wait_change(
        &self,
        seen_version: u64,
        mut should_stop: impl FnMut() -> bool,
    ) -> Option<(u64, Status)> {
        let mut state = self.shared.state.lock().unwrap();
        loop {
            if state.stop || should_stop() {
                return None;
            }
            if state.version != seen_version {
                return Some((state.version, state.status.clone()));
            }
            let (guard, _) = self
                .shared
                .status_changed
                .wait_timeout(state, Duration::from_millis(250))
                .unwrap();
            state = guard;
        }
    }
}
pub struct Monitor {
    shared: Arc<Shared>,
    worker: Option<JoinHandle<()>>,
}
impl Monitor {
    /// UI fixtures must not inspect real sessions or acquire power assertions.
    pub fn new(live: bool) -> Self {
        let shared = Arc::new(Shared::default());
        let worker = live.then(|| {
            let shared = shared.clone();
            thread::spawn(move || monitor(shared))
        });
        Self { shared, worker }
    }
    pub fn status(&self) -> Status {
        self.shared.state.lock().unwrap().status.clone()
    }
    pub fn watcher(&self) -> AwakeWatcher {
        AwakeWatcher {
            shared: self.shared.clone(),
        }
    }
    pub fn set_enabled(&self, enabled: bool) -> Status {
        let mut state = self.shared.state.lock().unwrap();
        state.generation += 1;
        let changed = state.status.enabled != enabled || state.status.active;
        state.status.enabled = enabled;
        state.status.active = false;
        // Release synchronously even when a probe is in flight.
        state.assertion = None;
        if changed {
            state.version += 1;
            self.shared.status_changed.notify_all();
        }
        self.shared.wake.notify_all();
        state.status.clone()
    }
}
impl Drop for Monitor {
    fn drop(&mut self) {
        {
            let mut state = self.shared.state.lock().unwrap();
            state.stop = true;
            state.assertion = None;
            self.shared.wake.notify_all();
            self.shared.status_changed.notify_all();
        }
        if let Some(worker) = self.worker.take() {
            let _ = worker.join();
        }
    }
}
fn monitor(shared: Arc<Shared>) {
    let mut codex = codex::Codex::default();
    let mut native = native::Native::default();
    loop {
        let generation = {
            let state = shared.state.lock().unwrap();
            if state.stop {
                return;
            }
            state.generation
        };
        let (native, mut errors) = native.scan();
        let (codex, codex_errors) = codex.scan();
        let (herdr, herdr_errors) = herdr::scan();
        errors.extend(codex_errors);
        errors.extend(herdr_errors);
        let agents = merge_agents(native, codex, herdr);
        let mut state = shared.state.lock().unwrap();
        if state.stop {
            return;
        }
        if state.generation != generation {
            continue;
        }
        if !state.status.enabled || agents.is_empty() {
            state.assertion = None;
        } else if state.assertion.is_none() {
            match power::Assertion::new() {
                Ok(assertion) => state.assertion = Some(assertion),
                Err(error) => errors.push(error),
            }
        }
        let active = state.assertion.is_some();
        let error = errors.join("; ");
        if state.status.active != active
            || state.status.agents != agents
            || state.status.error != error
        {
            state.status.active = active;
            state.status.agents = agents;
            state.status.error = error;
            state.version += 1;
            shared.status_changed.notify_all();
        }
        // Use a predicate to avoid lost notifications during rapid off/on toggles.
        let _ = shared
            .wake
            .wait_timeout_while(state, Duration::from_secs(3), |state| {
                !state.stop && state.generation == generation
            })
            .unwrap();
    }
}

fn merge_agents(native: Vec<Agent>, codex: Vec<Agent>, herdr: Vec<Agent>) -> Vec<Agent> {
    let mut seen = std::collections::HashSet::new();
    let mut merged = Vec::with_capacity(native.len() + codex.len() + herdr.len());
    for agent in native.into_iter().chain(codex).chain(herdr) {
        if seen.insert(agent.id.clone()) {
            merged.push(agent);
        }
    }
    merged.sort_by(|a, b| (&a.name, &a.title, &a.id).cmp(&(&b.name, &b.title, &b.id)));
    merged
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn disabling_releases_assertion_and_invalidates_in_flight_scan() {
        let monitor = Monitor::new(false);
        assert!(!monitor.status().enabled);
        monitor.set_enabled(true);
        let generation = monitor.shared.state.lock().unwrap().generation;
        monitor
            .shared
            .state
            .lock()
            .unwrap()
            .status
            .agents
            .push(Agent {
                id: "codex:a".into(),
                ..Agent::default()
            });
        #[cfg(target_os = "macos")]
        {
            monitor.shared.state.lock().unwrap().assertion = Some(power::Assertion::new().unwrap());
        }
        monitor.set_enabled(false);
        let state = monitor.shared.state.lock().unwrap();
        assert!(!state.status.enabled);
        assert!(state.assertion.is_none());
        assert_ne!(state.generation, generation);
        assert_eq!(
            state.status.agents.len(),
            1,
            "turning prevention off must retain the live count/list"
        );
    }
    #[test]
    fn watcher_emits_only_on_status_change_and_stops() {
        let monitor = Monitor::new(false);
        let watcher = monitor.watcher();
        let (v0, s0) = watcher.snapshot();
        assert!(!s0.enabled);
        assert!(watcher.wait_change(v0, || true).is_none());
        monitor.set_enabled(true);
        let (v1, s1) = watcher.wait_change(v0, || false).unwrap();
        assert!(v1 > v0);
        assert!(s1.enabled);
        // Repeating the same state does not bump version.
        monitor.set_enabled(true);
        assert!(watcher.wait_change(v1, || true).is_none());
    }
    #[test]
    fn counts_agents_in_one_project() {
        let agents = ["a", "b"].map(|id| Agent {
            id: format!("codex:{id}"),
            name: "Codex".into(),
            title: format!("Task {id}"),
            project: "/same-project".into(),
            source: "Codex".into(),
        });
        assert_eq!(merge_agents(vec![], agents.to_vec(), vec![]).len(), 2);
    }
    #[test]
    fn merges_and_dedups_codex_and_herdr_agents() {
        let codex = vec![Agent {
            id: "codex:1".into(),
            name: "Codex".into(),
            title: "Build".into(),
            project: "/p".into(),
            source: "Codex".into(),
        }];
        let herdr = vec![
            Agent {
                id: "codex:1".into(),
                name: "codex".into(),
                title: "".into(),
                project: "/p".into(),
                source: "Herdr".into(),
            },
            Agent {
                id: "herdr:/tmp/herdr.sock:term_1".into(),
                name: "agy".into(),
                title: "".into(),
                project: "/p".into(),
                source: "Herdr".into(),
            },
        ];
        let merged = merge_agents(vec![], codex, herdr);
        assert_eq!(merged.len(), 2);
        assert_eq!(merged[0].id, "codex:1");
        assert_eq!(merged[0].source, "Codex");
        assert_eq!(merged[1].name, "agy");
    }
    #[test]
    #[ignore = "manual smoke test against running local native agent tasks"]
    fn live_probes() {
        let (native, errors) = native::Native::default().scan();
        assert!(errors.is_empty(), "{errors:?}");
        let (codex, errors) = codex::Codex::default().scan();
        assert!(errors.is_empty(), "{errors:?}");
        let (herdr, errors) = herdr::scan();
        assert!(errors.is_empty(), "{errors:?}");
        eprintln!(
            "Native: {}; Codex: {}; Herdr: {}",
            serde_json::to_string(&native).unwrap(),
            serde_json::to_string(&codex).unwrap(),
            serde_json::to_string(&herdr).unwrap()
        );
        assert!(
            !codex.is_empty() || !native.is_empty() || !herdr.is_empty(),
            "Start a local task before running this smoke test"
        );
        let monitor = Monitor::new(true);
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while monitor.status().agents.is_empty() && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        let disabled = monitor.status();
        assert!(!disabled.enabled && !disabled.active);
        assert!(
            !disabled.agents.is_empty(),
            "the count/list must work while unchecked"
        );
        monitor.set_enabled(true);
        let deadline = std::time::Instant::now() + Duration::from_secs(10);
        while !monitor.status().active && std::time::Instant::now() < deadline {
            thread::sleep(Duration::from_millis(50));
        }
        let status = monitor.status();
        assert!(status.active, "{}", status.error);
        let assertions = std::process::Command::new("pmset")
            .args(["-g", "assertions"])
            .output()
            .unwrap();
        let assertions = String::from_utf8_lossy(&assertions.stdout);
        for kind in ["PreventUserIdleSystemSleep", "PreventUserIdleDisplaySleep"] {
            assert!(
                assertions.lines().any(|line| {
                    line.contains(&format!("pid {}(", std::process::id()))
                        && line.contains("Alloy: an agent is working")
                        && line.contains(kind)
                }),
                "missing {kind}: {assertions}"
            );
        }
        monitor.set_enabled(false);
        let assertions = std::process::Command::new("pmset")
            .args(["-g", "assertions"])
            .output()
            .unwrap();
        assert!(
            !String::from_utf8_lossy(&assertions.stdout)
                .lines()
                .any(
                    |line| line.contains(&format!("pid {}(", std::process::id()))
                        && line.contains("Alloy: an agent is working")
                )
        );
    }
}
