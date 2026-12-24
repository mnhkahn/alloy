use alloy::git::{self, Repository};
use gpui_rhai::{
    AsyncCapabilityHandler, CapabilityDescriptor, CapabilityHandler, CapabilityId,
    CapabilityMethod, ScriptViewExtension, SubscriptionCapabilityHandler, SubscriptionWork,
    TaskWork, UiRuntimeState, UiValue, ValueSchema,
};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashMap},
    sync::{
        Arc, Mutex,
        atomic::{AtomicBool, Ordering},
    },
};

#[derive(Clone, Default)]
pub struct MenuActionQueue {
    inner: Arc<(
        Mutex<std::collections::VecDeque<String>>,
        std::sync::Condvar,
    )>,
}
impl MenuActionQueue {
    pub fn push(&self, action: String) {
        let (lock, cvar) = &*self.inner;
        if let Ok(mut queue) = lock.lock() {
            queue.push_back(action);
            cvar.notify_one();
        }
    }
    fn wait_pop(&self) -> String {
        let (lock, cvar) = &*self.inner;
        let mut queue = lock.lock().unwrap_or_else(|e| e.into_inner());
        loop {
            if let Some(action) = queue.pop_front() {
                return action;
            }
            queue = cvar.wait(queue).unwrap_or_else(|e| e.into_inner());
        }
    }
}

struct MenuActionHandler {
    queue: Option<MenuActionQueue>,
}
impl AsyncCapabilityHandler for MenuActionHandler {
    fn start(&mut self, method: &str, _input: UiValue) -> Result<TaskWork, String> {
        if method != "next" {
            return Err(format!("Unknown menu method: {method}"));
        }
        let queue = self.queue.clone();
        Ok(TaskWork::new(move || match queue {
            Some(queue) => Ok(UiValue::String(queue.wait_pop())),
            None => Ok(UiValue::Null),
        }))
    }
}

pub struct GitExtension {
    pub initial: String,
    pub fixture: Option<Value>,
    pub gate: Arc<Mutex<()>>,
    pub menu_actions: Option<MenuActionQueue>,
}
struct Handler {
    watcher: Arc<Mutex<Option<alloy::watch::RepositoryWatch>>>,
    initial: String,
    gate: Arc<Mutex<()>>,
    repo_gates: Arc<Mutex<HashMap<String, Arc<Mutex<()>>>>>,
    commit_cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
}

struct CommitCancelGuard {
    cancels: Arc<Mutex<HashMap<String, Arc<AtomicBool>>>>,
    root: String,
    token: Arc<AtomicBool>,
}

impl Drop for CommitCancelGuard {
    fn drop(&mut self) {
        if let Ok(mut map) = self.cancels.lock()
            && map
                .get(&self.root)
                .is_some_and(|existing| Arc::ptr_eq(existing, &self.token))
        {
            map.remove(&self.root);
        }
    }
}

