//! UI-facing host services: the Git operation dispatcher, audio, keep-awake, clipboard and the
//! updater guard. Nothing here knows about the widget toolkit.
use alloy::git::{self, Repository};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, Mutex},
};

use crate::audio_player::AudioPlayer;

pub type Gate = Arc<Mutex<()>>;
pub type Watcher = Arc<Mutex<Option<alloy::watch::RepositoryWatch>>>;
pub type ImageLoader = Arc<dyn Fn(&str) -> Result<(), String> + Send + Sync>;

/// Live apps touch the user's preferences, clipboard and updater; headless checks use a fixture
/// and stay isolated from them.
pub struct Host {
    pub live: bool,
    pub initial: String,
    pub fixture: Option<Value>,
    pub audio: AudioPlayer,
    awake: Awake,
    clipboard_last: Option<String>,
    gate: Gate,
    watcher: Watcher,
    image_loader: Option<ImageLoader>,
}

impl Host {
    pub fn new(initial: &str, fixture: Option<Value>) -> Result<Self, String> {
        let live = fixture.is_none();
        Ok(Self {
            live,
            initial: initial.to_owned(),
            fixture,
            audio: AudioPlayer::default(),
            awake: Awake::new(
                live,
                if live {
                    Some(alloy::preferences::store_path()?)
                } else {
                    None
                },
            )?,
            clipboard_last: None,
            gate: Arc::new(Mutex::new(())),
            watcher: Arc::new(Mutex::new(None)),
            image_loader: None,
        })
    }

    pub fn set_image_loader(&mut self, loader: ImageLoader) {
        self.image_loader = Some(loader);
    }

    pub fn awake_status(&self) -> alloy::awake::Status {
        self.awake.monitor.status()
    }

    pub fn awake_set_enabled(&self, enabled: bool) -> Result<alloy::awake::Status, String> {
        self.awake.set_enabled(enabled)
    }

    pub fn theme(&self) -> String {
        if !self.live {
            return super::theme::DEFAULT_THEME.to_owned();
        }
        alloy::preferences::store_path()
            .and_then(|path| alloy::preferences::Preferences::read(&path))
            .map(|prefs| super::theme::normalize(&prefs.theme).to_owned())
            .unwrap_or_else(|_| super::theme::DEFAULT_THEME.to_owned())
    }

    pub fn set_theme(&self, theme: &str) {
        if !self.live {
            return;
        }
        if let Ok(path) = alloy::preferences::store_path()
            && let Ok(mut prefs) = alloy::preferences::Preferences::read(&path)
        {
            prefs.theme = super::theme::normalize(theme).to_owned();
            let _ = prefs.save(&path);
        }
    }

    /// Records the text in fixtures; live apps also write the system clipboard.
    pub fn clipboard_write(&mut self, text: &str) -> Result<(), String> {
        if self.live {
            write_system_clipboard(text)?;
        }
        self.clipboard_last = Some(text.to_owned());
        Ok(())
    }

    pub fn clipboard_last(&self) -> Option<&str> {
        self.clipboard_last.as_deref()
    }

    pub fn updater_set_blocked(&self, blocked: bool) {
        if self.live {
            crate::updater::set_blocked(blocked);
        }
    }

    pub fn load_image(&self, asset: &str) -> Result<(), String> {
        match &self.image_loader {
            Some(loader) => loader(asset),
            None => Ok(()),
        }
    }

    pub fn spawn_parts(&self) -> TaskParts {
        TaskParts {
            initial: self.initial.clone(),
            gate: self.gate.clone(),
            watcher: self.watcher.clone(),
        }
    }
}

/// What a worker thread needs to run a Git task without the UI state.
#[derive(Clone)]
pub struct TaskParts {
    pub initial: String,
    pub gate: Gate,
    pub watcher: Watcher,
}

impl TaskParts {
    /// Runs one operation off the UI thread. File browsing must remain responsive while ACP
    /// holds the mutation gate, and read-only summaries must not queue behind network work.
    pub fn run(&self, data: Value) -> Result<Value, String> {
        let op = data["op"].as_str().unwrap_or("");
        if op == "select" {
            return Ok(execute(&data, &self.initial).unwrap_or_else(|error| {
                json!({"ok":false,"message":error,"snapshot":null,"document":null,"selection_id":data["selection_id"]})
            }));
        }
        if matches!(
            op,
            "projects"
                | "project_summaries"
                | "open_file"
                | "open_folder"
                | "tree"
                | "tree_preview"
        ) {
            return execute(&data, &self.initial);
        }
        let guard = self.gate.lock().map_err(|e| e.to_string())?;
        if op == "watch" {
            return self.watch(&data);
        }
        let output = match execute(&data, &self.initial) {
            Ok(value) => value,
            Err(error) => self.failure(&data, error),
        };
        drop(guard);
        Ok(output)
    }

