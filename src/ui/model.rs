//! The whole UI state machine, independent of any widget toolkit: every Rhai handler of the
//! old script became a method here. Handlers queue `Task`s for a worker and the shell feeds
//! `Message`s back in, so `cargo test` can drive the app end to end without a window.
use alloy::git::{Document, Snapshot};
use alloy::history::{Commit, Details};
use alloy::llm::Protocol;
use alloy::projects::{AcpAgent, Overview};
use rune::TextEdit;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet, VecDeque};

use super::host::{self, FileRow, Host, ProjectRow};
use crate::audio_player::AudioStatus;
use crate::shortcuts::Shortcut;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Layout {
    #[default]
    Split,
    Unified,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Whitespace {
    #[default]
    Exact,
    IgnoreChanges,
    IgnoreAll,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Tab {
    #[default]
    Work,
    Staged,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Confirm {
    #[default]
    None,
    SensitiveCommit,
    Tag,
    TagGo,
    TagRetry,
    AbortMerge,
    RollbackAll,
    DeleteFile,
    Rollback,
    Push,
    Pull,
    Close,
    Delete,
    Discard,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Palette {
    #[default]
    None,
    Actions,
    Vcs,
    Recent,
    Files,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Registration {
    #[default]
    Acp,
    Model,
}

/// A directly registered model as the settings page lists it (never with its key).
#[derive(Clone, Debug, PartialEq, Deserialize)]
pub struct DirectModel {
    #[serde(default)]
    pub protocol: Protocol,
    pub name: String,
    pub base_url: String,
    pub model: String,
    #[serde(default)]
    pub max_tokens: u64,
    #[serde(default)]
    pub has_api_key: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Deserialize)]
pub struct SensitiveReview {
    #[serde(default)]
    pub files: Vec<String>,
    #[serde(default)]
    pub tree: String,
    #[serde(default)]
    pub root: String,
    #[serde(default)]
    pub after_commit: Option<String>,
    #[serde(default)]
    pub push_tag: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CommitSelection {
    pub index: String,
    pub old_path: String,
    pub full: bool,
}

#[derive(Clone, Debug, Default)]
pub struct ProjectSession {
    pub commit: String,
    pub filter: String,
    pub selection: BTreeMap<String, CommitSelection>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WireSelection {
    pub key: String,
    pub asset: String,
    pub id: String,
    pub flash: u64,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TreeFolder {
    #[serde(default)]
    pub open: bool,
    #[serde(default)]
    pub loading: bool,
    #[serde(default)]
    pub entries: Vec<TreeEntry>,
    #[serde(default)]
    pub error: String,
}

#[derive(Clone, Debug, Default, Deserialize)]
pub struct TreeEntry {
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub kind: String,
}

#[derive(Clone, Debug, PartialEq)]
pub struct TreeRow {
    pub key: String,
    pub kind: String,
    pub name: String,
    pub path: String,
    pub depth: usize,
    pub open: bool,
}

#[derive(Clone, Debug, Deserialize)]
pub struct TagRetry {
    #[serde(default)]
    pub version: String,
    #[serde(default)]
    pub commit: String,
    #[serde(default)]
    pub remote: String,
    #[serde(default)]
    pub push_url: String,
}

#[derive(Clone, Debug)]
pub enum TagInfo {
    Preview(alloy::tag::TagPreview),
    Retry(TagRetry),
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HunkControl {
    pub index: usize,
    pub old_start: usize,
    pub new_start: usize,
    pub checked: bool,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaletteItem {
    pub label: String,
    pub hint: String,
    pub value: String,
}

/// What a finished task should do with its result. Each variant names the success handler;
/// failures go to that handler's error counterpart.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Continuation {
    Loaded,
    AiFinished,
    Selected,
    WatchLoaded,
    ProjectsLoaded,
    ProjectSummariesLoaded,
    HistoryLoaded,
    PushPrepared,
    AcpSettingsSaved,
    FileOpened,
    TreeLoaded { epoch: u64, path: String },
    TreePreviewLoaded { id: u64 },
}

#[derive(Clone, Debug)]
pub enum Message {
    TaskDone {
        cont: Continuation,
        result: Result<Value, String>,
    },
    /// The 750 ms heartbeat: keep-awake status, audio, the worktree watcher and project summaries.
    Tick,
    WireFlashEnded(u64),
}

pub struct AppState {
    pub host: Host,
    pub tasks: VecDeque<Task>,
    /// Set by `closing` when the window may go away; the shell closes it.
    pub close_requested: bool,
    /// Set once the user confirmed closing despite unsaved work or an in-flight operation.
    pub close_forced: bool,
    /// Bumped whenever focus should land on the diff, the commit box, the filter or the editor.
    pub focus_diff_id: u64,
    /// Bumped whenever `doc` or `draft` changes, so stale hunk controls can refuse clicks.
    doc_revision: u64,

    watch_tick_id: u64,
    watch_epoch: u64,
    watch_seen: u64,
    watch_pending: bool,
    watch_root: String,
    pub awake_enabled: bool,
    pub awake_active: bool,
    pub awake_detail: String,
    pub awake_open: bool,
    pub awake_error: String,
    pub awake_agents: Vec<alloy::awake::Agent>,
    pub root: TextEdit,
    pub url: TextEdit,
    pub filter: TextEdit,
    pub message: String,
    pub commit: TextEdit,
    draft: TextEdit,
    pub mode: Layout,
    pub tab: Tab,
    pub confirm: Confirm,
    pub hide_unchanged: bool,
    pub mode_open: bool,
    pub whitespace_open: bool,
    pub whitespace: Whitespace,
    pub open_tabs: Vec<String>,
    pub summaries_pending: bool,
    pub summaries_error: String,
    pub large_file_rows: Vec<FileRow>,
    pub project_rows: Vec<ProjectRow>,
    pub projects_open: bool,
    pub projects_loading: bool,
    pub add_project: bool,
    pub acp_page_open: bool,
    pub acp_select_open: bool,
    pub acp_agents: Vec<AcpAgent>,
    pub direct_models: Vec<DirectModel>,
    pub selected_model: String,
    pub registration_type: Registration,
    pub model_protocol: Protocol,
    pub model_protocol_open: bool,
    pub model_base_url: TextEdit,
    pub model_id: TextEdit,
    pub model_api_key: TextEdit,
    pub selected_acp: String,
    pub acp_new_name: TextEdit,
    pub acp_new_command: TextEdit,
    pub acp_clear_new_fields: bool,
    pub acp_message: String,
    pub pre_commit_enabled: bool,
    pub pre_commit_rust: bool,
    pub pre_commit_go: bool,
    pub pre_commit_js: bool,
    pub pre_commit_repo_commands: BTreeMap<String, String>,
    pub pre_commit_repo_cmd_input: TextEdit,
    pub projects: Vec<Overview>,
    pub project_sessions: BTreeMap<String, ProjectSession>,
    pub selecting: bool,
    pub pending_path: String,
    pub pending_staged: bool,
    pub selection_id: u64,
    pub sidebar_visible: bool,
    pub palette: Palette,
    pub palette_query: TextEdit,
    pub focus_commit_id: u64,
    pub focus_filter_id: u64,
    pub focus_editor_id: u64,
    pub shortcuts: Vec<Shortcut>,
    pub advanced: bool,
    pub image_actual: bool,
    pub svg_source: String,
    pub wire_selection: Option<WireSelection>,
    pub wire_sequence: u64,
    pub audio_status: AudioStatus,
    pub partial: BTreeMap<String, bool>,
    pub included: BTreeMap<String, bool>,
    pub collapsed: BTreeMap<String, bool>,
    pub tag: Option<TagInfo>,
    pub tag_choice: String,
    pub log_mode: bool,
    pub history_more: bool,
    pub history_selected: String,
    pub history_file: String,
    pub history_commits: Vec<Commit>,
    pub history_details: Option<Details>,
    pub history_doc: Option<Document>,
    pub tree_mode: bool,
    pub tree_epoch: u64,
    pub tree_folders: BTreeMap<String, TreeFolder>,
    pub tree_preview_id: u64,
    pub tree_file: String,
    pub tree_preview_error: String,
    pub tree_document: Option<Document>,
    pub file_menu: String,
    pub rollback_path: String,
    pub delete_path: String,
    pub committed_paths: Option<BTreeSet<String>>,
    pub operation_error: String,
    pub operation_error_copied: bool,
    pub theme: String,
    pub sensitive_review: Option<SensitiveReview>,
    pub busy: bool,
    pub ai_running: bool,
    pub editor: bool,
    pub base_view: bool,
    pub repo: Option<Snapshot>,
    doc: Option<Document>,
}

fn opt<T: serde::de::DeserializeOwned>(value: &Value) -> Option<T> {
    if value.is_null() {
        None
    } else {
        serde_json::from_value(value.clone()).ok()
    }
}

fn text(value: &Value, key: &str) -> String {
    value[key].as_str().unwrap_or_default().to_owned()
}

fn flag(value: &Value, key: &str) -> bool {
    value[key].as_bool().unwrap_or(false)
}

fn merge_extra(data: &mut Value, extra: Value) {
    if let Some(obj) = extra.as_object() {
        for (key, value) in obj {
            data[key] = value.clone();
        }
    }
}

impl AppState {
    pub fn new(host: Host) -> Self {
        let theme = host.theme();
        Self {
            host,
            tasks: VecDeque::new(),
            close_requested: false,
            close_forced: false,
            focus_diff_id: 0,
            doc_revision: 0,
            watch_tick_id: 0,
            watch_epoch: 0,
            watch_seen: 0,
            watch_pending: false,
            watch_root: String::new(),
            awake_enabled: false,
            awake_active: false,
            awake_detail: "勾选后，在 Codex、Kimi、OpenCode 或 Claude Code 工作时保持系统和屏幕唤醒，防止闲置熄屏后自动锁屏。".into(),
            awake_open: false,
            awake_error: String::new(),
            awake_agents: Vec::new(),
            root: TextEdit::default(),
            url: TextEdit::default(),
            filter: TextEdit::default(),
            message: "Opening Alloy…".into(),
            commit: TextEdit::default(),
            draft: TextEdit::default(),
            mode: Layout::Split,
            tab: Tab::Work,
            confirm: Confirm::None,
            hide_unchanged: true,
            mode_open: false,
            whitespace_open: false,
            whitespace: Whitespace::Exact,
            open_tabs: Vec::new(),
            summaries_pending: false,
            summaries_error: String::new(),
            large_file_rows: Vec::new(),
            project_rows: Vec::new(),
            projects_open: false,
            projects_loading: false,
            add_project: false,
            acp_page_open: false,
            acp_select_open: false,
            acp_agents: Vec::new(),
            direct_models: Vec::new(),
            selected_model: String::new(),
            registration_type: Registration::Acp,
            model_protocol: Protocol::OpenaiChat,
            model_protocol_open: false,
            model_base_url: TextEdit::default(),
            model_id: TextEdit::default(),
            model_api_key: TextEdit::default(),
            selected_acp: "Xiaoli".into(),
            acp_new_name: TextEdit::default(),
            acp_new_command: TextEdit::default(),
            acp_clear_new_fields: false,
            acp_message: String::new(),
            pre_commit_enabled: true,
            pre_commit_rust: true,
            pre_commit_go: true,
            pre_commit_js: true,
            pre_commit_repo_commands: BTreeMap::new(),
            pre_commit_repo_cmd_input: TextEdit::default(),
            projects: Vec::new(),
            project_sessions: BTreeMap::new(),
            selecting: false,
            pending_path: String::new(),
            pending_staged: false,
            selection_id: 0,
            sidebar_visible: true,
            palette: Palette::None,
            palette_query: TextEdit::default(),
            focus_commit_id: 0,
            focus_filter_id: 0,
            focus_editor_id: 0,
            shortcuts: Vec::new(),
            advanced: false,
            image_actual: false,
            svg_source: String::new(),
            wire_selection: None,
            wire_sequence: 0,
            audio_status: AudioStatus::default(),
            partial: BTreeMap::new(),
            included: BTreeMap::new(),
            collapsed: BTreeMap::new(),
            tag: None,
            tag_choice: String::new(),
            log_mode: false,
            history_more: false,
            history_selected: String::new(),
            history_file: String::new(),
            history_commits: Vec::new(),
            history_details: None,
            history_doc: None,
            tree_mode: false,
            tree_epoch: 0,
            tree_folders: BTreeMap::new(),
            tree_preview_id: 0,
            tree_file: String::new(),
            tree_preview_error: String::new(),
            tree_document: None,
            file_menu: String::new(),
            rollback_path: String::new(),
            delete_path: String::new(),
            committed_paths: None,
            operation_error: String::new(),
            operation_error_copied: false,
            theme,
            sensitive_review: None,
            busy: false,
            ai_running: false,
            editor: false,
            base_view: false,
            repo: None,
            doc: None,
        }
    }

    pub fn snapshot(&self) -> Option<&Snapshot> {
        self.repo.as_ref()
    }
    pub fn doc(&self) -> Option<&Document> {
        self.doc.as_ref()
    }
    /// The draft as an editable field, for the editor widgets.
    pub fn draft_edit(&self) -> &TextEdit {
        &self.draft
    }
    pub fn draft_edit_mut(&mut self) -> &mut TextEdit {
        &mut self.draft
    }
    pub fn draft(&self) -> &str {
        &self.draft.text
    }
    pub fn doc_revision(&self) -> u64 {
        self.doc_revision
    }
    fn set_doc(&mut self, doc: Option<Document>) {
        self.doc = doc;
        self.doc_revision += 1;
    }
    fn set_draft(&mut self, draft: impl Into<String>) {
        self.draft.replace_text(draft.into());
        self.doc_revision += 1;
    }

    // ----- task plumbing -----

    fn start_task(&mut self, data: Value, cont: Continuation) {
        self.tasks.push_back(Task { data, cont });
    }

    pub fn take_tasks(&mut self) -> VecDeque<Task> {
        std::mem::take(&mut self.tasks)
    }

    /// Feeds a finished task or timer event back into the state machine.
    pub fn deliver(&mut self, msg: Message) {
        match msg {
            Message::Tick => self.watch_tick(),
            Message::WireFlashEnded(sequence) => self.wiring_end_flash(sequence),
            Message::TaskDone { cont, result } => match (cont, result) {
                (Continuation::Loaded, Ok(v)) => self.loaded(v),
                (Continuation::Loaded, Err(e)) => self.failed(&e),
                (Continuation::AiFinished, Ok(v)) => self.ai_finished(v),
                (Continuation::AiFinished, Err(e)) => {
                    self.ai_running = false;
                    self.failed(&e);
                }
                (Continuation::Selected, Ok(v)) => self.selected(v),
                (Continuation::Selected, Err(e)) => self.selection_failed(&e),
                (Continuation::WatchLoaded, Ok(v)) => self.watch_loaded(v),
                (Continuation::WatchLoaded, Err(e)) => self.watch_failed(&e),
                (Continuation::ProjectsLoaded, Ok(v)) => self.projects_loaded(v),
                (Continuation::ProjectsLoaded, Err(e)) => self.projects_failed(&e),
                (Continuation::ProjectSummariesLoaded, Ok(v)) => self.project_summaries_loaded(v),
                (Continuation::ProjectSummariesLoaded, Err(e)) => self.project_summaries_failed(&e),
                (Continuation::HistoryLoaded, Ok(v)) => self.history_loaded(v),
                (Continuation::HistoryLoaded, Err(e)) => self.history_failed(&e),
                (Continuation::PushPrepared, Ok(v)) => self.push_prepared(v),
                (Continuation::PushPrepared, Err(e)) => self.failed(&e),
                (Continuation::AcpSettingsSaved, Ok(v)) => self.acp_settings_saved(v),
                (Continuation::AcpSettingsSaved, Err(e)) => self.acp_settings_failed(&e),
                (Continuation::FileOpened, Ok(v)) => self.file_opened(v),
                (Continuation::FileOpened, Err(e)) => self.file_open_failed(e),
                (Continuation::TreeLoaded { epoch, path }, Ok(v)) => {
                    self.tree_finish(
                        epoch,
                        &path,
                        opt(&v["entries"]).unwrap_or_default(),
                        String::new(),
                    );
                }
                (Continuation::TreeLoaded { epoch, path }, Err(e)) => {
                    self.tree_finish(epoch, &path, Vec::new(), e)
                }
                (Continuation::TreePreviewLoaded { id }, Ok(v)) => self.tree_preview_loaded(id, v),
                (Continuation::TreePreviewLoaded { id }, Err(e)) => self.tree_preview_failed(id, e),
            },
        }
    }

    /// Runs every queued task on this thread and delivers the results, until nothing is left.
    /// Tests and `--check` use this instead of worker threads.
    pub fn pump(&mut self) {
        let parts = self.host.spawn_parts();
        while let Some(task) = self.tasks.pop_front() {
            let result = parts.run(task.data);
            self.deliver(Message::TaskDone {
                cont: task.cont,
                result,
            });
        }
    }

    // ----- status and errors -----

    pub fn dirty(&self) -> bool {
        self.doc
            .as_ref()
            .is_some_and(|d| self.draft.text != d.right)
    }
    fn status(&mut self, message: impl Into<String>) {
        self.message = message.into();
    }
    fn set_error(&mut self, message: impl Into<String>) {
        self.operation_error = message.into();
        self.operation_error_copied = false;
    }
    fn failed(&mut self, error: &str) {
        self.busy = false;
        self.set_error(error.to_owned());
        self.status(error.to_owned());
    }
    pub fn dismiss_error(&mut self) {
        self.set_error("");
    }
    pub fn copy_error(&mut self) {
        let message = self.operation_error.clone();
        if message.is_empty() {
            return;
        }
        match self.host.clipboard_write(&message) {
            Ok(()) => {
                self.operation_error_copied = true;
                self.status("已复制错误明细到剪贴板");
            }
            Err(error) => self.status(format!("复制失败：{error}")),
        }
    }

    // ----- images -----

    fn prepare_images(&mut self, document: &mut Document) {
        let Some(images) = &mut document.images else {
            return;
        };
        for preview in [&mut images.left, &mut images.right].into_iter().flatten() {
            if preview.error.is_empty() {
                if let Err(error) = self.host.load_image(&preview.asset) {
                    preview.error = error;
                }
            }
            if let Some(wiring) = &preview.wiring
                && self.host.load_image(&wiring.muted_asset).is_err()
            {
                preview.wiring = None;
            }
        }
    }
    pub fn image_source_available(d: &Document) -> bool {
        d.images.as_ref().is_some_and(|i| i.source_available)
    }
    pub fn show_image_preview(&self, d: &Document, key: &str) -> bool {
        d.images.is_some() && !(Self::image_source_available(d) && self.svg_source == key)
    }
    pub fn toggle_image_source(&mut self, key: &str) {
        self.svg_source = if self.svg_source == key {
            String::new()
        } else {
            key.to_owned()
        };
    }
    pub fn image_zoom(&mut self) {
        self.image_actual = !self.image_actual;
    }

    // ----- repository results -----

    /// Compare staged file membership and full/partial inclusion independently of file order.
    pub fn commit_selection(snapshot: &Snapshot) -> BTreeMap<String, CommitSelection> {
        snapshot
            .files
            .iter()
            .filter(|f| f.index != " " && f.index != "?" && !f.conflict)
            .map(|f| {
                (
                    f.path.clone(),
                    CommitSelection {
                        index: f.index.clone(),
                        old_path: f.old_path.clone(),
                        full: f.work == " ",
                    },
                )
            })
            .collect()
    }

    pub fn loaded(&mut self, result: Value) {
        let prior = self.repo.clone();
        let result_snapshot: Option<Snapshot> = opt(&result["snapshot"]);
        let mut result_document: Option<Document> = opt(&result["document"]);
        let entering_merge = result_snapshot.as_ref().is_some_and(|s| s.merging)
            && prior.as_ref().is_none_or(|p| !p.merging);
        let ok = result["ok"] == json!(true);
        if let Some(document) = &mut result_document {
            self.prepare_images(document);
            if !self.log_mode && !self.tree_mode {
                self.audio_sync(Some(document));
            }
        }
        if !self.ai_running {
            self.busy = false;
        }
        self.status(text(&result, "message"));
        if !ok {
            self.set_error(text(&result, "message"));
        }
        if let Some(review) = opt::<SensitiveReview>(&result["sensitive_review"]) {
            self.sensitive_review = Some(review);
            self.confirm = Confirm::SensitiveCommit;
        }
        if let Some(retry) = opt::<TagRetry>(&result["tag_retry"]) {
            self.tag = Some(TagInfo::Retry(retry));
            self.confirm = Confirm::TagRetry;
        }
        if let Some(overview) = opt::<Overview>(&result["overview"]) {
            let mut projects = self.projects.clone();
            let mut found = false;
            for project in &mut projects {
                if project.root == overview.root {
                    *project = overview.clone();
                    found = true;
                }
            }
            if !found {
                projects.push(overview);
            }
            self.set_projects(projects);
        }
        if let Some(snapshot) = result_snapshot {
            self.file_menu.clear();
            if let Some(paths) = host::committed_paths(&result["committed_paths"]) {
                self.committed_paths = Some(paths);
            }
            let switched = prior.as_ref().is_none_or(|p| p.root != snapshot.root);
            if switched {
                self.tree_close();
                self.svg_source.clear();
                self.wire_selection = None;
                self.log_mode = false;
                self.history_commits.clear();
                self.history_details = None;
                self.history_doc = None;
                self.history_file.clear();
                self.history_selected.clear();
                self.history_more = false;
                let mut sessions = std::mem::take(&mut self.project_sessions);
                if let Some(previous) = &prior {
                    sessions.insert(
                        previous.root.clone(),
                        ProjectSession {
                            commit: self.commit.text.clone(),
                            filter: self.filter.text.clone(),
                            selection: Self::commit_selection(previous),
                        },
                    );
                }
                let saved = sessions.get(&snapshot.root).cloned().unwrap_or_default();
                self.commit.replace_text(
                    if snapshot.merging || saved.selection == Self::commit_selection(&snapshot) {
                        saved.commit
                    } else {
                        String::new()
                    },
                );
                self.filter.replace_text(saved.filter);
                self.project_sessions = sessions;
                self.included.clear();
                self.collapsed.clear();
                self.editor = false;
                self.base_view = false;
            } else if !snapshot.merging
                && prior
                    .as_ref()
                    .is_some_and(|p| Self::commit_selection(p) != Self::commit_selection(&snapshot))
            {
                self.commit.clear();
            }
            let mut current = BTreeMap::new();
            let mut mixed = BTreeMap::new();
            if switched {
                self.open_tabs.clear();
            }
            for file in &snapshot.files {
                let staged = file.index != " " && file.index != "?" && !file.conflict;
                current.insert(file.path.clone(), staged && file.work == " ");
                if staged && file.work != " " {
                    mixed.insert(file.path.clone(), true);
                }
            }
            self.partial = mixed;
            self.included = current;
            self.repo = Some(snapshot);
            self.sync_file_rows();
        }
        let commit_message = opt::<String>(&result["commit_message"]);
        if let Some(message) = commit_message {
            self.commit.replace_text(message);
        }
        let merge_message = opt::<String>(&result["merge_message"]);
        if let Some(message) = merge_message
            && (entering_merge || self.commit.text.is_empty())
        {
            self.commit.replace_text(message);
        }
        let conflict_count = self
            .repo
            .as_ref()
            .map(|s| s.files.iter().filter(|f| f.conflict).count())
            .unwrap_or(0);
        if self.repo.as_ref().is_some_and(|s| s.merging) && conflict_count > 0 {
            self.log_mode = false;
            self.sidebar_visible = true;
        }
        if !ok {
            if !self.dirty()
                && let Some(document) = result_document
            {
                let conflict = document.conflict;
                let right = document.right.clone();
                self.set_doc(Some(document));
                self.set_draft(right);
                self.editor = conflict;
                self.tab = Tab::Work;
            }
            return;
        }
        if let Some(draft) = opt::<String>(&result["draft"]) {
            self.set_draft(draft);
            return;
        }
        let previous = self.doc.clone();
        if let Some(d) = &result_document
            && !self.open_tabs.contains(&d.path)
        {
            self.open_tabs.push(d.path.clone());
        }
        self.set_doc(result_document.clone());
        self.confirm = Confirm::None;
        if self.repo.is_some() {
            self.add_project = false;
        }
        if let Some(s) = &self.repo {
            self.root.replace_text(s.root.clone());
        }
        if let Some(d) = result_document {
            let previous_path = previous.as_ref().map(|p| p.path.clone());
            self.set_draft(d.right.clone());
            self.tab = if d.staged { Tab::Staged } else { Tab::Work };
            if previous_path.as_deref() != Some(d.path.as_str()) {
                self.editor = d.conflict;
            }
        } else {
            self.set_draft("");
        }
        if let Some(preview) = opt::<alloy::tag::TagPreview>(&result["tag_preview"]) {
            self.tag = Some(TagInfo::Preview(preview));
            self.confirm = Confirm::Tag;
        }
        if result["tagged"] == json!(true) {
            self.tag = None;
            self.tag_choice.clear();
        }
    }

    pub fn request(&mut self, op: &str, extra: Value) {
        self.watch_invalidate();
        if self.selecting || self.busy {
            return;
        }
        let active = self.repo.clone();
        let repo_root = if op == "open" || op == "clone" || active.is_none() {
            self.root.text.clone()
        } else {
            active.as_ref().map(|s| s.root.clone()).unwrap_or_default()
        };
        let mut data = json!({
            "op": op,
            "root": repo_root,
            "path": self.doc.as_ref().map(|d| d.path.clone()).unwrap_or_default(),
            "staged": self.tab == Tab::Staged,
        });
        merge_extra(&mut data, extra);
        // Clear immediately when a staging change starts, including changing blocks in an
        // already selected file; waiting for Git's reply leaves stale text visible.
        if active.as_ref().is_some_and(|s| !s.merging)
            && ["stage_paths", "stage_hunks", "stage", "unstage"].contains(&op)
        {
            self.commit.clear();
        }
        self.set_error("");
        self.busy = true;
        self.sync_update_guard();
        self.status(format!("{op}…"));
        if op == "ai_commit" {
            self.ai_running = true;
            self.start_task(data, Continuation::AiFinished);
        } else {
            self.start_task(data, Continuation::Loaded);
        }
    }
    fn navigation_blocked(&self) -> bool {
        self.busy && !self.ai_running
    }
    fn ai_finished(&mut self, mut result: Value) {
        let current = self.doc.clone();
        let path = if self.selecting {
            self.pending_path.clone()
        } else {
            current.as_ref().map(|d| d.path.clone()).unwrap_or_default()
        };
        let staged = if self.selecting {
            self.pending_staged
        } else {
            self.tab == Tab::Staged
        };
        let mut keep = false;
        if let Some(files) = result["snapshot"]["files"].as_array() {
            keep = files.iter().any(|file| file["path"] == json!(path));
        }
        let has_review = !result["sensitive_review"].is_null();
        let has_retry = !result["tag_retry"].is_null();
        self.selection_id += 1;
        self.selecting = false;
        self.pending_path.clear();
        self.ai_running = false;
        if keep {
            result["document"] = json!(current);
        }
        self.loaded(result);
        if keep && !has_review && !has_retry {
            self.load_selection(&path, staged);
        }
    }
    fn sync_update_guard(&self) {
        let merging = self.repo.as_ref().is_some_and(|s| s.merging);
        self.host
            .updater_set_blocked(self.watch_blocked() || merging);
    }
    fn watch_invalidate(&mut self) {
        self.watch_epoch += 1;
    }
    fn watch_blocked(&self) -> bool {
        self.busy || self.selecting || self.dirty() || self.confirm != Confirm::None
    }
    fn watch_tick(&mut self) {
        self.watch_tick_id += 1;
        let status = self.host.awake_status();
        self.awake_update(status);
        self.audio_status = self.host.audio.status();
        self.sync_update_guard();
        if self.watch_tick_id % 12 == 1 {
            self.refresh_project_summaries();
        }
        if self.acp_page_open {
            return;
        }
        let Some(s) = self.repo.clone() else {
            return;
        };
        if self.watch_pending || self.watch_blocked() {
            return;
        }
        if self.watch_root != s.root {
            self.watch_root = s.root.clone();
            self.watch_seen = 0;
        }
        self.watch_pending = true;
        self.start_task(
            json!({
                "op":"watch", "root":s.root,
                "path": self.doc.as_ref().map(|d| d.path.clone()).unwrap_or_default(),
                "staged": self.tab == Tab::Staged,
                "seen": self.watch_seen, "epoch": self.watch_epoch,
            }),
            Continuation::WatchLoaded,
        );
    }
    fn watch_failed(&mut self, error: &str) {
        self.watch_pending = false;
        self.status(format!("Auto-refresh: {error}"));
    }
    fn watch_loaded(&mut self, result: Value) {
        self.watch_pending = false;
        let Some(s) = self.repo.clone() else {
            return;
        };
        if s.root != text(&result, "watch_root")
            || self.watch_epoch != result["watch_epoch"].as_u64().unwrap_or(0)
            || self.watch_blocked()
        {
            return;
        }
        let Some(revision) = result["revision"].as_u64() else {
            return;
        };
        self.watch_seen = revision;
        let mut update = result["update"].clone();
        if update.is_null() {
            return;
        }
        if self.doc.is_none() {
            update["document"] = Value::Null;
        }
        let same = update["snapshot"] == json!(s)
            && update["document"] == json!(self.doc.as_ref().map(|d| d.right.clone()));
        if same {
            return;
        }
        let message = self.message.clone();
        let editing = self.editor;
        let tab = self.tab;
        self.loaded(update);
        self.message = message;
        self.editor = editing;
        self.tab = tab;
    }
    fn guard(&mut self) -> bool {
        if self.selecting || self.busy {
            return false;
        }
        if self.dirty() {
            self.status(
                "You have an unsaved draft. Save it or discard it before changing context.",
            );
            return false;
        }
        true
    }

    // ----- lifecycle -----

    pub fn init(&mut self) {
        self.shortcuts = crate::shortcuts::all();
        self.projects_loading = true;
        self.start_task(json!({"op":"projects"}), Continuation::ProjectsLoaded);
        match self.host.fixture.clone() {
            Some(fixture) if !fixture.is_null() => self.loaded(fixture),
            _ => self.request("bootstrap", json!({})),
        }
    }
    pub fn close_active(&mut self) {
        if let Some(path) = self.doc.as_ref().map(|d| d.path.clone()) {
            self.close_tab(&path);
        }
    }
    fn move_tab(&mut self, direction: isize) {
        if !self.guard() {
            return;
        }
        let tabs = self.open_tabs.clone();
        let Some(d) = &self.doc else {
            return;
        };
        if tabs.len() < 2 {
            return;
        }
        let Some(index) = tabs.iter().position(|t| *t == d.path) else {
            return;
        };
        let n = tabs.len() as isize;
        let next = tabs[((index as isize + direction + n) % n) as usize].clone();
        self.select(&next);
    }
    pub fn next_tab(&mut self) {
        self.move_tab(1);
    }
    pub fn previous_tab(&mut self) {
        self.move_tab(-1);
    }
    pub fn focus_commit(&mut self) {
        if self.repo.is_some() {
            self.sidebar_visible = true;
            self.focus_commit_id += 1;
        }
    }
    pub fn focus_files(&mut self) {
        self.sidebar_visible = true;
        self.focus_filter_id += 1;
    }
    pub fn toggle_sidebar(&mut self) {
        self.sidebar_visible = !self.sidebar_visible;
    }
    pub fn hide_sidebar(&mut self) {
        self.sidebar_visible = false;
        self.focus_diff();
    }
    pub fn focus_diff(&mut self) {
        if let Some(d) = &self.doc
            && !self.show_image_preview(d, &format!("work:{}", d.path))
            && d.note.is_empty()
        {
            self.focus_diff_id += 1;
        }
    }
    pub fn edit_focus(&mut self) {
        let Some(d) = self.doc.clone() else {
            return;
        };
        if d.editable && !self.busy && !self.selecting {
            if Self::image_source_available(&d) {
                self.svg_source = format!("work:{}", d.path);
            }
            self.editor = true;
            self.focus_editor_id += 1;
        }
    }
    pub fn diff_settings(&mut self) {
        if let Some(d) = &self.doc
            && !self.show_image_preview(d, &format!("work:{}", d.path))
        {
            self.mode_open = true;
        }
    }
    pub fn escape_action(&mut self) {
        self.palette = Palette::None;
        self.confirm = Confirm::None;
        self.projects_open = false;
        self.mode_open = false;
        self.whitespace_open = false;
        self.add_project = false;
        self.wire_selection = None;
        self.focus_diff();
    }
    pub fn push_prompt(&mut self) {
        if !self.guard() {
            return;
        }
        let Some(root) = self.repo.as_ref().map(|s| s.root.clone()) else {
            return;
        };
        self.watch_invalidate();
        self.confirm = Confirm::None;
        self.busy = true;
        self.sync_update_guard();
        self.status("Push…");
        self.start_task(
            json!({"op":"push_prepare","root":root}),
            Continuation::PushPrepared,
        );
    }
    fn push_prepared(&mut self, result: Value) {
        self.busy = false;
        if result["ok"] != json!(true) {
            self.status(text(&result, "message"));
            return;
        }
        if result["needs_upstream"] == json!(true) {
            self.confirm = Confirm::Push;
            self.status("No upstream configured · confirm the first push");
        } else {
            self.request("push", json!({"allow_upstream":false}));
        }
    }
    pub fn pull_prompt(&mut self) {
        if self.guard() && self.repo.is_some() {
            self.confirm = Confirm::Pull;
        }
    }
    pub fn network_confirm(&mut self) {
        if !self.guard() {
            return;
        }
        match self.confirm {
            Confirm::Push => {
                self.confirm = Confirm::None;
                self.request("push", json!({"allow_upstream":true}));
            }
            Confirm::Pull => {
                self.confirm = Confirm::None;
                self.network("pull");
            }
            _ => {}
        }
    }
    pub fn commit_shortcut(&mut self) {
        if self.repo.is_some() && self.has_message() && self.selected_count() > 0 {
            self.commit();
        } else {
            self.status("Stage changes and enter a commit message first.");
        }
    }
    pub fn sensitive_commit_now(&mut self) {
        let Some(review) = self.sensitive_review.clone() else {
            return;
        };
        if self.repo.as_ref().is_none_or(|s| review.root != s.root) {
            return;
        }
        if self.guard() {
            self.confirm = Confirm::None;
            self.sensitive_review = None;
            self.request(
                "ai_commit",
                json!({
                    "confirmed_tree": review.tree,
                    "after_commit": review.after_commit.unwrap_or_else(|| "commit".into()),
                    "push_tag": review.push_tag.unwrap_or(false),
                }),
            );
        }
    }
    fn ai_commit_action(&mut self, action: &str) {
        if self.guard() && self.repo.is_some() {
            self.request(
                "ai_commit",
                json!({"after_commit": action, "push_tag": action == "tag"}),
            );
        }
    }
    pub fn ai_commit(&mut self) {
        self.ai_commit_action("commit");
    }
    pub fn ai_commit_push(&mut self) {
        self.ai_commit_action("push");
    }
    pub fn ai_commit_tag(&mut self) {
        self.ai_commit_action("tag");
    }

    // ----- palette -----

    fn palette_open(&mut self, mode: Palette) {
        self.palette_query.clear();
        self.palette = mode;
    }
    pub fn find_action(&mut self) {
        self.palette_open(Palette::Actions);
    }
    pub fn vcs_actions(&mut self) {
        self.palette_open(Palette::Vcs);
    }
    pub fn recent_files(&mut self) {
        self.palette_open(Palette::Recent);
    }
    pub fn find_file(&mut self) {
        self.palette_open(Palette::Files);
    }
    pub fn palette_query_change(&mut self, value: &str) {
        self.palette_query.replace_text(value.to_owned());
    }
    pub fn palette_items(&self) -> Vec<PaletteItem> {
        let query = self.palette_query.text.to_lowercase();
        let mut result = Vec::new();
        match self.palette {
            Palette::Actions | Palette::Vcs => {
                let mut seen = Vec::new();
                for item in &self.shortcuts {
                    if !seen.contains(&item.action)
                        && (self.palette != Palette::Vcs || item.group == "VCS")
                        && (query.is_empty()
                            || item.label.to_lowercase().contains(&query)
                            || item.key.contains(&query))
                    {
                        result.push(PaletteItem {
                            label: item.label.to_owned(),
                            hint: String::new(),
                            value: item.action.to_owned(),
                        });
                        seen.push(item.action);
                    }
                }
            }
            Palette::Recent | Palette::Files => {
                let paths: Vec<String> = if self.palette == Palette::Files {
                    self.repo
                        .as_ref()
                        .map(|s| s.files.iter().map(|f| f.path.clone()).collect())
                        .unwrap_or_default()
                } else {
                    self.open_tabs.clone()
                };
                for path in paths {
                    if query.is_empty() || path.to_lowercase().contains(&query) {
                        result.push(PaletteItem {
                            label: file_name(&path).to_owned(),
                            hint: path.clone(),
                            value: path,
                        });
                    }
                }
            }
            Palette::None => {}
        }
        result
    }
    pub fn palette_choose(&mut self, value: &str) {
        let mode = self.palette;
        self.palette = Palette::None;
        if matches!(mode, Palette::Actions | Palette::Vcs) {
            self.run_action(value);
        } else if self.repo.is_some() {
            self.select(value);
        }
    }
    pub fn palette_submit(&mut self) {
        if let Some(item) = self.palette_items().first() {
            let value = item.value.clone();
            self.palette_choose(&value);
        }
    }

    // ----- window and confirmations -----

    pub fn closing(&mut self) {
        if self.dirty() || self.busy {
            self.confirm = Confirm::Close;
        } else {
            self.close_now();
        }
    }
    pub fn close_now(&mut self) {
        self.close_forced = true;
        self.close_requested = true;
    }
    pub fn cancel(&mut self) {
        self.sensitive_review = None;
        self.confirm = Confirm::None;
        self.tag = None;
        self.tag_choice.clear();
    }
    pub fn has_message(&self) -> bool {
        !self.commit.text.trim().is_empty()
    }

    // ----- projects -----

    fn set_projects(&mut self, projects: Vec<Overview>) {
        self.project_rows = host::project_rows(&projects);
        self.projects = projects;
    }
    pub fn refresh_project_summaries(&mut self) {
        if self.summaries_pending || self.projects_loading {
            return;
        }
        self.summaries_pending = true;
        self.start_task(
            json!({"op":"project_summaries"}),
            Continuation::ProjectSummariesLoaded,
        );
    }
    fn project_summaries_loaded(&mut self, result: Value) {
        self.summaries_pending = false;
        self.summaries_error.clear();
        // Keep the active repository's newer, document-associated snapshot.
        let current = self
            .repo
            .as_ref()
            .and_then(|s| self.projects.iter().find(|p| p.root == s.root).cloned());
        let mut projects: Vec<Overview> = opt(&result["projects"]).unwrap_or_default();
        if let Some(current) = &current {
            match projects.iter_mut().find(|p| p.root == current.root) {
                Some(project) => *project = current.clone(),
                None => projects.push(current.clone()),
            }
        }
        self.set_projects(projects);
    }
    fn project_summaries_failed(&mut self, error: &str) {
        self.summaries_pending = false;
        self.summaries_error = format!("Project summaries: {error}");
    }
    fn projects_loaded(&mut self, result: Value) {
        self.projects_loading = false;
        let projects: Vec<Overview> = opt(&result["projects"]).unwrap_or_default();
        self.set_projects(projects);
        if result.get("acp_agents").is_some() {
            self.apply_ai_settings(&result);
        }
    }
    fn projects_failed(&mut self, error: &str) {
        self.projects_loading = false;
        if self.acp_page_open {
            self.acp_status(format!("无法加载 ACP 配置：{error}"));
        } else {
            self.status(format!("Cannot refresh projects: {error}"));
        }
    }
    pub fn copy_path(&mut self, path: &str) {
        if path.is_empty() {
            return;
        }
        match self.host.clipboard_write(path) {
            Ok(()) => self.status(format!("已复制路径：{path}")),
            Err(error) => self.status(format!("复制失败：{error}")),
        }
    }
    pub fn theme_change(&mut self, value: &str) {
        let next = super::theme::normalize(value).to_owned();
        self.theme = next.clone();
        self.host.set_theme(&next);
    }
    pub fn projects_toggle(&mut self, open: bool) {
        // The cached list opens immediately; the timer owns background refreshes.
        self.projects_open = open;
    }
    pub fn project_choose(&mut self, root: &str) {
        self.audio_stop();
        if !self.guard() {
            return;
        }
        self.projects_open = false;
        if self.repo.as_ref().is_some_and(|s| s.root == root) {
            return;
        }
        self.request("open", json!({"root": root, "staged": false, "path": ""}));
    }
    pub fn project_add(&mut self) {
        if self.guard() {
            self.projects_open = false;
            self.add_project = !self.add_project;
        }
    }
    pub fn root_change(&mut self, value: &str) {
        self.root.replace_text(value.to_owned());
    }
    pub fn url_change(&mut self, value: &str) {
        self.url.replace_text(value.to_owned());
    }
    pub fn filter_change(&mut self, value: &str) {
        self.filter.replace_text(value.to_owned());
        self.sync_file_rows();
    }
    pub fn commit_change(&mut self, value: &str) {
        self.commit.replace_text(value.to_owned());
    }
    /// The filter field was edited in place: reproject the virtual file rows.
    pub fn filter_changed(&mut self) {
        self.sync_file_rows();
    }
    /// The draft was edited in place: the watcher must not overwrite it.
    pub fn draft_changed(&mut self) {
        self.doc_revision += 1;
        self.watch_invalidate();
        self.sync_update_guard();
    }
    pub fn draft_change(&mut self, value: &str) {
        self.watch_invalidate();
        if !self.selecting {
            self.set_draft(value);
        }
        self.sync_update_guard();
    }
    pub fn open_repo(&mut self) {
        if self.guard() {
            self.request("open", json!({}));
        }
    }
    pub fn browse(&mut self) {
        if self.guard() {
            self.request("browse", json!({}));
        }
    }
    pub fn clone_repo(&mut self) {
        if self.guard() {
            let url = self.url.text.clone();
            self.request("clone", json!({"url": url}));
        }
    }
    pub fn refresh(&mut self) {
        if self.tree_mode {
            self.tree_reload();
            return;
        }
        if self.log_mode {
            if self.guard() {
                self.history_request("history", json!({"skip": 0}));
            }
            return;
        }
        if self.guard() && self.repo.is_some() {
            self.request("refresh", json!({"default_selection": true}));
        }
    }

    // ----- per-file actions -----

    pub fn file_menu_open(&mut self, path: &str, open: bool) {
        self.file_menu = if open { path.to_owned() } else { String::new() };
    }
    pub fn can_rollback(&self, path: &str) -> bool {
        let Some(paths) = &self.committed_paths else {
            return false;
        };
        self.repo
            .as_ref()
            .and_then(|s| s.files.iter().find(|f| f.path == path))
            .is_some_and(|f| paths.contains(path) || paths.contains(&f.old_path))
    }
    pub fn file_action(&mut self, path: &str, action: &str) {
        self.file_menu.clear();
        let Some(root) = self.repo.as_ref().map(|s| s.root.clone()) else {
            return;
        };
        let merging = self.repo.as_ref().is_some_and(|s| s.merging);
        if action == "open-file" || action == "open-folder" {
            let op = if action == "open-file" {
                "open_file"
            } else {
                "open_folder"
            };
            self.start_task(
                json!({"op": op, "root": root, "path": path}),
                Continuation::FileOpened,
            );
            return;
        }
        if action == "add-to-gitignore" && self.guard() && !merging {
            self.request("add_to_gitignore", json!({"path": path, "staged": false}));
        }
        if action == "rollback" && self.guard() && self.can_rollback(path) {
            self.rollback_path = path.to_owned();
            self.confirm = Confirm::Rollback;
        }
        if action == "delete-file" && self.guard() && !merging {
            self.delete_path = path.to_owned();
            self.confirm = Confirm::DeleteFile;
        }
    }
    fn file_opened(&mut self, result: Value) {
        self.status(text(&result, "message"));
    }
    fn file_open_failed(&mut self, error: String) {
        self.status(error);
    }
    pub fn delete_file_now(&mut self) {
        if self.guard() {
            let path = self.delete_path.clone();
            self.request("delete_file", json!({"path": path, "staged": false}));
        }
    }
    pub fn format_files(&mut self) {
        if self.guard() && self.repo.is_some() {
            self.request("format_files", json!({}));
        }
    }
    pub fn rollback_all(&mut self) {
        if self.guard() {
            self.confirm = Confirm::RollbackAll;
        }
    }
    pub fn rollback_now(&mut self) {
        if !self.guard() {
            return;
        }
        if self.confirm == Confirm::RollbackAll {
            self.request("rollback_all", json!({}));
        } else {
            let path = self.rollback_path.clone();
            self.request("rollback", json!({"path": path}));
        }
    }

    // ----- selection -----

    fn selection_failed(&mut self, error: &str) {
        self.selecting = false;
        self.pending_path.clear();
        self.status(error.to_owned());
    }
    fn selected(&mut self, result: Value) {
        if result["selection_id"].as_u64() != Some(self.selection_id) {
            return;
        }
        self.selecting = false;
        self.pending_path.clear();
        if result["ok"] == json!(true) {
            self.loaded(result);
        } else {
            self.status(text(&result, "message"));
        }
    }
    pub fn select_file(&mut self, path: &str, staged: bool) {
        self.watch_invalidate();
        if self.navigation_blocked() {
            return;
        }
        if self.dirty() {
            self.status(
                "You have an unsaved draft. Save it or discard it before changing context.",
            );
            return;
        }
        if !self.selecting
            && self
                .doc
                .as_ref()
                .is_some_and(|d| d.path == path && d.staged == staged)
        {
            return;
        }
        self.load_selection(path, staged);
    }
    fn load_selection(&mut self, path: &str, staged: bool) {
        self.audio_stop();
        let old_path = self
            .repo
            .as_ref()
            .and_then(|s| s.files.iter().find(|f| f.path == path))
            .map(|f| f.old_path.clone())
            .unwrap_or_default();
        let root = self
            .repo
            .as_ref()
            .map(|s| s.root.clone())
            .unwrap_or_default();
        let id = self.selection_id + 1;
        self.selection_id = id;
        self.pending_path = path.to_owned();
        self.pending_staged = staged;
        self.selecting = true;
        self.sync_update_guard();
        self.start_task(
            json!({"op":"select", "root": root, "path": path, "old_path": old_path, "staged": staged, "selection_id": id}),
            Continuation::Selected,
        );
    }
    pub fn select(&mut self, path: &str) {
        let staged = self.tab == Tab::Staged;
        self.select_file(path, staged);
    }
    pub fn set_tab(&mut self, value: Tab) {
        if let Some(d) = &self.doc {
            let (path, staged) = (d.path.clone(), value == Tab::Staged);
            self.select_file(&path, staged);
        }
    }
    pub fn open_tabs(&self) -> &[String] {
        &self.open_tabs
    }
    pub fn close_tab(&mut self, path: &str) {
        self.watch_invalidate();
        if self.selecting || self.navigation_blocked() {
            return;
        }
        if self.doc.as_ref().is_some_and(|d| d.path == path) && self.dirty() {
            return;
        }
        self.open_tabs.retain(|item| item != path);
        if self.doc.as_ref().is_some_and(|d| d.path == path) {
            if let Some(last) = self.open_tabs.last().cloned() {
                self.select(&last);
            } else {
                self.set_doc(None);
                self.set_draft("");
            }
        }
    }

    // ----- viewer settings -----

    pub fn mode_open_changed(&mut self, open: bool) {
        self.mode_open = open;
    }
    pub fn whitespace_open_changed(&mut self, open: bool) {
        self.whitespace_open = open;
    }
    pub fn whitespace_change(&mut self, value: Option<Whitespace>) {
        if let Some(value) = value {
            self.whitespace = value;
        }
        self.whitespace_open = false;
    }
    pub fn toggle_unchanged(&mut self) {
        self.hide_unchanged = !self.hide_unchanged;
    }
    pub fn set_mode(&mut self, value: Option<Layout>) {
        if let Some(value) = value {
            self.mode = value;
        }
        self.mode_open = false;
    }
    pub fn edit(&mut self) {
        self.editor = !self.editor;
    }
    pub fn base_toggle(&mut self) {
        self.base_view = !self.base_view;
    }
    fn save_data(&self) -> Value {
        match &self.doc {
            Some(d) => json!({"expected": d.right, "exists": d.exists, "content": self.draft.text}),
            None => json!({"expected": "", "exists": false, "content": self.draft.text}),
        }
    }
    pub fn save(&mut self) {
        if self.doc.as_ref().is_some_and(|d| d.editable) {
            let data = self.save_data();
            self.request("save", data);
        }
    }
    pub fn discard(&mut self) {
        self.confirm = Confirm::Discard;
    }
    pub fn discard_now(&mut self) {
        let right = self
            .doc
            .as_ref()
            .map(|d| d.right.clone())
            .unwrap_or_default();
        self.set_draft(right);
        self.confirm = Confirm::None;
        self.status("Draft discarded; disk was not modified.");
    }
    pub fn stage(&mut self) {
        if self.guard() {
            self.request("stage", json!({}));
        }
    }
    pub fn unstage(&mut self) {
        if self.guard() {
            self.request("unstage", json!({}));
        }
    }
    pub fn resolve(&mut self) {
        let data = self.save_data();
        self.request("resolve", data);
    }
    pub fn delete_prompt(&mut self) {
        self.confirm = Confirm::Delete;
    }
    pub fn delete_now(&mut self) {
        let data = self.save_data();
        self.request("delete", data);
    }
    pub fn shortcut_label(&self, label: &str, action: &str) -> String {
        match self.shortcuts.iter().find(|item| item.action == action) {
            Some(item) => format!("{label}  {}", item.display_key),
            None => label.to_owned(),
        }
    }
    pub fn shortcut_key(&self, action: &str) -> String {
        self.shortcuts
            .iter()
            .find(|item| item.action == action)
            .map(|item| item.display_key.clone())
            .unwrap_or_default()
    }
    pub fn fetch(&mut self) {
        if self.repo.is_some() {
            self.network("fetch");
        }
    }
    fn network(&mut self, op: &str) {
        if self.guard() {
            self.request(op, json!({}));
        }
    }

    // ----- tags -----

    pub fn tag_prompt(&mut self) {
        if self.guard() && self.repo.is_some() {
            self.request("tag_prepare", json!({}));
        }
    }
    pub fn tag_choose(&mut self, level: &str) {
        let Some(TagInfo::Preview(t)) = &self.tag else {
            return;
        };
        let version = t.versions.get(level).cloned().unwrap_or_default();
        self.tag_choice = version;
        self.confirm = Confirm::TagGo;
    }
    pub fn tag_mode(&mut self, mode: &str) {
        let Some(TagInfo::Preview(t)) = &self.tag else {
            return;
        };
        let (head, remote, push_url) = (t.head.clone(), t.remote.clone(), t.push_url.clone());
        let version = self.tag_choice.clone();
        self.request(
            "tag_create",
            json!({"version": version, "head": head, "push": mode == "push", "remote": remote, "push_url": push_url}),
        );
    }
    pub fn tag_retry(&mut self) {
        let Some(TagInfo::Retry(t)) = &self.tag else {
            return;
        };
        self.request(
            "tag_push",
            json!({"version": t.version, "commit": t.commit, "remote": t.remote, "push_url": t.push_url}),
        );
    }

    // ----- staging -----

    pub fn selected_count(&self) -> usize {
        self.checked_paths().len() + self.partial.len()
    }
    pub fn hunk_action(&mut self, event: HunkEvent) {
        let Some(d) = self.doc.clone() else {
            return;
        };
        if self.busy || self.selecting || self.dirty() || event.revision != self.doc_revision {
            return;
        }
        if event.index >= d.hunks.len() {
            return;
        }
        if event.action == HunkAction::Restore {
            self.restore(event.index);
            return;
        }
        if event.action != HunkAction::Toggle {
            return;
        }
        let (Some(mut indices), Some(index_source)) =
            (d.staged_hunks.clone(), d.index_source.clone())
        else {
            self.status("Refresh or use the file checkbox for this staged change.");
            return;
        };
        if let Some(position) = indices.iter().position(|i| *i == event.index) {
            indices.remove(position);
        } else {
            indices.push(event.index);
        }
        self.request(
            "stage_hunks",
            json!({"selection": {"left": d.left, "right": d.right, "indices": indices}, "expected_index": index_source}),
        );
    }
    /// One checkbox per change block, offered only where staging exact blocks makes sense.
    pub fn hunk_controls(&self) -> Vec<HunkControl> {
        let Some(d) = &self.doc else {
            return Vec::new();
        };
        if d.conflict
            || d.staged
            || d.added
            || !d.exists
            || self.dirty()
            || d.staged_hunks.is_none()
            || self.whitespace != Whitespace::Exact
            || self.busy
            || self.selecting
        {
            return Vec::new();
        }
        let staged = d.staged_hunks.as_ref().unwrap();
        d.hunks
            .iter()
            .enumerate()
            .map(|(index, h)| HunkControl {
                index,
                old_start: h.old_start,
                new_start: h.start,
                checked: staged.contains(&index),
            })
            .collect()
    }
    pub fn checked_paths(&self) -> Vec<String> {
        self.included
            .iter()
            .filter(|(_, checked)| **checked)
            .map(|(path, _)| path.clone())
            .collect()
    }
    pub fn toggle_include(&mut self, path: &str) {
        if !self.guard() {
            return;
        }
        let checked = self.included.get(path).copied().unwrap_or(false);
        self.request("stage_paths", json!({"paths": [path], "checked": !checked}));
    }
    pub fn toggle_group(&mut self, paths: &[String]) {
        if !self.guard() || paths.is_empty() {
            return;
        }
        let all = paths
            .iter()
            .all(|path| self.included.get(path) == Some(&true));
        self.request("stage_paths", json!({"paths": paths, "checked": !all}));
    }
    pub fn collapse_group(&mut self, group: &str) {
        let folded = self.collapsed.get(group).copied().unwrap_or(false);
        self.collapsed.insert(group.to_owned(), !folded);
        self.sync_file_rows();
    }
    pub fn staging_toggle(&mut self) {
        if self.guard() {
            self.advanced = !self.advanced;
            if !self.advanced {
                self.set_tab(Tab::Work);
            }
        }
    }
    pub fn commit(&mut self) {
        if self.guard() {
            let message = self.commit.text.clone();
            self.request("commit", json!({"message": message}));
        }
    }
    pub fn commit_index(&mut self) {
        self.commit();
    }
    fn navigate(&mut self, direction: isize) {
        let Some(s) = self.repo.clone() else {
            return;
        };
        let filter = self.filter.text.to_lowercase();
        let files: Vec<String> = s
            .files
            .iter()
            .filter(|f| filter.is_empty() || f.path.to_lowercase().contains(&filter))
            .map(|f| f.path.clone())
            .collect();
        let path = if self.selecting {
            self.pending_path.clone()
        } else {
            self.doc
                .as_ref()
                .map(|d| d.path.clone())
                .unwrap_or_default()
        };
        let Some(index) = files.iter().position(|f| *f == path) else {
            return;
        };
        let next = index as isize + direction;
        if next >= 0 && (next as usize) < files.len() {
            let target = files[next as usize].clone();
            self.select(&target);
        }
    }
    pub fn previous_file(&mut self) {
        self.navigate(-1);
    }
    pub fn next_file(&mut self) {
        self.navigate(1);
    }
    fn restore(&mut self, number: usize) {
        let (left, draft) = match &self.doc {
            Some(d) => (d.left.clone(), self.draft.text.clone()),
            None => return,
        };
        self.request(
            "hunk",
            json!({"left": left, "content": draft, "number": number}),
        );
    }
    pub fn choose(&mut self, number: usize, choice: &str) {
        let draft = self.draft.text.clone();
        self.request(
            "choose",
            json!({"content": draft, "number": number, "choice": choice}),
        );
    }
    pub fn accept_file(&mut self, side: &str) {
        let Some(d) = self.doc.clone() else {
            return;
        };
        if self.merge_side_deleted(&d, side) {
            self.confirm = Confirm::Delete;
            return;
        }
        self.set_draft(if side == "ours" { d.ours } else { d.theirs });
        self.editor = true;
        self.status("Replaced the draft with the selected side. Review before marking resolved.");
    }

    // ----- audio -----

    fn audio_sync(&mut self, d: Option<&Document>) {
        let player = self.host.audio.status();
        if player.asset.is_empty() {
            return;
        }
        if let Some(audio) = d.and_then(|d| d.audio.as_ref()) {
            for preview in [&audio.left, &audio.right].into_iter().flatten() {
                if preview.asset == player.asset {
                    return;
                }
            }
        }
        self.audio_stop();
    }
    pub fn audio_stop(&mut self) {
        self.audio_status = self.host.audio.stop_and_report();
    }
    pub fn audio_toggle(&mut self, asset: &str) {
        match self.host.audio.toggle(asset) {
            Ok(status) => self.audio_status = status,
            Err(error) => self.failed(&error),
        }
    }
    pub fn audio_restart(&mut self, asset: &str) {
        match self.host.audio.restart(asset) {
            Ok(status) => self.audio_status = status,
            Err(error) => self.failed(&error),
        }
    }

    // ----- wiring -----

    pub fn wiring_clicked(&mut self, key: &str, image_asset: &str, canvas_key: Option<&str>) {
        let Some(canvas_key) = canvas_key else {
            self.wire_selection = None;
            return;
        };
        let sequence = self.wire_sequence + 1;
        self.wire_sequence = sequence;
        self.wire_selection = Some(WireSelection {
            key: key.to_owned(),
            asset: image_asset.to_owned(),
            id: canvas_key.split(':').next().unwrap_or_default().to_owned(),
            flash: sequence,
        });
    }
    fn wiring_end_flash(&mut self, sequence: u64) {
        if let Some(selected) = &mut self.wire_selection
            && selected.flash == sequence
        {
            selected.flash = 0;
        }
    }

    // ----- merge -----

    pub fn merge_markers(&self) -> bool {
        self.draft.text.lines().any(|line| {
            ["<<<<<<<", "|||||||", "=======", ">>>>>>>"]
                .iter()
                .any(|prefix| line.starts_with(prefix))
        })
    }
    pub fn merge_side_deleted(&self, d: &Document, side: &str) -> bool {
        self.repo
            .as_ref()
            .and_then(|s| s.files.iter().find(|f| f.path == d.path && f.conflict))
            .is_some_and(|f| {
                if side == "ours" {
                    f.index == "D"
                } else {
                    f.work == "D"
                }
            })
    }
    pub fn abort_merge_prompt(&mut self) {
        if self.guard() {
            self.confirm = Confirm::AbortMerge;
        }
    }
    pub fn abort_merge_now(&mut self) {
        if self.guard() {
            self.request("abort_merge", json!({}));
        }
    }

    // ----- AI settings -----

    pub fn acp_page_open(&mut self) {
        self.acp_page_open = true;
        self.acp_message.clear();
        self.projects_open = false;
        self.sync_pre_commit_repo_input();
        if !self.projects_loading {
            self.projects_loading = true;
            self.start_task(json!({"op":"projects"}), Continuation::ProjectsLoaded);
        }
    }
    pub fn acp_page_close(&mut self) {
        self.model_api_key.clear();
        self.acp_page_open = false;
    }
    fn sync_pre_commit_repo_input(&mut self) {
        let command = self
            .repo
            .as_ref()
            .and_then(|s| self.pre_commit_repo_commands.get(&s.root).cloned());
        self.pre_commit_repo_cmd_input
            .replace_text(command.unwrap_or_default());
    }
    fn apply_ai_settings(&mut self, result: &Value) {
        self.acp_agents = opt(&result["acp_agents"]).unwrap_or_default();
        self.selected_acp = text(result, "selected_acp");
        if result.get("direct_models").is_some() {
            self.direct_models = opt(&result["direct_models"]).unwrap_or_default();
            self.selected_model = text(result, "selected_model");
        }
        if let Some(pc) = result.get("pre_commit").filter(|v| v.is_object()) {
            self.pre_commit_enabled = flag(pc, "enabled");
            self.pre_commit_rust = flag(pc, "rust");
            self.pre_commit_go = flag(pc, "go");
            self.pre_commit_js = flag(pc, "js");
            self.pre_commit_repo_commands = opt(&pc["repo_commands"]).unwrap_or_default();
            self.sync_pre_commit_repo_input();
        }
    }
    fn save_pre_commit(&mut self, extra: Value) {
        if self.busy || self.projects_loading {
            return;
        }
        let mut data = json!({
            "op": "save_pre_commit_settings",
            "enabled": self.pre_commit_enabled,
            "rust": self.pre_commit_rust,
            "go": self.pre_commit_go,
            "js": self.pre_commit_js,
        });
        merge_extra(&mut data, extra);
        self.busy = true;
        self.sync_update_guard();
        self.acp_status("正在保存提交前检查配置…");
        self.start_task(data, Continuation::AcpSettingsSaved);
    }
    pub fn pre_commit_toggle(&mut self, field: &str) {
        let next = match field {
            "enabled" => !self.pre_commit_enabled,
            "rust" => !self.pre_commit_rust,
            "go" => !self.pre_commit_go,
            "js" => !self.pre_commit_js,
            _ => return,
        };
        match field {
            "enabled" => self.pre_commit_enabled = next,
            "rust" => self.pre_commit_rust = next,
            "go" => self.pre_commit_go = next,
            "js" => self.pre_commit_js = next,
            _ => {}
        }
        self.save_pre_commit(json!({ field: next }));
    }
    pub fn pre_commit_repo_cmd_change(&mut self, value: &str) {
        self.pre_commit_repo_cmd_input
            .replace_text(value.to_owned());
    }
    pub fn pre_commit_save_repo_cmd(&mut self) {
        let Some(root) = self.repo.as_ref().map(|s| s.root.clone()) else {
            return;
        };
        let command = self.pre_commit_repo_cmd_input.text.clone();
        self.save_pre_commit(json!({"repo_root": root, "repo_command": command}));
    }
    pub fn pre_commit_clear_repo_cmd(&mut self) {
        let Some(root) = self.repo.as_ref().map(|s| s.root.clone()) else {
            return;
        };
        self.pre_commit_repo_cmd_input.clear();
        self.save_pre_commit(json!({"repo_root": root, "repo_command": ""}));
    }
    pub fn acp_agent_command(agent: &AcpAgent) -> String {
        if !agent.command.is_empty() {
            agent.command.clone()
        } else {
            format!("{} acp", agent.path)
        }
    }
    pub fn acp_options(&self) -> Vec<PaletteItem> {
        let mut options: Vec<PaletteItem> = self
            .acp_agents
            .iter()
            .map(|agent| PaletteItem {
                value: format!("agent:{}", agent.name),
                label: format!("ACP · {}", agent.name),
                hint: String::new(),
            })
            .collect();
        options.extend(self.direct_models.iter().map(|model| PaletteItem {
            value: format!("model:{}", model.name),
            label: format!("模型 · {}", model.name),
            hint: String::new(),
        }));
        options.push(PaletteItem {
            value: "register".into(),
            label: "手动注册".into(),
            hint: String::new(),
        });
        options
    }
    pub fn acp_selection(&self) -> String {
        let selected = if !self.selected_model.is_empty() {
            format!("model:{}", self.selected_model)
        } else {
            format!("agent:{}", self.selected_acp)
        };
        if self
            .acp_options()
            .iter()
            .any(|option| option.value == selected)
        {
            selected
        } else {
            "register".to_owned()
        }
    }
    pub fn acp_dropdown_change(&mut self, value: &str) {
        self.acp_select_open = false;
        if value == "register" {
            self.acp_page_open();
            return;
        }
        if let Some(name) = value.strip_prefix("model:") {
            self.model_settings_request("select_model", json!({"name": name}));
            return;
        }
        if let Some(name) = value.strip_prefix("agent:") {
            self.acp_select_change(name);
        }
    }
    pub fn acp_select_open_changed(&mut self, open: bool) {
        self.acp_select_open = open;
    }
    fn acp_status(&mut self, message: impl Into<String>) {
        self.acp_message = message.into();
        let message = self.acp_message.clone();
        self.status(message);
    }
    fn acp_settings_saved(&mut self, result: Value) {
        if result["ok"] != json!(true) {
            self.acp_settings_failed(&text(&result, "message"));
            return;
        }
        self.busy = false;
        self.apply_ai_settings(&result);
        let cleared = self.acp_clear_new_fields;
        self.acp_status(if cleared {
            "已注册并设为当前 AI 提供方。"
        } else {
            "AI 配置已保存。"
        });
        if cleared {
            self.acp_new_name.clear();
            self.acp_new_command.clear();
            self.model_base_url.clear();
            self.model_id.clear();
            self.model_api_key.clear();
            self.acp_clear_new_fields = false;
        }
    }
    fn acp_settings_failed(&mut self, error: &str) {
        self.busy = false;
        self.acp_clear_new_fields = false;
        self.acp_status(format!("保存失败：{error}"));
    }
    fn save_acp_settings(&mut self, agents: Vec<AcpAgent>, selected: String, activate: bool) {
        if self.busy {
            return;
        }
        self.busy = true;
        self.sync_update_guard();
        self.acp_status("正在保存 ACP 配置…");
        self.start_task(
            json!({"op":"save_acp_settings", "acp_agents": agents, "selected_acp": selected, "activate_acp": activate}),
            Continuation::AcpSettingsSaved,
        );
    }
    pub fn acp_select_change(&mut self, value: &str) {
        let agents = self.acp_agents.clone();
        self.save_acp_settings(agents, value.to_owned(), true);
    }
    pub fn acp_new_name_change(&mut self, value: &str) {
        self.acp_new_name.replace_text(value.to_owned());
    }
    pub fn acp_new_command_change(&mut self, value: &str) {
        self.acp_new_command.replace_text(value.to_owned());
    }
    pub fn acp_add_agent(&mut self) {
        if self.busy || self.projects_loading {
            return;
        }
        let name = self.acp_new_name.text.trim().to_owned();
        let command = self.acp_new_command.text.trim().to_owned();
        if name.is_empty() || command.is_empty() {
            self.acp_status("请填写名称和命令字符串。");
            return;
        }
        let mut agents = self.acp_agents.clone();
        if agents.iter().any(|agent| agent.name == name) {
            self.acp_status(format!("名称 {name} 已存在，请使用其他名称。"));
            return;
        }
        agents.push(AcpAgent {
            name: name.clone(),
            path: String::new(),
            command,
        });
        self.acp_clear_new_fields = true;
        self.save_acp_settings(agents, name, true);
    }
    pub fn registration_type_change(&mut self, value: Registration) {
        self.registration_type = value;
        self.model_api_key.clear();
    }
    pub fn model_protocol_change(&mut self, value: Protocol) {
        self.model_protocol = value;
        self.model_protocol_open = false;
    }
    pub fn model_protocol_open_changed(&mut self, open: bool) {
        self.model_protocol_open = open;
    }
    pub fn model_base_url_change(&mut self, value: &str) {
        self.model_base_url.replace_text(value.to_owned());
    }
    pub fn model_id_change(&mut self, value: &str) {
        self.model_id.replace_text(value.to_owned());
    }
    pub fn model_api_key_change(&mut self, value: &str) {
        self.model_api_key.replace_text(value.to_owned());
    }
    fn model_settings_request(&mut self, op: &str, extra: Value) {
        if self.busy || self.projects_loading {
            return;
        }
        let mut data = json!({"op": op});
        merge_extra(&mut data, extra);
        self.busy = true;
        self.sync_update_guard();
        self.acp_status("正在保存模型配置…");
        self.start_task(data, Continuation::AcpSettingsSaved);
    }
    pub fn model_register(&mut self) {
        if self.busy || self.projects_loading {
            return;
        }
        let name = self.acp_new_name.text.trim().to_owned();
        let base = self.model_base_url.text.trim().to_owned();
        let model = self.model_id.text.trim().to_owned();
        if name.is_empty() || base.is_empty() || model.is_empty() {
            self.acp_status("请填写名称、Base URL 和模型名。");
            return;
        }
        self.acp_clear_new_fields = true;
        self.model_settings_request(
            "register_model",
            json!({"model": {
                "protocol": self.model_protocol, "name": name, "base_url": base, "model": model,
                "api_key": self.model_api_key.text, "max_tokens": 4096,
            }}),
        );
    }
    pub fn model_choose(&mut self, name: &str) {
        self.model_settings_request("select_model", json!({"name": name}));
    }
    pub fn model_remove(&mut self, name: &str) {
        self.model_settings_request("remove_model", json!({"name": name}));
    }
    pub fn model_edit(&mut self, name: &str) {
        if let Some(model) = self.direct_models.iter().find(|m| m.name == name) {
            self.registration_type = Registration::Model;
            self.acp_new_name.replace_text(model.name.clone());
            self.model_protocol = model.protocol;
            self.model_base_url.replace_text(model.base_url.clone());
            self.model_id.replace_text(model.model.clone());
            self.model_api_key.clear();
            self.acp_status("编辑后点注册 / 更新。API Key 留空保留已有密钥。");
        }
    }
    pub fn acp_remove_agent(&mut self, name: &str) {
        if self.acp_agents.len() < 2 {
            self.acp_status("至少保留一个 ACP 代理。");
            return;
        }
        let remaining: Vec<AcpAgent> = self
            .acp_agents
            .iter()
            .filter(|agent| agent.name != name)
            .cloned()
            .collect();
        let selected = if self.selected_acp == name {
            remaining[0].name.clone()
        } else {
            self.selected_acp.clone()
        };
        self.save_acp_settings(remaining, selected, false);
    }

    // ----- history -----

    fn history_request(&mut self, op: &str, extra: Value) {
        self.audio_stop();
        if self.busy || self.selecting {
            return;
        }
        let Some(root) = self.repo.as_ref().map(|s| s.root.clone()) else {
            return;
        };
        self.watch_invalidate();
        let mut data = json!({"op": op, "root": root});
        merge_extra(&mut data, extra);
        self.busy = true;
        self.sync_update_guard();
        self.status("Loading Git history…");
        self.start_task(data, Continuation::HistoryLoaded);
    }
    fn history_failed(&mut self, error: &str) {
        self.busy = false;
        self.status(error.to_owned());
    }
    pub fn history_toggle(&mut self) {
        if !self.guard() || self.repo.is_none() {
            return;
        }
        if self.tree_mode {
            self.tree_close();
        }
        self.watch_invalidate();
        self.audio_stop();
        self.log_mode = !self.log_mode;
        if self.log_mode {
            self.history_request("history", json!({"skip": 0}));
        }
    }
    pub fn history_more(&mut self) {
        let skip = self.history_commits.len();
        self.history_request("history", json!({"skip": skip}));
    }
    pub fn history_select(&mut self, id: &str) {
        if self.busy {
            return;
        }
        self.history_selected = id.to_owned();
        self.history_details = None;
        self.history_doc = None;
        self.history_file.clear();
        self.history_request("history_commit", json!({"commit_id": id}));
    }
    fn history_loaded(&mut self, result: Value) {
        self.busy = false;
        if result["ok"] != json!(true) {
            self.status(text(&result, "message"));
            return;
        }
        let Some(s) = self.repo.clone() else {
            return;
        };
        if !self.log_mode || text(&result, "history_root") != s.root {
            return;
        }
        let history_id = text(&result, "history_id");
        match text(&result, "history_op").as_str() {
            "history" => {
                let skip = result["history_skip"].as_u64().unwrap_or(0);
                let page: alloy::history::HistoryPage = opt(&result["history"]).unwrap_or_default();
                let mut commits = if skip == 0 {
                    Vec::new()
                } else {
                    self.history_commits.clone()
                };
                commits.extend(page.commits);
                self.history_more = page.has_more;
                self.status(format!("{} local commits loaded", commits.len()));
                let first = commits.first().map(|c| c.id.clone());
                self.history_commits = commits;
                if skip == 0 {
                    self.history_details = None;
                    self.history_doc = None;
                    self.history_file.clear();
                    self.history_selected.clear();
                    if let Some(first) = first {
                        self.history_select(&first);
                    }
                }
            }
            "history_commit" if history_id == self.history_selected => {
                if let Some(details) = opt::<Details>(&result["details"]) {
                    self.status(format!(
                        "Commit {} · {} changed files",
                        short_id(&details.commit.id),
                        details.files.len()
                    ));
                    self.history_details = Some(details);
                }
            }
            _ if history_id == self.history_selected => {
                if let Some(mut document) = opt::<Document>(&result["document"]) {
                    self.prepare_images(&mut document);
                    let path = document.path.clone();
                    self.status(format!("Historical diff: {path}"));
                    self.history_doc = Some(document);
                }
            }
            _ => {}
        }
    }
    pub fn history_file_select(&mut self, path: &str) {
        if !self.busy {
            self.history_file = path.to_owned();
        }
    }
    pub fn history_file_pointer(&mut self, path: &str, click_count: u32) {
        self.history_file_select(path);
        if click_count >= 2 {
            self.history_show_diff(path);
        }
    }
    pub fn history_show_diff(&mut self, path: &str) {
        if path.is_empty() || self.history_details.is_none() {
            return;
        }
        let id = self.history_selected.clone();
        self.history_request("history_diff", json!({"commit_id": id, "path": path}));
    }
    pub fn history_diff_selected(&mut self) {
        let path = self.history_file.clone();
        self.history_show_diff(&path);
    }
    pub fn history_close_diff(&mut self) {
        if !self.busy {
            self.audio_stop();
            self.history_doc = None;
        }
    }

    // ----- tree -----

    fn tree_reset(&mut self) {
        self.tree_epoch += 1;
        self.tree_folders.clear();
        self.tree_preview_id += 1;
        self.tree_file.clear();
        self.tree_document = None;
        self.tree_preview_error.clear();
    }
    fn tree_close(&mut self) {
        if self.tree_mode {
            self.audio_stop();
        }
        self.tree_mode = false;
        self.tree_reset();
    }
    fn tree_reload(&mut self) {
        let path = self.tree_file.clone();
        self.tree_reset();
        self.tree_request("");
        if !path.is_empty() {
            self.tree_open_file(&path);
        }
    }
    pub fn tree_toggle(&mut self) {
        if self.tree_mode {
            self.tree_close();
            return;
        }
        if self.busy || self.selecting || self.repo.is_none() {
            return;
        }
        self.audio_stop();
        self.log_mode = false;
        self.tree_mode = true;
        self.tree_reload();
    }
    fn tree_request(&mut self, path: &str) {
        self.tree_folders.insert(
            path.to_owned(),
            TreeFolder {
                open: true,
                loading: true,
                entries: Vec::new(),
                error: String::new(),
            },
        );
        let epoch = self.tree_epoch;
        let root = self
            .repo
            .as_ref()
            .map(|s| s.root.clone())
            .unwrap_or_default();
        self.start_task(
            json!({"op":"tree", "root": root, "path": path}),
            Continuation::TreeLoaded {
                epoch,
                path: path.to_owned(),
            },
        );
    }
    fn tree_finish(&mut self, epoch: u64, path: &str, entries: Vec<TreeEntry>, error: String) {
        if !self.tree_mode || epoch != self.tree_epoch {
            return;
        }
        if let Some(folder) = self.tree_folders.get_mut(path) {
            folder.loading = false;
            folder.entries = entries;
            folder.error = error;
        }
    }
    pub fn tree_expand(&mut self, path: &str) {
        if !self.tree_mode || path.is_empty() {
            return;
        }
        match self.tree_folders.get(path) {
            None => self.tree_request(path),
            Some(folder) if !folder.open && !folder.error.is_empty() => self.tree_request(path),
            Some(folder) => {
                let open = !folder.open;
                self.tree_folders.get_mut(path).unwrap().open = open;
            }
        }
    }
    pub fn tree_open_file(&mut self, path: &str) {
        if !self.tree_mode || path.is_empty() {
            return;
        }
        let id = self.tree_preview_id + 1;
        self.audio_stop();
        self.tree_preview_id = id;
        self.tree_file = path.to_owned();
        self.tree_document = None;
        self.tree_preview_error.clear();
        let root = self
            .repo
            .as_ref()
            .map(|s| s.root.clone())
            .unwrap_or_default();
        self.start_task(
            json!({"op":"tree_preview", "root": root, "path": path}),
            Continuation::TreePreviewLoaded { id },
        );
    }
    fn tree_preview_loaded(&mut self, id: u64, result: Value) {
        if id == self.tree_preview_id
            && let Some(mut document) = opt::<Document>(&result["document"])
        {
            self.prepare_images(&mut document);
            self.tree_document = Some(document);
        }
    }
    fn tree_preview_failed(&mut self, id: u64, error: String) {
        if id == self.tree_preview_id {
            self.tree_preview_error = error;
        }
    }
    pub fn tree_open_external(&mut self, path: &str) {
        self.file_action(path, "open-file");
    }
    /// Children of a folder in reverse order, so popping the stack walks them in order.
    fn tree_children(&self, folder: Option<&TreeFolder>, path: &str, depth: usize) -> Vec<TreeRow> {
        let Some(folder) = folder else {
            return Vec::new();
        };
        if folder.loading || !folder.error.is_empty() || folder.entries.is_empty() {
            let label = if folder.loading {
                "Loading…".to_owned()
            } else if !folder.error.is_empty() {
                folder.error.clone()
            } else {
                "Empty folder".to_owned()
            };
            return vec![TreeRow {
                key: format!("tree-message-{path}"),
                kind: "message".into(),
                name: label,
                path: String::new(),
                depth,
                open: false,
            }];
        }
        let mut children = Vec::new();
        let mut index = folder.entries.len();
        while index > 0 {
            index -= 1;
            let entry = &folder.entries[index];
            let key = if !entry.path.is_empty() {
                format!("tree-entry-{}", entry.path)
            } else {
                format!("tree-unavailable-{path}/{index}")
            };
            children.push(TreeRow {
                key,
                kind: entry.kind.clone(),
                name: entry.name.clone(),
                path: entry.path.clone(),
                depth,
                open: false,
            });
        }
        children
    }
    pub fn tree_rows(&self) -> Vec<TreeRow> {
        if !self.tree_folders.contains_key("") {
            return Vec::new();
        }
        let mut items = Vec::new();
        let mut stack = self.tree_children(self.tree_folders.get(""), "", 0);
        while let Some(mut entry) = stack.pop() {
            entry.open = entry.kind == "folder"
                && !entry.path.is_empty()
                && self
                    .tree_folders
                    .get(&entry.path)
                    .is_some_and(|folder| folder.open);
            items.push(entry.clone());
            if entry.open {
                let children = self.tree_children(
                    self.tree_folders.get(&entry.path),
                    &entry.path,
                    entry.depth + 1,
                );
                stack.extend(children);
            }
        }
        items
    }

    // ----- keep-awake -----

    pub fn awake_update(&mut self, result: alloy::awake::Status) {
        self.awake_enabled = result.enabled;
        self.awake_active = result.active;
        self.awake_agents = result.agents;
        self.awake_error = result.error.clone();
        let mut detail = if !result.enabled {
            "防休眠已关闭；勾选后在 Agent 工作时保持系统唤醒。"
        } else if result.active {
            "正在保持系统和屏幕唤醒，防止闲置熄屏后自动锁屏；仍可手动锁屏。"
        } else {
            "防休眠已启用，等待 Agent 开始工作。"
        }
        .to_owned();
        if !result.error.is_empty() {
            detail.push_str(" 检测异常：");
            detail.push_str(&result.error);
        }
        self.awake_detail = detail;
    }
    pub fn awake_toggle(&mut self) {
        match self.host.awake_set_enabled(!self.awake_enabled) {
            Ok(status) => {
                self.awake_update(status);
                if self.awake_enabled {
                    self.awake_open = true;
                }
            }
            Err(error) => self.status(format!("保持唤醒：{error}")),
        }
    }
    pub fn awake_open_changed(&mut self, open: bool) {
        self.awake_open = open;
    }

    // ----- sidebar rows -----

    pub fn virtualize_files(&self) -> bool {
        self.repo.as_ref().is_some_and(|s| s.files.len() > 40)
    }
    fn sync_file_rows(&mut self) {
        let Some(s) = self.repo.clone() else {
            self.large_file_rows.clear();
            return;
        };
        if !self.virtualize_files() {
            self.large_file_rows.clear();
            return;
        }
        let partial: BTreeSet<String> = self.partial.keys().cloned().collect();
        self.large_file_rows = host::file_rows(
            &s.files,
            &self.included,
            &partial,
            &self.collapsed,
            &self.filter.text,
        );
    }
    pub fn toggle_visible_group(&mut self, group: &str) {
        let Some(s) = self.repo.clone() else {
            return;
        };
        let paths = host::group_paths(&s.files, group, &self.filter.text);
        self.toggle_group(&paths);
    }

    // ----- actions by id -----

    pub fn run_action(&mut self, action: &str) {
        match action {
            "alloy.quit" => self.close_now(),
            "alloy.close_tab" => self.close_active(),
            "alloy.next_tab" => self.next_tab(),
            "alloy.previous_tab" => self.previous_tab(),
            "alloy.recent" => self.recent_files(),
            "alloy.find_file" => self.find_file(),
            "alloy.save" => self.save(),
            "alloy.open" => self.browse(),
            "alloy.refresh" => self.refresh(),
            "alloy.ai_commit" => self.ai_commit(),
            "alloy.ai_commit_push" => self.ai_commit_push(),
            "alloy.ai_commit_tag" => self.ai_commit_tag(),
            "alloy.commit_focus" => self.focus_commit(),
            "alloy.commit" => self.commit_shortcut(),
            "alloy.push_prompt" => self.push_prompt(),
            "alloy.pull_prompt" => self.pull_prompt(),
            "alloy.fetch" => self.fetch(),
            "alloy.tag" => self.tag_prompt(),
            "alloy.vcs" => self.vcs_actions(),
            "alloy.files_focus" => self.focus_files(),
            "alloy.sidebar" => self.toggle_sidebar(),
            "alloy.hide_sidebar" => self.hide_sidebar(),
            "alloy.escape" => self.escape_action(),
            "alloy.edit" => self.edit_focus(),
            "alloy.diff" => self.focus_diff(),
            "alloy.diff_settings" => self.diff_settings(),
            "alloy.actions" => self.find_action(),
            "alloy.next_file" => self.next_file(),
            "alloy.previous_file" => self.previous_file(),
            _ => {}
        }
    }

    /// The key chord a shortcut is bound to, with Rune's modifier names.
    pub fn shortcuts(&self) -> &[Shortcut] {
        &self.shortcuts
    }
}

/// A press on a hunk's checkbox or restore button, tagged with the document it was drawn for.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct HunkEvent {
    pub index: usize,
    pub action: HunkAction,
    pub revision: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HunkAction {
    Toggle,
    Restore,
}

pub fn file_name(path: &str) -> &str {
    path.rsplit('/').next().unwrap_or(path)
}

pub fn short_id(id: &str) -> &str {
    &id[..id.len().min(8)]
}

/// One queued background operation: the JSON request and where its result goes.
#[derive(Clone, Debug)]
pub struct Task {
    pub data: Value,
    pub cont: Continuation,
}