fn repo_gate(
    gates: &Arc<Mutex<HashMap<String, Arc<Mutex<()>>>>>,
    root: &str,
) -> Result<Arc<Mutex<()>>, String> {
    let mut map = gates.lock().map_err(|e| e.to_string())?;
    Ok(map
        .entry(root.to_string())
        .or_insert_with(|| Arc::new(Mutex::new(())))
        .clone())
}
impl ScriptViewExtension for GitExtension {
    fn configure_runtime(&self, runtime: &mut UiRuntimeState) -> Result<(), String> {
        let audio_descriptor = CapabilityDescriptor {
            id: CapabilityId::parse("alloy.audio").map_err(|e| e.to_string())?,
            version: semver::Version::new(1, 0, 0),
            methods: ["status", "toggle", "restart", "stop", "subscribe"]
                .into_iter()
                .map(|name| {
                    (
                        name.into(),
                        CapabilityMethod {
                            input: ValueSchema::UiValue,
                            output: ValueSchema::UiValue,
                        },
                    )
                })
                .collect(),
        };
        let audio = crate::audio_player::AudioPlayer::default();
        runtime
            .capabilities
            .register(audio_descriptor.clone(), audio.clone())
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register_subscription(audio_descriptor, audio)
            .map_err(|e| e.to_string())?;
        let awake_descriptor = CapabilityDescriptor {
            id: CapabilityId::parse("alloy.awake").map_err(|e| e.to_string())?,
            version: semver::Version::new(1, 0, 0),
            methods: BTreeMap::from([
                (
                    "status".into(),
                    CapabilityMethod {
                        input: ValueSchema::Null,
                        output: ValueSchema::UiValue,
                    },
                ),
                (
                    "set_enabled".into(),
                    CapabilityMethod {
                        input: ValueSchema::UiValue,
                        output: ValueSchema::UiValue,
                    },
                ),
                (
                    "subscribe".into(),
                    CapabilityMethod {
                        input: ValueSchema::Null,
                        output: ValueSchema::UiValue,
                    },
                ),
            ]),
        };
        let awake = AwakeCapabilities::new(
            self.fixture.is_none(),
            if self.fixture.is_none() {
                Some(alloy::preferences::store_path()?)
            } else {
                None
            },
        )?;
        let awake_watcher = awake.monitor.watcher();
        runtime
            .capabilities
            .register(awake_descriptor.clone(), awake)
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register_subscription(awake_descriptor, AwakeSubscription(awake_watcher))
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register(
                CapabilityDescriptor {
                    id: CapabilityId::parse("alloy.theme").map_err(|e| e.to_string())?,
                    version: semver::Version::new(1, 0, 0),
                    methods: BTreeMap::from([
                        (
                            "catalog".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "get".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "set".into(),
                            CapabilityMethod {
                                input: ValueSchema::UiValue,
                                output: ValueSchema::UiValue,
                            },
                        ),
                    ]),
                },
                ThemeCapabilities::new(if self.fixture.is_none() {
                    Some(alloy::preferences::store_path()?)
                } else {
                    None
                })?,
            )
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register_async(
                CapabilityDescriptor {
                    id: CapabilityId::parse("alloy.menu").map_err(|e| e.to_string())?,
                    version: semver::Version::new(1, 0, 0),
                    methods: BTreeMap::from([(
                        "next".into(),
                        CapabilityMethod {
                            input: ValueSchema::Null,
                            output: ValueSchema::UiValue,
                        },
                    )]),
                },
                MenuActionHandler {
                    queue: self.menu_actions.clone(),
                },
            )
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register(
                CapabilityDescriptor {
                    id: CapabilityId::parse("alloy.update").map_err(|e| e.to_string())?,
                    version: semver::Version::new(1, 0, 0),
                    methods: BTreeMap::from([
                        (
                            "status".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "check".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "guard".into(),
                            CapabilityMethod {
                                input: ValueSchema::UiValue,
                                output: ValueSchema::UiValue,
                            },
                        ),
                    ]),
                },
                UpdateCapabilities {
                    disabled: self.fixture.is_some(),
                },
            )
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register(
                CapabilityDescriptor {
                    id: CapabilityId::parse("alloy.clipboard").map_err(|e| e.to_string())?,
                    version: semver::Version::new(1, 0, 0),
                    methods: BTreeMap::from([(
                        "write".into(),
                        CapabilityMethod {
                            input: ValueSchema::UiValue,
                            output: ValueSchema::Null,
                        },
                    )]),
                },
                ClipboardCapabilities {
                    live: self.fixture.is_none(),
                    last_written: None,
                },
            )
            .map_err(|e| e.to_string())?;
        runtime
            .assets
            .register("preview", PreviewAssets)
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register(
                CapabilityDescriptor {
                    id: CapabilityId::parse("alloy.boot").map_err(|e| e.to_string())?,
                    version: semver::Version::new(1, 0, 0),
                    methods: BTreeMap::from([
                        (
                            "version".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "file_rows".into(),
                            CapabilityMethod {
                                input: ValueSchema::UiValue,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "project_rows".into(),
                            CapabilityMethod {
                                input: ValueSchema::UiValue,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "shortcuts".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                        (
                            "state".into(),
                            CapabilityMethod {
                                input: ValueSchema::Null,
                                output: ValueSchema::UiValue,
                            },
                        ),
                    ]),
                },
                Boot(self.fixture.clone().unwrap_or(Value::Null)),
            )
            .map_err(|e| e.to_string())?;

        let git_descriptor = CapabilityDescriptor {
            id: CapabilityId::parse("alloy.git").map_err(|e| e.to_string())?,
            version: semver::Version::new(1, 0, 0),
            methods: BTreeMap::from([
                (
                    "execute".into(),
                    CapabilityMethod {
                        input: ValueSchema::UiValue,
                        output: ValueSchema::UiValue,
                    },
                ),
                (
                    "watch".into(),
                    CapabilityMethod {
                        input: ValueSchema::UiValue,
                        output: ValueSchema::UiValue,
                    },
                ),
                (
                    "project_summaries".into(),
                    CapabilityMethod {
                        input: ValueSchema::Null,
                        output: ValueSchema::UiValue,
                    },
                ),
            ]),
        };
        runtime
            .capabilities
            .register_async(
                git_descriptor.clone(),
                Handler {
                    watcher: Arc::new(Mutex::new(None)),
                    initial: self.initial.clone(),
                    gate: self.gate.clone(),
                    repo_gates: Arc::new(Mutex::new(HashMap::new())),
                    commit_cancels: Arc::new(Mutex::new(HashMap::new())),
                },
            )
            .map_err(|e| e.to_string())?;
        runtime
            .capabilities
            .register_subscription(
                git_descriptor,
                GitWatchSubscription {
                    live: self.fixture.is_none(),
                },
            )
            .map_err(|e| e.to_string())
    }
}
struct GitWatchSubscription {
    live: bool,
}
impl SubscriptionCapabilityHandler for GitWatchSubscription {
    fn subscribe(&mut self, method: &str, input: UiValue) -> Result<SubscriptionWork, String> {
        if method == "project_summaries" {
            let live = self.live;
            return Ok(SubscriptionWork::new(move |emitter| {
                if !live {
                    while emitter.close_reason().is_none() {
                        std::thread::sleep(std::time::Duration::from_millis(250));
                    }
                    return;
                }
                let mut last: Option<Value> = None;
                let interval = std::time::Duration::from_secs(60);
                while emitter.close_reason().is_none() {
                    let deadline = std::time::Instant::now() + interval;
                    while std::time::Instant::now() < deadline {
                        if emitter.close_reason().is_some() {
                            return;
                        }
                        std::thread::sleep(std::time::Duration::from_millis(250));
                    }
                    if let Ok(path) = alloy::projects::store_path()
                        && let Ok(projects) = alloy::projects::Projects::read(&path)
                    {
                        let current = json!({"projects": projects.overview()});
                        if last.as_ref() != Some(&current) {
                            last = Some(current.clone());
                            if emitter.emit_blocking(to_ui(current)).is_err() {
                                break;
                            }
                        }
                    }
                }
            }));
        }
        if method != "watch" {
            return Err("Unknown git subscription method".into());
        }
        let data = from_ui(input);
        let root = string(&data, "root").to_owned();
        let live = self.live;
        Ok(SubscriptionWork::new(move |emitter| {
            if !live || root.is_empty() {
                while emitter.close_reason().is_none() {
                    std::thread::sleep(std::time::Duration::from_millis(250));
                }
                return;
            }
            let watch = match Repository::open(&root)
                .and_then(|repo| alloy::watch::RepositoryWatch::new(&repo))
            {
                Ok(watch) => watch,
                Err(error) => {
                    let _ = emitter.emit_blocking(to_ui(json!({
                        "watch_root": root,
                        "error": error
                    })));
                    return;
                }
            };
            let mut seen = 1u64;
            while emitter.close_reason().is_none() {
                match watch.wait_revision(seen, || emitter.close_reason().is_some()) {
                    Ok(Some(revision)) => {
                        seen = revision;
                        if emitter
                            .emit_blocking(to_ui(json!({
                                "watch_root": root,
                                "revision": revision
                            })))
                            .is_err()
                        {
                            break;
                        }
                    }
                    Ok(None) => break,
                    Err(error) => {
                        let _ = emitter.emit_blocking(to_ui(json!({
                            "watch_root": root,
                            "error": error
                        })));
                        break;
                    }
                }
            }
        }))
    }
}
impl AsyncCapabilityHandler for Handler {
    fn start(&mut self, _: &str, input: UiValue) -> Result<TaskWork, String> {
        let data = from_ui(input);
        let op_name = string(&data, "op");
        if op_name == "cancel_commit" {
            let root = string(&data, "root").to_string();
            let found = if let Ok(map) = self.commit_cancels.lock() {
                if let Some(cancel_flag) = map.get(&root) {
                    cancel_flag.store(true, Ordering::SeqCst);
                    true
                } else {
                    false
                }
            } else {
                false
            };
            return Ok(TaskWork::new(move || {
                Ok(to_ui(json!({"ok": true, "cancelled": found})))
            }));
        }
        let cancel_guard = if op_name == "ai_commit" {
            let root = string(&data, "root").to_string();
            let token = Arc::new(AtomicBool::new(false));
            if let Ok(mut map) = self.commit_cancels.lock() {
                map.insert(root.clone(), token.clone());
            }
            Some(CommitCancelGuard {
                cancels: self.commit_cancels.clone(),
                root,
                token,
            })
        } else {
            None
        };
        let watcher = self.watcher.clone();
        let initial = self.initial.clone();
        let gate = self.gate.clone();
        let repo_gates = self.repo_gates.clone();
        Ok(TaskWork::new(move || {
            let _cancel_guard = cancel_guard;
            let cancel = _cancel_guard.as_ref().map(|g| g.token.as_ref());
            let op = string(&data, "op");
            // File browsing must remain responsive while ACP/commit holds the mutation gate.
            if op == "select" {
                return Ok(to_ui(execute(&data, &initial, &gate).unwrap_or_else(|error| {
                    json!({"ok":false,"message":error,"snapshot":null,"document":null,"selection_id":data["selection_id"]})
                })));
            }
            // Read-only summaries and read-only open (for a repo currently committing in background)
            // must not queue behind ACP or network operations.
            if matches!(
                op,
                "projects"
                    | "project_summaries"
                    | "open_file"
                    | "open_folder"
                    | "tree"
                    | "tree_preview"
            ) || (op == "open" && flag(&data, "skip_stage"))
            {
                return execute(&data, &initial, &gate).map(to_ui);
            }
            let per_repo = repo_gate(&repo_gates, string(&data, "root"))?;
            let _guard = per_repo.lock().map_err(|e| e.to_string())?;
            if op == "watch_refresh" {
                let mut refresh = data.clone();
                refresh["op"] = json!("refresh");
                let update = execute(&refresh, &initial, &gate)?;
                return Ok(to_ui(json!({
                    "watch_root": data["root"],
                    "watch_epoch": data["epoch"],
                    "revision": data["revision"],
                    "update": update
                })));
            }
            if op == "watch" {
                let mut current = watcher.lock().map_err(|e| e.to_string())?;
                let root = std::path::Path::new(string(&data, "root"));
                if current.as_ref().is_none_or(|w| w.root != root) {
                    *current = None;
                    *current = Some(alloy::watch::RepositoryWatch::new(&Repository::open(
                        string(&data, "root"),
                    )?)?);
                }
                let revision = current
                    .as_ref()
                    .unwrap()
                    .revision(data["seen"].as_u64().unwrap_or(0))?;
                let mut output = json!({"watch_root":data["root"],"watch_epoch":data["epoch"],"revision":revision,"update":null});
                if revision.is_some() {
                    let mut refresh = data.clone();
                    refresh["op"] = json!("refresh");
                    output["update"] = execute(&refresh, &initial, &gate)?;
                }
                return Ok(to_ui(output));
            }
            let output = match execute_with_cancel(&data, &initial, &gate, cancel) {
                Ok(value) => value,
                Err(error) => {
                    let repo = Repository::open(string(&data, "root")).ok();
                    let snapshot = repo.as_ref().and_then(|r| r.snapshot().ok());
                    let document = repo.as_ref().zip(snapshot.as_ref()).and_then(|(r, s)| {
                        s.files
                            .iter()
                            .find(|f| f.conflict)
                            .or_else(|| s.files.iter().find(|f| f.path == string(&data, "path")))
                            .or_else(|| s.files.first())
                            .and_then(|f| r.comparison_for_entry(f, false, true).ok())
                    });
                    let merge_message = repo
                        .as_ref()
                        .zip(snapshot.as_ref())
                        .filter(|(_, s)| s.merging)
                        .and_then(|(r, _)| r.merge_message().ok());
                    json!({ "ok": false, "message": error, "snapshot": snapshot, "document": document, "merge_message": merge_message })
                }
            };
            Ok(to_ui(output))
        }))
    }
}
fn string<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
}
fn flag(v: &Value, key: &str) -> bool {
    v[key].as_bool().unwrap_or(false)
}
fn model_settings(data: &Value, path: &std::path::Path) -> Result<Value, String> {
    let mut settings = alloy::projects::Projects::read(path)?;
    let name = string(data, "name");
    match string(data, "op") {
        "register_model" => {
            let model =
                serde_json::from_value(data["model"].clone()).map_err(|_| "模型配置格式无效。")?;
            settings.register_model(model)?;
        }
        "select_model" => {
            if !settings.direct_models.iter().any(|m| m.name == name) {
                return Err("模型已不存在，请刷新后重试。".into());
            }
            settings.selected_model = name.into();
        }
        "remove_model" => {
            settings.direct_models.retain(|m| m.name != name);
            if settings.selected_model == name {
                settings.selected_model = settings
                    .direct_models
                    .first()
                    .map(|m| m.name.clone())
                    .unwrap_or_default();
            }
        }
        _ => return Err("Unknown model settings operation".into()),
    }
    settings.save(path)?;
    Ok(settings.ai_settings())
}

fn save_pre_commit_settings(data: &Value, path: &std::path::Path) -> Result<Value, String> {
    let mut settings = alloy::projects::Projects::read(path)?;
    if let Some(enabled) = data["enabled"].as_bool() {
        settings.pre_commit.enabled = enabled;
    }
    if let Some(rust) = data["rust"].as_bool() {
        settings.pre_commit.rust = rust;
    }
    if let Some(go) = data["go"].as_bool() {
        settings.pre_commit.go = go;
    }
    if let Some(js) = data["js"].as_bool() {
        settings.pre_commit.js = js;
    }
    let repo_root = string(data, "repo_root").trim();
    if !repo_root.is_empty() && data.get("repo_command").is_some() {
        settings
            .pre_commit
            .set_repo_command(repo_root, string(data, "repo_command"));
    }
    settings.save(path)?;
    Ok(settings.ai_settings())
}

fn load_pre_commit_settings() -> alloy::pre_commit::PreCommitSettings {
    alloy::projects::store_path()
        .and_then(|path| alloy::projects::Projects::read(&path))
        .map(|projects| projects.pre_commit)
        .unwrap_or_default()
}

fn execute(data: &Value, initial: &str, settings_gate: &Arc<Mutex<()>>) -> Result<Value, String> {
    execute_with_cancel(data, initial, settings_gate, None)
}

fn execute_with_cancel(
    data: &Value,
    initial: &str,
    settings_gate: &Arc<Mutex<()>>,
    cancel: Option<&AtomicBool>,
) -> Result<Value, String> {
    let op = string(data, "op");
    let path = string(data, "path");
    if op == "projects" || op == "project_summaries" {
        let projects = alloy::projects::Projects::read(&alloy::projects::store_path()?)?;
        if op == "project_summaries" {
            return Ok(json!({"projects":projects.overview()}));
        }
        let mut result = projects.ai_settings();
        result["projects"] = json!(projects.overview());
        return Ok(result);
    }
    if matches!(op, "register_model" | "select_model" | "remove_model") {
        return model_settings(data, &alloy::projects::store_path()?);
    }
    if op == "save_pre_commit_settings" {
        return save_pre_commit_settings(data, &alloy::projects::store_path()?);
    }
    if op == "save_acp_settings" {
        let agents: Vec<alloy::projects::AcpAgent> =
            serde_json::from_value(data["acp_agents"].clone()).map_err(|e| e.to_string())?;
        let selected = string(data, "selected_acp").trim();
        let mut agents = agents;
        if agents.is_empty() {
            return Err("Configure at least one ACP agent.".into());
        }
        for agent in &mut agents {
            agent.name = agent.name.trim().to_owned();
            agent.path = agent.path.trim().to_owned();
            agent.command = agent.command.trim().to_owned();
        }
        for (index, agent) in agents.iter().enumerate() {
            if agent.name.is_empty() {
                return Err("ACP agent names cannot be empty.".into());
            }
            if agents[..index].iter().any(|other| other.name == agent.name) {
                return Err(format!("ACP agent name '{}' is already used.", agent.name));
            }
            alloy::acp::command_args(agent).map_err(|error| format!("{}: {error}", agent.name))?;
        }
        let selected_agent = agents
            .iter()
            .find(|agent| agent.name == selected)
            .ok_or("Select a configured ACP agent.")?;
        let args = alloy::acp::command_args(selected_agent)?;
        alloy::acp::resolve_executable(&args[0])
            .map_err(|error| format!("{}: {error}", selected_agent.name))?;
        let selected_name = selected_agent.name.clone();
        let selected_path = selected_agent.path.clone();
        let settings_path = alloy::projects::store_path()?;
        let mut settings = alloy::projects::Projects::read(&settings_path)?;
        settings.acp_agents = agents;
        settings.selected_acp = selected_name;
        if data["activate_acp"] != json!(false) {
            settings.selected_model.clear();
        }
        if !selected_path.is_empty() {
            settings.xiaoli_path = selected_path;
        }
        settings.save(&settings_path)?;
        return Ok(settings.ai_settings());
    }
    let remembered = if op == "bootstrap" && initial.is_empty() {
        alloy::projects::Projects::read(&alloy::projects::store_path()?)?
            .roots
            .first()
            .cloned()
            .unwrap_or_default()
    } else {
        initial.to_owned()
    };
    let initial = remembered.as_str();
    if op == "bootstrap" && initial.is_empty() {
        return Ok(
            json!({"ok":true,"message":"Open a local repository or clone one to begin.","snapshot":null,"document":null}),
        );
    }
    if op == "hunk" || op == "choose" {
        let draft = if op == "hunk" {
            git::restore_hunk(
                string(data, "left"),
                string(data, "content"),
                data["number"].as_u64().unwrap_or(0) as usize,
            )?
        } else {
            git::choose_conflict(
                string(data, "content"),
                data["number"].as_u64().unwrap_or(0) as usize,
                string(data, "choice"),
            )?
        };
        return Ok(
            json!({"ok":true,"message":"Draft updated. Review and save when ready.","draft":draft,"snapshot":null,"document":null}),
        );
    }
    let repo = match op {
        "bootstrap" => Repository::open(initial)?,
        "open" => Repository::open(string(data, "root"))?,
        "clone" => git::clone_repository(string(data, "url"), string(data, "root"))?,
        "browse" => {
            let out = std::process::Command::new("osascript")
                .args([
                    "-e",
                    "POSIX path of (choose folder with prompt \"Open a Git repository in Alloy\")",
                ])
                .output()
                .map_err(|e| e.to_string())?;
            if !out.status.success() {
                return Ok(json!({
                    "ok": true,
                    "cancelled": true,
                    "message": "已取消选择文件夹",
                    "snapshot": null,
                    "document": null
                }));
            }
            Repository::open(String::from_utf8_lossy(&out.stdout).trim())?
        }
        _ => Repository::open(string(data, "root"))?,
    };
    if op == "tree" {
        return Ok(json!({"entries":repo.directory_entries(path)?}));
    }
    if op == "tree_preview" {
        return Ok(json!({"document":repo.working_file_preview(path)?}));
    }
    if matches!(op, "open_file" | "open_folder") {
        let target = repo.external_open_path(path, op == "open_folder")?;
        let output = std::process::Command::new("/usr/bin/open")
            .arg(&target)
            .output()
            .map_err(|e| format!("Cannot open {}: {e}", target.display()))?;
        if !output.status.success() {
            return Err(format!(
                "Cannot open {}: {}",
                target.display(),
                String::from_utf8_lossy(&output.stderr).trim()
            ));
        }
        return Ok(json!({"ok":true,"message":format!("Opened {}", target.display())}));
    }
    if matches!(op, "history" | "history_commit" | "history_diff") {
        let mut result = json!({"ok":true,"history_op":op,"history_root":repo.root.to_string_lossy(),"history_id":data["commit_id"],"history_skip":data["skip"]});
        match op {
            "history" => {
                result["history"] = serde_json::to_value(alloy::history::list(
                    &repo,
                    data["skip"].as_u64().unwrap_or(0) as usize,
                )?)
                .map_err(|e| e.to_string())?
            }
            "history_commit" => {
                result["details"] =
                    serde_json::to_value(alloy::history::details(&repo, string(data, "commit_id"))?)
                        .map_err(|e| e.to_string())?
            }
            _ => {
                result["document"] = serde_json::to_value(alloy::history::diff(
                    &repo,
                    string(data, "commit_id"),
                    path,
                )?)
                .map_err(|e| e.to_string())?
            }
        }
        return Ok(result);
    }
    if op == "select" {
        let document =
            repo.selected_comparison(path, string(data, "old_path"), flag(data, "staged"), true)?;
        return Ok(
            json!({"ok":true,"message":path,"snapshot":null,"document":document,"selection_id":data["selection_id"]}),
        );
    }
    let mut message = "Repository refreshed".to_string();
    let mut commit_message = None;
    let mut committed = false;
    let mut cancelled = false;
    let mut tag_retry = None;
    let mut operation_ok = true;
    match op {
        "bootstrap" | "clone" | "browse" => repo.stage_committed_changes()?,
        "open" => {
            if !flag(data, "skip_stage") {
                repo.stage_committed_changes()?;
            }
        }
        "refresh" => {
            if flag(data, "default_selection") {
                repo.stage_committed_changes()?;
            }
        }
        "add_to_gitignore" => {
            repo.add_to_gitignore(path)?;
            message = "Added to .gitignore; files already tracked by Git remain tracked".into();
        }
        "delete_file" => {
            repo.delete_file(path)?;
            message = "File deleted from working tree".into();
        }
        "rollback" => {
            repo.rollback(Some(path))?;
            message = "File rolled back to HEAD".into();
        }
        "rollback_all" => {
            repo.rollback(None)?;
            message = "Committed files rolled back; new files preserved".into();
        }
        "format_files" => {
            let before = repo.snapshot()?;
            if before.merging || before.files.iter().any(|f| f.conflict) {
                return Err("Finish the merge before formatting files.".into());
            }
            let mut paths = Vec::new();
            let mut fully_staged = Vec::new();
            for file in &before.files {
                if file.work == "D" || (file.index == "D" && file.work == " ") {
                    continue;
                }
                paths.push(file.path.clone());
                if file.index != " " && file.index != "?" && !file.conflict && file.work == " " {
                    fully_staged.push(file.path.clone());
                }
            }
            let report = alloy::format::format_paths(&repo.root, &paths)?;
            if report.formatted_files > 0 && !fully_staged.is_empty() {
                repo.stage_paths(&fully_staged, true)?;
            }
            message = report.summary();
        }
        "save" => {
            repo.save(
                path,
                string(data, "expected"),
                flag(data, "exists"),
                string(data, "content"),
            )?;
            message = "Saved to working tree".into();
        }
        "stage_paths" => {
            let paths: Vec<String> =
                serde_json::from_value(data["paths"].clone()).map_err(|e| e.to_string())?;
            repo.stage_paths(&paths, flag(data, "checked"))?;
            message = if flag(data, "checked") {
                "Selected files staged"
            } else {
                "Selected files unstaged"
            }
            .into();
        }
        "stage_hunks" => {
            let selection =
                serde_json::from_value(data["selection"].clone()).map_err(|e| e.to_string())?;
            repo.stage_hunks(path, &selection, string(data, "expected_index"))?;
            message = "Staged blocks updated".into();
        }
        "stage" => {
            repo.stage(path)?;
            message = "File staged".into();
        }
        "unstage" => {
            repo.unstage(path)?;
            message = "File unstaged".into();
        }
        "abort_merge" => {
            repo.abort_merge()?;
            message = "Merge aborted".into();
        }
        "resolve" => {
            repo.resolve(
                path,
                string(data, "expected"),
                flag(data, "exists"),
                string(data, "content"),
            )?;
            message = "Resolution saved and staged".into();
        }
        "delete" => {
            repo.resolve_delete(path, string(data, "expected"), flag(data, "exists"))?;
            message = "Deletion staged as conflict resolution".into();
        }
        "commit_selected" => {
            let paths: Vec<String> =
                serde_json::from_value(data["paths"].clone()).map_err(|e| e.to_string())?;
            let partial = if data["partial"].is_object() {
                serde_json::from_value(data["partial"].clone()).map_err(|e| e.to_string())?
            } else {
                BTreeMap::new()
            };
            let mut check_paths = paths.clone();
            check_paths.extend(partial.keys().cloned());
            alloy::pre_commit::run_for_paths(
                &repo.root,
                &check_paths,
                &load_pre_commit_settings(),
            )?;
            repo.commit_parts(string(data, "message"), &paths, &partial)?;
            committed = true;
            message = "Committed staged changes.".into();
        }
        "commit" => {
            alloy::pre_commit::run_for_repo(&repo, &load_pre_commit_settings())?;
            repo.commit(string(data, "message"))?;
            committed = true;
            message = "Committed staged changes.".into();
        }
        "ai_commit" => {
            let is_cancelled = || cancel.is_some_and(|c| c.load(Ordering::SeqCst));
            let after_commit = alloy::commit::AfterCommit::parse(string(data, "after_commit"))?;
            let confirmed_tree = string(data, "confirmed_tree");
            if is_cancelled() {
                cancelled = true;
                message = alloy::pre_commit::CANCELLED_MESSAGE.into();
            } else {
                if let Some((files, tree)) = alloy::cmsg::sensitive_review(&repo)? {
                    if confirmed_tree != tree {
                        return Ok(
                            json!({"ok":false,"message":"AI commit blocked: sensitive filenames require your confirmation.","snapshot":repo.snapshot()?,"document":null,
                            "sensitive_review":{"files":files,"tree":tree,"root":repo.root.to_string_lossy(),"after_commit":string(data,"after_commit"),"push_tag":flag(data,"push_tag")}}),
                        );
                    }
                }
                let pre_commit_res = match cancel {
                    Some(cancel_flag) => alloy::pre_commit::run_for_repo_cancellable(
                        &repo,
                        &load_pre_commit_settings(),
                        cancel_flag,
                    ),
                    None => alloy::pre_commit::run_for_repo(&repo, &load_pre_commit_settings()),
                };
                if let Err(error) = pre_commit_res {
                    if error == alloy::pre_commit::CANCELLED_MESSAGE || is_cancelled() {
                        cancelled = true;
                        message = alloy::pre_commit::CANCELLED_MESSAGE.into();
                    } else {
                        return Err(error);
                    }
                }
            }
            if !cancelled {
                let confirmed_opt = if confirmed_tree.is_empty() {
                    None
                } else {
                    Some(confirmed_tree)
                };
                let generated_res = match cancel {
                    Some(cancel_flag) => alloy::cmsg::generate_and_commit_cancellable(
                        &repo,
                        confirmed_opt,
                        cancel_flag,
                    ),
                    None => alloy::cmsg::generate_and_commit_confirmed(&repo, confirmed_opt),
                };
                match generated_res {
                    Err(error)
                        if error == alloy::pre_commit::CANCELLED_MESSAGE || is_cancelled() =>
                    {
                        cancelled = true;
                        message = alloy::pre_commit::CANCELLED_MESSAGE.into();
                    }
                    Err(error) => return Err(error),
                    Ok(generated) => {
                        commit_message = Some(generated.message);
                        match generated.commit_result {
                            Ok(_) => {
                                committed = true;
                                let push_tag = flag(data, "push_tag");
                                let follow_up = repo
                                    .head_sha()
                                    .map_err(alloy::tag::TagError::Plain)
                                    .and_then(|head| match cancel {
                                        Some(cancel_flag) => alloy::commit::finish_cancellable(
                                            &repo,
                                            after_commit,
                                            &head,
                                            push_tag,
                                            cancel_flag,
                                        ),
                                        None => alloy::commit::finish(
                                            &repo,
                                            after_commit,
                                            &head,
                                            push_tag,
                                        )
                                        .map(alloy::commit::FinishOutcome::Completed),
                                    });
                                match follow_up {
                                    Ok(alloy::commit::FinishOutcome::Completed(done)) => {
                                        message = done
                                    }
                                    Ok(alloy::commit::FinishOutcome::Cancelled(done)) => {
                                        cancelled = true;
                                        message = done;
                                    }
                                    Err(alloy::tag::TagError::Plain(error)) => {
                                        operation_ok = false;
                                        message = error;
                                    }
                                    Err(alloy::tag::TagError::PushFailed {
                                        message: error,
                                        version,
                                        commit,
                                        remote,
                                        push_url,
                                    }) => {
                                        operation_ok = false;
                                        message = error;
                                        tag_retry = Some(
                                            json!({"version":version,"commit":commit,"remote":remote,"push_url":push_url}),
                                        );
                                    }
                                }
                            }
                            Err(error) => {
                                operation_ok = false;
                                message = error;
                            }
                        }
                    }
                }
            }
        }
        "tag_prepare" => {
            let preview = alloy::tag::prepare(&repo)?;
            return Ok(
                json!({"ok":true,"message":format!("Tag base {}; pick patch/minor/major", preview.base),"tag_preview":preview,"snapshot":null,"document":null}),
            );
        }
        "tag_create" | "tag_push" => {
            let outcome = if op == "tag_create" {
                alloy::tag::create(
                    &repo,
                    string(data, "version"),
                    string(data, "head"),
                    flag(data, "push"),
                    string(data, "remote"),
                    string(data, "push_url"),
                )
            } else {
                alloy::tag::retry_push(
                    &repo,
                    string(data, "version"),
                    string(data, "commit"),
                    string(data, "remote"),
                    string(data, "push_url"),
                )
            };
            match outcome {
                Ok(done) => message = done,
                Err(alloy::tag::TagError::Plain(error)) => return Err(error),
                Err(alloy::tag::TagError::PushFailed {
                    message: error,
                    version,
                    commit,
                    remote,
                    push_url,
                }) => {
                    return Ok(
                        json!({"ok":false,"message":error,"snapshot":repo.snapshot()?,"document":null,"tag_retry":{"version":version,"commit":commit,"remote":remote,"push_url":push_url}}),
                    );
                }
            }
        }
        "fetch" | "pull" | "push" => {
            message = repo.network(op)?;
            if message.trim().is_empty() {
                message = format!("{op} completed");
            }
        }
        _ => return Err("Unknown operation".into()),
    }
    let snapshot = repo.snapshot()?;
    let next_conflict = if matches!(op, "resolve" | "delete") {
        snapshot.files.iter().find(|f| f.conflict)
    } else {
        None
    };
    let selected = next_conflict
        .or_else(|| snapshot.files.iter().find(|f| f.path == path))
        .or_else(|| snapshot.files.iter().find(|f| f.conflict))
        .or_else(|| snapshot.files.first());
    let document = match selected {
        Some(file) => Some(repo.comparison_for_entry(file, flag(data, "staged"), true)?),
        None => None,
    };
    let committed_paths = repo.committed_paths()?;
    let mut result = json!({"committed_paths":committed_paths,"ok":operation_ok,"message":message,"snapshot":snapshot,"document":document,"overview":alloy::projects::Overview::from_snapshot(&snapshot)});
    if snapshot.merging {
        result["merge_message"] = json!(repo.merge_message().unwrap_or_default());
    }
    if matches!(op, "commit" | "commit_parts" | "ai_commit") {
        result["committed"] = json!(committed);
    }
    if op == "ai_commit" {
        result["commit_message"] = json!(commit_message);
        if cancelled {
            result["cancelled"] = json!(true);
        }
        if let Some(retry) = tag_retry {
            result["tag_retry"] = retry;
        }
    }
    if matches!(op, "tag_create" | "tag_push") {
        result["tagged"] = json!(true);
    }
    if matches!(op, "bootstrap" | "open" | "browse" | "clone") {
        let saved = (|| -> Result<(), String> {
            let _lock = settings_gate.lock().map_err(|e| e.to_string())?;
            let path = alloy::projects::store_path()?;
            let mut projects = alloy::projects::Projects::read(&path)?;
            projects.remember(&snapshot.root);
            projects.save(&path)
        })();
        if let Err(error) = saved {
            result["message"] = json!(format!(
                "Opened repository; could not save project history: {error}"
            ));
        }
    }
    Ok(result)
}
pub(crate) fn to_ui(value: Value) -> UiValue {
    match value {
        Value::Null => UiValue::Null,
        Value::Bool(v) => UiValue::Bool(v),
        Value::Number(v) => match v.as_i64() {
            Some(n) => UiValue::Integer(n),
            None => UiValue::Float(v.as_f64().unwrap_or(0.0)),
        },
        Value::String(v) => UiValue::String(v),
        Value::Array(v) => UiValue::Array(v.into_iter().map(to_ui).collect()),
        Value::Object(v) => UiValue::Map(v.into_iter().map(|(k, v)| (k, to_ui(v))).collect()),
    }
}
fn from_ui(value: UiValue) -> Value {
    match value {
        UiValue::Null => Value::Null,
        UiValue::Bool(v) => json!(v),
        UiValue::Integer(v) => json!(v),
        UiValue::Float(v) => json!(v),
        UiValue::String(v) => json!(v),
        UiValue::Array(v) => Value::Array(v.into_iter().map(from_ui).collect()),
        UiValue::Map(v) => Value::Object(v.into_iter().map(|(k, v)| (k, from_ui(v))).collect()),
        _ => Value::Null,
    }
}

struct Boot(Value);
struct ThemeCapabilities {
    current: String,
    preferences_path: Option<std::path::PathBuf>,
}
impl ThemeCapabilities {
    fn new(preferences_path: Option<std::path::PathBuf>) -> Result<Self, String> {
        let saved = match &preferences_path {
            Some(path) => alloy::preferences::Preferences::read(path)?.theme,
            None => String::new(),
        };
        Ok(Self {
            current: alloy::themes::normalize_id(&saved).into(),
            preferences_path,
        })
    }
}
impl CapabilityHandler for ThemeCapabilities {
    fn call(&mut self, method: &str, input: UiValue) -> Result<UiValue, String> {
        match method {
            "catalog" => Ok(to_ui(alloy::themes::catalog())),
            "get" => Ok(UiValue::String(self.current.clone())),
            "set" => match input {
                UiValue::String(id) => {
                    if !alloy::themes::is_valid_id(&id) {
                        return Err(format!("Unknown theme: {id}"));
                    }
                    if let Some(path) = &self.preferences_path {
                        let mut preferences = alloy::preferences::Preferences::read(path)?;
                        preferences.theme = id.clone();
                        preferences
                            .save(path)
                            .map_err(|e| format!("无法保存主题设置：{e}"))?;
                    }
                    self.current = id.clone();
                    Ok(UiValue::String(id))
                }
                _ => Err("Expected theme id string".into()),
            },
            _ => Err("Unknown theme method".into()),
        }
    }
}
struct AwakeSubscription(alloy::awake::AwakeWatcher);
impl SubscriptionCapabilityHandler for AwakeSubscription {
    fn subscribe(&mut self, method: &str, _input: UiValue) -> Result<SubscriptionWork, String> {
        if method != "subscribe" {
            return Err("Unknown keep-awake subscription method".into());
        }
        let watcher = self.0.clone();
        Ok(SubscriptionWork::new(move |emitter| {
            let (mut version, initial) = watcher.snapshot();
            if let Ok(value) = serde_json::to_value(initial)
                && emitter.emit_blocking(to_ui(value)).is_err()
            {
                return;
            }
            while let Some((next_version, status)) =
                watcher.wait_change(version, || emitter.close_reason().is_some())
            {
                version = next_version;
                let Ok(value) = serde_json::to_value(status) else {
                    continue;
                };
                if emitter.emit_blocking(to_ui(value)).is_err() {
                    break;
                }
            }
        }))
    }
}
struct AwakeCapabilities {
    monitor: alloy::awake::Monitor,
    preferences_path: Option<std::path::PathBuf>,
}
impl AwakeCapabilities {
    fn new(live: bool, preferences_path: Option<std::path::PathBuf>) -> Result<Self, String> {
        let enabled = match &preferences_path {
            Some(path) => alloy::preferences::Preferences::read(path)?.keep_awake,
            None => false,
        };
        let monitor = alloy::awake::Monitor::new(live);
        monitor.set_enabled(enabled);
        Ok(Self {
            monitor,
            preferences_path,
        })
    }
}
impl CapabilityHandler for AwakeCapabilities {
    fn call(&mut self, method: &str, input: UiValue) -> Result<UiValue, String> {
        let status = match method {
            "status" => self.monitor.status(),
            "set_enabled" => match input {
                UiValue::Bool(enabled) => {
                    if let Some(path) = &self.preferences_path {
                        let mut preferences = alloy::preferences::Preferences::read(path)?;
                        preferences.keep_awake = enabled;
                        preferences
                            .save(path)
                            .map_err(|e| format!("无法保存保持唤醒设置：{e}"))?;
                    }
                    self.monitor.set_enabled(enabled)
                }
                _ => return Err("Expected keep-awake checkbox value".into()),
            },
            _ => return Err("Unknown keep-awake method".into()),
        };
        Ok(to_ui(
            serde_json::to_value(status).map_err(|e| e.to_string())?,
        ))
    }
}

#[cfg(test)]
mod awake_preferences_tests {
    use super::*;

    #[test]
    fn restores_both_checkbox_states_across_restarts() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings/preferences.json");
        for enabled in [true, false] {
            let mut awake = AwakeCapabilities::new(false, Some(path.clone())).unwrap();
            assert_eq!(awake.monitor.status().enabled, !enabled);
            awake.call("set_enabled", UiValue::Bool(enabled)).unwrap();
            drop(awake);
            let restored = AwakeCapabilities::new(false, Some(path.clone())).unwrap();
            assert_eq!(restored.monitor.status().enabled, enabled);
            assert!(!restored.monitor.status().active);
        }
        // UI fixtures stay isolated from user preferences.
        assert!(
            !AwakeCapabilities::new(false, None)
                .unwrap()
                .monitor
                .status()
                .enabled
        );
    }

    #[test]
    fn failed_save_does_not_change_checkbox_state() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings/preferences.json");
        let mut awake = AwakeCapabilities::new(false, Some(path.clone())).unwrap();
        std::fs::write(path.parent().unwrap(), "blocks directory creation").unwrap();
        assert!(awake.call("set_enabled", UiValue::Bool(true)).is_err());
        assert!(!awake.monitor.status().enabled);
    }
}
impl CapabilityHandler for Boot {
    fn call(&mut self, method: &str, input: UiValue) -> Result<UiValue, String> {
        if method == "version" {
            let version = option_env!("ALLOY_VERSION").unwrap_or(env!("CARGO_PKG_VERSION"));
            return Ok(UiValue::String(version.into()));
        }
        if method == "file_rows" {
            return Ok(to_ui(alloy::projects::file_rows(&from_ui(input))));
        }
        if method == "project_rows" {
            let UiValue::Array(mut projects) = input else {
                return Err("Expected project array".into());
            };
            for project in &mut projects {
                if let UiValue::Map(fields) = project {
                    if let Some(UiValue::String(root)) = fields.get("root") {
                        fields.insert("key".into(), UiValue::String(format!("project-{root}")));
                    }
                }
            }
            return Ok(UiValue::Array(projects));
        }
        Ok(to_ui(if method == "shortcuts" {
            crate::shortcuts::catalog()
        } else {
            self.0.clone()
        }))
    }
}