    fn watch(&self, data: &Value) -> Result<Value, String> {
        let root = std::path::Path::new(data["root"].as_str().unwrap_or(""));
        let mut current = self.watcher.lock().map_err(|e| e.to_string())?;
        if current.as_ref().is_none_or(|w| w.root != root) {
            *current = None;
            *current = Some(alloy::watch::RepositoryWatch::new(&Repository::open(
                data["root"].as_str().unwrap_or(""),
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
            output["update"] = execute(&refresh, &self.initial)?;
        }
        Ok(output)
    }

    /// Keep the user's context when an operation fails: the snapshot, the current document and
    /// the merge message, so the UI can explain what went wrong without losing its place.
    fn failure(&self, data: &Value, error: String) -> Value {
        let repo = Repository::open(data["root"].as_str().unwrap_or("")).ok();
        let snapshot = repo.as_ref().and_then(|r| r.snapshot().ok());
        let document = repo.as_ref().zip(snapshot.as_ref()).and_then(|(r, s)| {
            s.files
                .iter()
                .find(|f| f.conflict)
                .or_else(|| {
                    s.files
                        .iter()
                        .find(|f| f.path == data["path"].as_str().unwrap_or(""))
                })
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
}

pub fn flag(v: &Value, key: &str) -> bool {
    v[key].as_bool().unwrap_or(false)
}

pub fn string<'a>(v: &'a Value, key: &str) -> &'a str {
    v[key].as_str().unwrap_or("")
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

/// Every repository operation the UI can ask for, as JSON in and JSON out.
pub fn execute(data: &Value, initial: &str) -> Result<Value, String> {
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
                return Err("Folder selection cancelled.".into());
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
    if op == "push_prepare" {
        repo.head_sha()?;
        return Ok(json!({"ok":true,"needs_upstream":!repo.has_upstream()?}));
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
    let mut tag_retry = None;
    let mut operation_ok = true;
    match op {
        "bootstrap" | "open" | "clone" | "browse" => repo.stage_committed_changes()?,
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
            message = "Committed staged changes.".into();
        }
        "commit" => {
            alloy::pre_commit::run_for_repo(&repo, &load_pre_commit_settings())?;
            repo.commit(string(data, "message"))?;
            message = "Committed staged changes.".into();
        }
        "ai_commit" => {
            let after_commit = alloy::commit::AfterCommit::parse(string(data, "after_commit"))?;
            let confirmed_tree = string(data, "confirmed_tree");
            if let Some((files, tree)) = alloy::cmsg::sensitive_review(&repo)? {
                if confirmed_tree != tree {
                    return Ok(
                        json!({"ok":false,"message":"AI commit blocked: sensitive filenames require your confirmation.","snapshot":repo.snapshot()?,"document":null,
                        "sensitive_review":{"files":files,"tree":tree,"root":repo.root.to_string_lossy(),"after_commit":string(data,"after_commit"),"push_tag":flag(data,"push_tag")}}),
                    );
                }
            }
            alloy::pre_commit::run_for_repo(&repo, &load_pre_commit_settings())?;
            let generated = alloy::cmsg::generate_and_commit_confirmed(
                &repo,
                if confirmed_tree.is_empty() {
                    None
                } else {
                    Some(confirmed_tree)
                },
            )?;
            commit_message = Some(generated.message);
            match generated.commit_result {
                Ok(_) => {
                    committed = true;
                    let follow_up = repo
                        .head_sha()
                        .map_err(alloy::tag::TagError::Plain)
                        .and_then(|head| {
                            alloy::commit::finish(
                                &repo,
                                after_commit,
                                &head,
                                flag(data, "push_tag"),
                            )
                        });
                    match follow_up {
                        Ok(done) => message = done,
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
            if op == "push" && !flag(data, "allow_upstream") && !repo.has_upstream()? {
                return Err(
                    "The upstream configuration changed. Click Push again to confirm its setup."
                        .into(),
                );
            }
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
    if op == "ai_commit" {
        result["committed"] = json!(committed);
        result["commit_message"] = json!(commit_message);
        if let Some(retry) = tag_retry {
            result["tag_retry"] = retry;
        }
    }
    if matches!(op, "tag_create" | "tag_push") {
        result["tagged"] = json!(true);
    }
    if matches!(op, "bootstrap" | "open" | "browse" | "clone") {
        let saved = (|| -> Result<(), String> {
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

pub struct Awake {
    monitor: alloy::awake::Monitor,
    preferences_path: Option<std::path::PathBuf>,
}
impl Awake {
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
    fn set_enabled(&self, enabled: bool) -> Result<alloy::awake::Status, String> {
        if let Some(path) = &self.preferences_path {
            let mut preferences = alloy::preferences::Preferences::read(path)?;
            preferences.keep_awake = enabled;
            preferences
                .save(path)
                .map_err(|e| format!("无法保存保持唤醒设置：{e}"))?;
        }
        Ok(self.monitor.set_enabled(enabled))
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
            let awake = Awake::new(false, Some(path.clone())).unwrap();
            assert_eq!(awake.monitor.status().enabled, !enabled);
            awake.set_enabled(enabled).unwrap();
            drop(awake);
            let restored = Awake::new(false, Some(path.clone())).unwrap();
            assert_eq!(restored.monitor.status().enabled, enabled);
            assert!(!restored.monitor.status().active);
        }
        // UI fixtures stay isolated from user preferences.
        assert!(!Awake::new(false, None).unwrap().monitor.status().enabled);
    }

    #[test]
    fn failed_save_does_not_change_checkbox_state() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("settings/preferences.json");
        let awake = Awake::new(false, Some(path.clone())).unwrap();
        std::fs::write(path.parent().unwrap(), "blocks directory creation").unwrap();
        assert!(awake.set_enabled(true).is_err());
        assert!(!awake.monitor.status().enabled);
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
        let response = execute(&json!({"op":"resolve","root":repo.root,"path":doc.path,"expected":doc.right,"exists":true,"content":doc.ours}), "").unwrap();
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

fn write_system_clipboard(text: &str) -> Result<(), String> {
    use std::{
        io::Write,
        process::{Command, Stdio},
    };
    let mut child = Command::new("/usr/bin/pbcopy")
        .env("LC_TYPE", "UTF-8")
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

#[cfg(test)]
mod clipboard_tests {
    use super::*;

    #[test]
    fn non_live_clipboard_records_text_without_touching_system() {
        let mut host = Host::new("", Some(json!({"ok":true}))).unwrap();
        host.clipboard_write("提交前检查未通过\nline 2").unwrap();
        assert_eq!(host.clipboard_last(), Some("提交前检查未通过\nline 2"));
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
}

/// Typed view of a `projects` file row, as `alloy::projects::file_rows` projects it.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FileRow {
    Group {
        group: String,
        count: usize,
        total: usize,
        mixed: bool,
        folded: bool,
        #[serde(default)]
        paths: Option<Vec<String>>,
    },
    File {
        file: alloy::git::FileEntry,
        included: bool,
        mixed: bool,
    },
}

pub fn file_rows(
    files: &[alloy::git::FileEntry],
    checked: &BTreeMap<String, bool>,
    partial: &BTreeSet<String>,
    collapsed: &BTreeMap<String, bool>,
    filter: &str,
) -> Vec<FileRow> {
    let value = alloy::projects::file_rows(&json!({
        "files": files, "checked": checked, "partial": partial, "collapsed": collapsed, "filter": filter
    }));
    value
        .as_array()
        .map(|rows| {
            rows.iter()
                .map(|row| match row["kind"].as_str() {
                    Some("file") => FileRow::File {
                        file: serde_json::from_value(row["file"].clone()).unwrap(),
                        included: row["included"] == json!(true),
                        mixed: row["mixed"] == json!(true),
                    },
                    _ => FileRow::Group {
                        group: row["group"].as_str().unwrap_or_default().to_owned(),
                        count: row["count"].as_u64().unwrap_or(0) as usize,
                        total: row["total"].as_u64().unwrap_or(0) as usize,
                        mixed: row["mixed"] == json!(true),
                        folded: row["folded"] == json!(true),
                        paths: None,
                    },
                })
                .collect()
        })
        .unwrap_or_default()
}

/// Paths of one visible group, for its group checkbox.
pub fn group_paths(files: &[alloy::git::FileEntry], group: &str, filter: &str) -> Vec<String> {
    alloy::projects::file_rows(&json!({"files": files, "group": group, "filter": filter}))
        .as_array()
        .map(|paths| {
            paths
                .iter()
                .filter_map(|p| p.as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

/// Project list rows: each overview plus the stable key its row is known by.
#[derive(Clone, Debug)]
pub struct ProjectRow {
    pub key: String,
    pub overview: alloy::projects::Overview,
}

pub fn project_rows(projects: &[alloy::projects::Overview]) -> Vec<ProjectRow> {
    projects
        .iter()
        .map(|p| ProjectRow {
            key: format!("project-{}", p.root),
            overview: p.clone(),
        })
        .collect()
}

pub fn committed_paths(value: &Value) -> Option<BTreeSet<String>> {
    serde_json::from_value(value.clone()).ok()
}