struct PreviewAssets;
impl gpui_rhai::AssetProvider for PreviewAssets {
    fn load(&self, name: &str) -> Result<gpui_rhai::AssetData, String> {
        let (mime_type, bytes) = alloy::preview::load_asset(name)?;
        Ok(gpui_rhai::AssetData { mime_type, bytes })
    }
}

#[cfg(test)]
mod merge_tests {
    use super::*;
    #[test]
    fn resolving_a_file_advances_to_the_next_conflict() {
        let dir = tempfile::tempdir().unwrap();
        let git = |args: &[&str]| alloy::git::run(dir.path(), args, None).unwrap();
        git(&["init", "-b", "main"]);
        git(&["config", "user.name", "Merge Test"]);
        git(&["config", "user.email", "merge@example.invalid"]);
        git(&["config", "commit.gpgsign", "false"]);
        git(&["config", "core.hooksPath", "/dev/null"]);
        for path in ["a.txt", "b.txt"] {
            std::fs::write(dir.path().join(path), "base\n").unwrap();
        }
        git(&["add", "."]);
        git(&["commit", "-m", "base"]);
        git(&["checkout", "-b", "incoming"]);
        for path in ["a.txt", "b.txt"] {
            std::fs::write(dir.path().join(path), "remote\n").unwrap();
        }
        git(&["commit", "-am", "incoming"]);
        git(&["checkout", "main"]);
        for path in ["a.txt", "b.txt"] {
            std::fs::write(dir.path().join(path), "local\n").unwrap();
        }
        git(&["commit", "-am", "local"]);
        assert!(alloy::git::run(dir.path(), &["merge", "incoming"], None).is_err());
        let repo = Repository::open(dir.path().to_str().unwrap()).unwrap();
        let doc = repo.document("a.txt", false).unwrap();
        let gate = Arc::new(Mutex::new(()));
        let response = execute(&json!({"op":"resolve","root":repo.root,"path":doc.path,"expected":doc.right,"exists":true,"content":doc.ours}), "", &gate).unwrap();
        assert_eq!(response["document"]["path"], "b.txt");
        assert_eq!(response["document"]["conflict"], true);
        assert_eq!(response["snapshot"]["merging"], true);
        assert!(
            response["merge_message"]
                .as_str()
                .unwrap()
                .starts_with("Merge")
        );
        assert!(repo.commit("too early").is_err());
    }
}

struct UpdateCapabilities {
    disabled: bool,
}
impl CapabilityHandler for UpdateCapabilities {
    fn call(&mut self, method: &str, input: UiValue) -> Result<UiValue, String> {
        if self.disabled {
            return Ok(to_ui(json!({"available":false,"can_check":false})));
        }
        match method {
            "status" => Ok(to_ui(
                json!({"available":crate::updater::available(),"can_check":crate::updater::can_check()}),
            )),
            "guard" => {
                crate::updater::set_blocked(flag(&from_ui(input), "blocked"));
                Ok(UiValue::Null)
            }
            "check" => {
                crate::updater::check()?;
                Ok(UiValue::Null)
            }
            _ => Err("Unknown update action".into()),
        }
    }
}

struct ClipboardCapabilities {
    live: bool,
    last_written: Option<String>,
}

fn write_system_clipboard(text: &str) -> Result<(), String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new("/usr/bin/pbcopy")
        .env("LC_CTYPE", "UTF-8")
        .stdin(Stdio::piped())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| format!("无法启动剪贴板进程：{e}"))?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin
            .write_all(text.as_bytes())
            .map_err(|e| format!("写入剪贴板失败：{e}"))?;
    }
    let output = child
        .wait_with_output()
        .map_err(|e| format!("等待剪贴板进程失败：{e}"))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).trim().to_string();
        return Err(if stderr.is_empty() {
            format!("剪贴板写入失败 (exit {})", output.status)
        } else {
            format!("剪贴板写入失败：{stderr}")
        });
    }
    Ok(())
}

impl CapabilityHandler for ClipboardCapabilities {
    fn call(&mut self, method: &str, input: UiValue) -> Result<UiValue, String> {
        if method != "write" {
            return Err("Unknown clipboard action".into());
        }
        let UiValue::String(text) = input else {
            return Err("Expected clipboard text".into());
        };
        if self.live {
            write_system_clipboard(&text)?;
        }
        self.last_written = Some(text);
        Ok(UiValue::Null)
    }
}

#[cfg(test)]
mod clipboard_tests {
    use super::*;

    #[test]
    fn non_live_clipboard_records_text_without_touching_system() {
        let mut clipboard = ClipboardCapabilities {
            live: false,
            last_written: None,
        };
        assert_eq!(
            clipboard
                .call("write", UiValue::String("提交前检查未通过\nline 2".into()))
                .unwrap(),
            UiValue::Null
        );
        assert_eq!(
            clipboard.last_written.as_deref(),
            Some("提交前检查未通过\nline 2")
        );
        assert!(clipboard.call("write", UiValue::Null).is_err());
        assert!(clipboard.call("read", UiValue::String("x".into())).is_err());
    }
}

#[cfg(test)]
mod model_settings_tests {
    use super::*;
    #[test]
    fn register_select_update_remove_and_reload_models() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preferences.json");
        let mut initial = alloy::projects::Projects::default();
        initial.remember("/existing/repo");
        initial.save(&path).unwrap();
        let register = |name: &str, key: &str| json!({"op":"register_model","model":{"name":name,"base_url":"http://localhost:8000/v1","model":"test-model","api_key":key}});
        let first = model_settings(&register("first", "test-secret"), &path).unwrap();
        assert_eq!(first["selected_model"], "first");
        assert!(!first.to_string().contains("test-secret"));
        model_settings(&register("second", ""), &path).unwrap();
        assert_eq!(
            model_settings(&json!({"op":"select_model","name":"first"}), &path).unwrap()["selected_model"],
            "first"
        );
        model_settings(&register("first", ""), &path).unwrap();
        let saved = alloy::projects::Projects::read(&path).unwrap();
        assert_eq!(
            saved.direct_models[0].api_key.as_deref(),
            Some("test-secret")
        );
        assert_eq!(saved.roots, vec!["/existing/repo"]);
        assert_eq!(saved.acp_agents[0].name, "Xiaoli");
        assert!(model_settings(&json!({"op":"select_model","name":"missing"}), &path).is_err());
        assert_eq!(
            model_settings(&json!({"op":"remove_model","name":"first"}), &path).unwrap()["selected_model"],
            "second"
        );
        assert_eq!(
            model_settings(&json!({"op":"remove_model","name":"second"}), &path).unwrap()["selected_model"],
            ""
        );
        assert!(
            alloy::projects::Projects::read(&path)
                .unwrap()
                .direct_models
                .is_empty()
        );
    }

    #[test]
    fn save_and_reload_pre_commit_settings() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("preferences.json");
        let saved = save_pre_commit_settings(
            &json!({
                "op": "save_pre_commit_settings",
                "enabled": true,
                "rust": true,
                "go": false,
                "js": true,
                "repo_root": "/tmp/example-repo",
                "repo_command": "cargo fmt --manifest-path shared/core/Cargo.toml -- --check"
            }),
            &path,
        )
        .unwrap();
        assert_eq!(saved["pre_commit"]["enabled"], true);
        assert_eq!(saved["pre_commit"]["go"], false);
        assert_eq!(
            saved["pre_commit"]["repo_commands"]["/tmp/example-repo"],
            "cargo fmt --manifest-path shared/core/Cargo.toml -- --check"
        );
        let cleared = save_pre_commit_settings(
            &json!({
                "op": "save_pre_commit_settings",
                "repo_root": "/tmp/example-repo",
                "repo_command": "   "
            }),
            &path,
        )
        .unwrap();
        assert!(
            cleared["pre_commit"]["repo_commands"]
                .as_object()
                .unwrap()
                .is_empty()
        );
    }

    #[test]
    fn repo_gates_isolate_different_repositories() {
        let gates = Arc::new(Mutex::new(HashMap::new()));
        let a1 = repo_gate(&gates, "/tmp/repo-a").unwrap();
        let a2 = repo_gate(&gates, "/tmp/repo-a").unwrap();
        let b = repo_gate(&gates, "/tmp/repo-b").unwrap();
        assert!(Arc::ptr_eq(&a1, &a2));
        assert!(!Arc::ptr_eq(&a1, &b));
        let _lock_a = a1.lock().unwrap();
        // Locking repo B must succeed immediately while repo A is busy committing.
        assert!(b.try_lock().is_ok());
        assert!(a2.try_lock().is_err());
    }

    #[test]
    fn cancel_commit_signals_active_commit_token_for_repo() {
        let mut handler = Handler {
            watcher: Arc::new(Mutex::new(None)),
            initial: String::new(),
            gate: Arc::new(Mutex::new(())),
            repo_gates: Arc::new(Mutex::new(HashMap::new())),
            commit_cancels: Arc::new(Mutex::new(HashMap::new())),
        };
        let root = "/tmp/cancel-test-repo";
        let _commit_task = handler
            .start(
                "execute",
                to_ui(json!({"op": "ai_commit", "root": root, "after_commit": "tag", "push_tag": true})),
            )
            .unwrap();
        let token = handler
            .commit_cancels
            .lock()
            .unwrap()
            .get(root)
            .cloned()
            .expect("ai_commit must register a cancel token immediately");
        assert!(!token.load(Ordering::SeqCst));

        // Cancelling a different repo must not affect this repo.
        let _other_cancel = handler
            .start(
                "execute",
                to_ui(json!({"op": "cancel_commit", "root": "/tmp/other-repo"})),
            )
            .unwrap();
        assert!(!token.load(Ordering::SeqCst));

        // Cancelling the active repo flips the token synchronously inside start().
        let _cancel_task = handler
            .start(
                "execute",
                to_ui(json!({"op": "cancel_commit", "root": root})),
            )
            .unwrap();
        assert!(token.load(Ordering::SeqCst));
    }
}
