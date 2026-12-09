//! The Rune front end: a toolkit-free state machine (`model`), host services (`host`), and
//! the views and window shell that render it.
//!
//! `Ui` wraps [`AppState`] with the things only a live window has: the waker, the result inbox,
//! the image cache and the heartbeat clock. Handlers mutate the model and queue tasks; `poll`
//! hands queued tasks to worker threads and feeds results back.
mod content;
mod history;
pub mod host;
pub mod model;
mod projects;
mod root;
mod settings;
mod sidebar;
mod theme;
mod tree;
mod widgets;

pub use model::AppState;

use std::collections::HashMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::Duration;

use model::{Confirm, Message};
use rune::image::{Image, ImageCache};
use rune::{
    App, AppHandle, AppSpec, Chrome, CloseResponse, Cx, El, Key, KeyEvent, MenuItem, QuitResponse,
    Tx, Waker,
};

use super::Launch;

static LAUNCH: OnceLock<Launch> = OnceLock::new();
static APP_HANDLE: OnceLock<AppHandle<Ui>> = OnceLock::new();

/// The 750 ms heartbeat of the worktree watcher and keep-awake status.
const TICK: Duration = Duration::from_millis(750);

pub struct Ui {
    pub state: AppState,
    pub waker: Option<Waker>,
    pub inbox: Arc<Mutex<Vec<Message>>>,
    /// Decoded preview images by asset key, filled as documents load.
    pub images: Arc<Mutex<HashMap<String, Image>>>,
    pub image_cache: Option<Arc<ImageCache>>,
    /// The open document's diff and what it was built from.
    pub diff: rune_kit::diff::DiffState,
    diff_key: Option<content::DiffKey>,
    /// The diff of a file in a selected historical commit.
    pub history_diff: rune_kit::diff::DiffState,
    history_diff_key: Option<history::HistoryDiffKey>,
    last_tick: Option<f64>,
    flash_armed: Option<u64>,
    /// The focus requests already honoured, so each counter change focuses exactly once.
    focused: FocusSeen,
    /// Last theme reflected in the native `View → Theme` submenu checkmarks.
    last_theme_menu: String,
}

#[derive(Clone, Copy)]
struct FocusSeen {
    commit: u64,
    filter: u64,
    editor: u64,
    diff: u64,
}

impl FocusSeen {
    fn new(state: &AppState) -> Self {
        Self {
            commit: state.focus_commit_id,
            filter: state.focus_filter_id,
            editor: state.focus_editor_id,
            diff: state.focus_diff_id,
        }
    }
}

impl std::ops::Deref for Ui {
    type Target = AppState;
    fn deref(&self) -> &AppState {
        &self.state
    }
}

impl std::ops::DerefMut for Ui {
    fn deref_mut(&mut self) -> &mut AppState {
        &mut self.state
    }
}

impl Ui {
    pub fn try_new(launch: &Launch) -> Result<Self, String> {
        let mut state = AppState::new(host::Host::new(&launch.initial, launch.fixture.clone())?);
        state.init();
        let focused = FocusSeen::new(&state);
        Ok(Ui {
            state,
            waker: None,
            inbox: Arc::new(Mutex::new(Vec::new())),
            images: Arc::new(Mutex::new(HashMap::new())),
            image_cache: None,
            diff: rune_kit::diff::DiffState::default(),
            diff_key: None,
            history_diff: rune_kit::diff::DiffState::default(),
            history_diff_key: None,
            last_tick: None,
            flash_armed: None,
            focused,
            last_theme_menu: String::new(),
        })
    }

    /// A headless state for checks and tests: no window, tasks run inline via `pump`.
    pub fn headless(initial: &str, fixture: Option<serde_json::Value>) -> Result<Self, String> {
        Self::try_new(&Launch {
            check: true,
            initial: initial.to_owned(),
            fixture,
        })
    }

    pub fn image(&self, asset: &str) -> Option<Image> {
        self.images.lock().ok()?.get(asset).cloned()
    }

    /// Rebuilds the open document's diff when the document, the draft or a viewer setting
    /// changed since the last build. Returns whether it did.
    pub fn sync_diff(&mut self) -> bool {
        let key = content::diff_key(self);
        let history_key = history::diff_key(self);
        if key == self.diff_key && history_key == self.history_diff_key {
            return false;
        }
        if key != self.diff_key {
            self.diff_key = key;
            self.diff = content::build_diff(self);
        }
        if history_key != self.history_diff_key {
            self.history_diff_key = history_key;
            self.history_diff = history::build_diff(self);
        }
        true
    }
}

fn init() -> Ui {
    let launch = LAUNCH.get().expect("launch arguments");
    Ui::try_new(launch).unwrap_or_else(|error| {
        eprintln!("Alloy: {error}");
        std::process::exit(1);
    })
}

fn setup(ui: &mut Ui, waker: Waker) {
    let cache = Arc::new(ImageCache::new(waker.clone()));
    let images = ui.images.clone();
    let loader_cache = cache.clone();
    ui.host.set_image_loader(Arc::new(move |asset: &str| {
        let (_, bytes) = alloy::preview::load_asset(asset)?;
        let image = loader_cache.load(bytes);
        images
            .lock()
            .map_err(|e| e.to_string())?
            .insert(asset.to_owned(), image);
        Ok(())
    }));
    ui.image_cache = Some(cache);
    ui.waker = Some(waker);
}

fn poll(ui: &mut Ui, t: f64, tx: &mut Tx) -> bool {
    let mut changed = false;
    let mut inbox = std::mem::take(&mut *ui.inbox.lock().unwrap_or_else(|e| e.into_inner()));
    for message in inbox.drain(..) {
        ui.state.deliver(message);
        changed = true;
    }
    if std::mem::take(&mut ui.state.close_requested) {
        tx.close_window();
    }
    focus_requests(ui, tx);
    if ui.sync_diff() {
        changed = true;
    }
    for task in ui.state.take_tasks() {
        let parts = ui.host.spawn_parts();
        let sink = ui.inbox.clone();
        let waker = ui.waker.clone();
        let cont = task.cont.clone();
        let work = move || {
            let result = parts.run(task.data);
            if let Ok(mut sink) = sink.lock() {
                sink.push(Message::TaskDone { cont, result });
            }
            if let Some(waker) = waker {
                waker();
            }
        };
        match rune::task::spawn("alloy git", work) {
            Ok(()) => {}
            Err(error) => {
                ui.state.deliver(Message::TaskDone {
                    cont: task.cont,
                    result: Err(error.to_string()),
                });
                changed = true;
            }
        }
    }
    if ui
        .last_tick
        .is_none_or(|last| t - last >= TICK.as_secs_f64())
    {
        ui.last_tick = Some(t);
        ui.state.deliver(Message::Tick);
        changed = true;
    }
    if ui.last_theme_menu != ui.state.theme
        && let Some(handle) = APP_HANDLE.get()
    {
        ui.last_theme_menu = ui.state.theme.clone();
        let _ = handle.set_menu(menu_items(&ui.last_theme_menu));
    }
    tx.wake_after(TICK);
    if let Some(selected) = &ui.state.wire_selection
        && selected.flash > 0
        && ui.flash_armed != Some(selected.flash)
    {
        ui.flash_armed = Some(selected.flash);
        let sink = ui.inbox.clone();
        let waker = ui.waker.clone();
        let sequence = selected.flash;
        let _ =
            rune::task::spawn_after("alloy wire flash", Duration::from_millis(420), move || {
                if let Ok(mut sink) = sink.lock() {
                    sink.push(Message::WireFlashEnded(sequence));
                }
                if let Some(waker) = waker {
                    waker();
                }
            });
    }
    changed
}

/// Moves keyboard focus where a handler asked for it.
fn focus_requests(ui: &mut Ui, tx: &mut Tx) {
    let mut seen = ui.focused;
    if seen.commit != ui.state.focus_commit_id {
        seen.commit = ui.state.focus_commit_id;
        tx.focus("commit-message", true);
    }
    if seen.filter != ui.state.focus_filter_id {
        seen.filter = ui.state.focus_filter_id;
        tx.focus("filter-files", true);
    }
    if seen.editor != ui.state.focus_editor_id {
        seen.editor = ui.state.focus_editor_id;
        tx.focus("editor", true);
    }
    if seen.diff != ui.state.focus_diff_id {
        seen.diff = ui.state.focus_diff_id;
        tx.focus("active-diff", false);
    }
    ui.focused = seen;
}

/// The chord a key event spells, in the shortcuts table's spelling (`cmd-shift-]`).
fn chord(ev: &KeyEvent) -> Option<String> {
    let mods = ev.mods;
    let mut parts: Vec<&str> = Vec::new();
    if mods.ctrl {
        parts.push("ctrl");
    }
    if mods.cmd {
        parts.push("cmd");
    }
    if mods.alt {
        parts.push("alt");
    }
    if mods.shift {
        parts.push("shift");
    }
    let key = match &ev.key {
        Key::Command(c) => {
            if !mods.cmd {
                return None;
            }
            if !parts.contains(&"cmd") {
                parts.push("cmd");
            }
            c.to_string()
        }
        Key::Enter => "enter".into(),
        Key::Escape => "escape".into(),
        Key::Tab => "tab".into(),
        Key::Left => "left".into(),
        Key::Right => "right".into(),
        Key::Up => "up".into(),
        Key::Down => "down".into(),
        Key::Function(n) => {
            return (!mods.cmd && !mods.alt && !mods.ctrl && !mods.shift).then(|| format!("f{n}"));
        }
        _ => return None,
    };
    if parts.is_empty() && key != "escape" {
        return None;
    }
    Some(if parts.is_empty() {
        key
    } else {
        format!("{}-{key}", parts.join("-"))
    })
}

fn on_key(ui: &mut Ui, ev: &KeyEvent, _tx: &mut Tx) -> bool {
    let Some(chord) = chord(ev) else {
        return false;
    };
    let action = ui
        .shortcuts()
        .iter()
        .find(|shortcut| shortcut.key == chord)
        .map(|shortcut| shortcut.action);
    match action {
        Some(action) => {
            ui.run_action(action);
            true
        }
        None => false,
    }
}

fn close_request(ui: &mut Ui, _tx: &mut Tx) -> CloseResponse {
    if ui.state.close_forced {
        return CloseResponse::Close;
    }
    if ui.dirty() || ui.busy {
        ui.confirm = Confirm::Close;
        return CloseResponse::Defer;
    }
    CloseResponse::Close
}

fn quit_request(ui: &mut Ui, _tx: &mut Tx) -> QuitResponse {
    if ui.state.close_forced {
        return QuitResponse::Quit;
    }
    if ui.dirty() || ui.busy {
        ui.confirm = Confirm::Close;
        return QuitResponse::Defer;
    }
    QuitResponse::Quit
}

fn menu_items(active_theme: &str) -> Vec<MenuItem<Ui>> {
    let item_for = |preset: &theme::ThemePreset| {
        let id = preset.id;
        MenuItem::with_action(preset.label, move |ui: &mut Ui, _| ui.theme_change(id))
            .id(format!("theme-{id}"))
            .checked(active_theme == id)
    };
    let auto_items: Vec<MenuItem<Ui>> = theme::PRESETS
        .iter()
        .filter(|p| p.group == theme::ThemeGroup::Auto)
        .map(item_for)
        .collect();
    let light_items: Vec<MenuItem<Ui>> = theme::PRESETS
        .iter()
        .filter(|p| p.group == theme::ThemeGroup::Light)
        .map(item_for)
        .collect();
    let dark_items: Vec<MenuItem<Ui>> = theme::PRESETS
        .iter()
        .filter(|p| p.group == theme::ThemeGroup::Dark)
        .map(item_for)
        .collect();
    let mut theme_menu = auto_items;
    theme_menu.push(MenuItem::separator());
    theme_menu.push(MenuItem::submenu("浅色 (Light)", light_items).id("theme-light-group"));
    theme_menu.push(MenuItem::submenu("深色 (Dark)", dark_items).id("theme-dark-group"));
    vec![
        // Standard macOS Settings… (⌘,) in the Alloy app menu.
        MenuItem::new("Settings…", |ui: &mut Ui, _| ui.acp_page_open())
            .id("settings")
            .key_equivalent("cmd+comma".parse().expect("valid shortcut")),
        // Claims ⌘W for the current file; the standard Close item yields its equivalent.
        // Quit Alloy (⌘Q) comes from `standard_menus()` and is guarded by `on_quit_request`;
        // "检查更新…" is installed and validated natively by `updater::start()`.
        MenuItem::new("Close File", |ui: &mut Ui, _| ui.close_active())
            .id("close-file")
            .menu("View")
            .key_equivalent("cmd+w".parse().expect("valid shortcut")),
        MenuItem::submenu("Theme", theme_menu)
            .id("theme-menu")
            .menu("View"),
    ]
}

fn view(ui: &Ui, cx: &mut Cx<Ui>) -> El {
    let kit = theme::kit(&ui.theme, cx.system_dark());
    let mut layer = Vec::new();
    let body = root::view(ui, &kit, &mut layer);
    rune_kit::root(body, layer)
}

pub fn launch(launch: Launch) -> Result<(), String> {
    let run_check = launch.check;
    let _ = LAUNCH.set(launch);
    if run_check {
        return check();
    }
    rune::prewarm_gpu();
    rune::set_app_id("com.mnhkahn.alloy");
    let spec = AppSpec::<Ui> {
        min_size: Some((1200.0, 780.0)),
        setup: Some(setup),
        poll: Some(poll),
        on_key: Some(on_key),
        ..AppSpec::new("Alloy", (1440.0, 900.0), init, view)
    };
    let initial_theme = alloy::preferences::store_path()
        .and_then(|path| alloy::preferences::Preferences::read(&path))
        .map(|prefs| theme::normalize(&prefs.theme))
        .unwrap_or(theme::DEFAULT_THEME);
    let app = menu_items(initial_theme)
        .into_iter()
        .fold(App::new(spec), App::menu_item);
    let _ = APP_HANDLE.set(app.handle());
    app.chrome(Chrome {
        full_size_content: false,
        traffic_lights: None,
        drag_regions: false,
    })
    .standard_menus()
    .on_close_request(close_request)
    .on_quit_request(quit_request)
    .on_ready(|_| {
        crate::app_icon::install();
        crate::updater::start();
    })
    .run();
    Ok(())
}

/// `--check`: the same state machine and views without a window. The fixture (or the remembered
/// repository) is loaded, every queued task runs inline, and a few frames are laid out.
fn check() -> Result<(), String> {
    let launch = LAUNCH.get().expect("launch arguments");
    let mut ui = Ui::try_new(launch)?;
    ui.pump();
    let mut runtime = rune::Runtime::new(ui, view, (1440.0, 900.0), rune::Env::new(true, 1.0));
    runtime.frame(0.0);
    runtime.frame(1.0);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn render_fixture(fixture: serde_json::Value) {
        for dark in [true, false] {
            let mut ui = Ui::headless("", Some(fixture.clone())).unwrap();
            ui.pump();
            ui.sync_diff();
            let mut runtime =
                rune::Runtime::new(ui, view, (1440.0, 900.0), rune::Env::new(dark, 1.0));
            runtime.frame(0.0);
            runtime.frame(1.0);
        }
    }

    #[test]
    fn renders_sensitive_commit_confirmation_and_error() {
        let dir = tempfile::tempdir().unwrap();
        alloy::git::run(dir.path(), &["init", "-b", "main"], None).unwrap();
        let repo = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        std::fs::create_dir(dir.path().join("assets")).unwrap();
        std::fs::write(
            dir.path().join("assets/code-signing-cert.pem"),
            "public certificate",
        )
        .unwrap();
        repo.stage("assets/code-signing-cert.pem").unwrap();
        render_fixture(json!({
            "ok": false,
            "message": "AI commit blocked: sensitive filenames require your confirmation.",
            "snapshot": repo.snapshot().unwrap(),
            "document": repo.document("assets/code-signing-cert.pem", false).unwrap(),
            "sensitive_review": {
                "files": ["assets/code-signing-cert.pem"],
                "tree": "reviewed-tree",
                "root": repo.root.to_string_lossy()
            }
        }));
    }

    #[test]
    fn renders_image_versions() {
        let dir = tempfile::tempdir().unwrap();
        alloy::git::run(dir.path(), &["init", "-b", "main"], None).unwrap();
        image::DynamicImage::new_rgb8(64, 32)
            .save(dir.path().join("image.png"))
            .unwrap();
        std::fs::write(
            dir.path().join("image.svg"),
            r#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 64 32"><rect width="64" height="32" fill="red"/></svg>"#,
        )
        .unwrap();
        let repo = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        let snapshot = repo.snapshot().unwrap();
        let overview = alloy::projects::Overview::from_snapshot(&snapshot);
        for path in ["image.png", "image.svg"] {
            let mut doc = repo.document(path, false).unwrap();
            for single in [true, false] {
                doc.added = single;
                if !single {
                    doc.images.as_mut().unwrap().left = doc.images.as_ref().unwrap().right.clone();
                }
                render_fixture(json!({
                    "ok": true,
                    "message": "Test",
                    "snapshot": snapshot,
                    "overview": overview,
                    "document": doc
                }));
            }
        }
    }

    #[test]
    fn renders_real_document_states() {
        let dir = tempfile::tempdir().unwrap();
        alloy::git::run(dir.path(), &["init", "-b", "main"], None).unwrap();
        std::fs::write(dir.path().join("demo.rs"), "fn main() {}\n").unwrap();
        let repo = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        let snapshot = repo.snapshot().unwrap();
        let overview = alloy::projects::Overview::from_snapshot(&snapshot);
        let mut doc = repo.document("demo.rs", false).unwrap();
        for mode in 0..5 {
            if mode == 1 {
                doc.conflict = true;
                doc.ours = "ours\n".into();
                doc.theirs = "theirs\n".into();
                doc.right = "<<<<<<< HEAD\nours\n=======\ntheirs\n>>>>>>> other\n".into();
            }
            if mode == 2 {
                doc.conflict = false;
                doc.staged = true;
                doc.editable = false;
            }
            if mode == 3 {
                doc.note = "Binary file".into();
            }
            if mode == 4 {
                doc.note.clear();
                doc.staged = false;
                doc.added = false;
                doc.editable = true;
                doc.left = "one\nkeep\nthree\n".into();
                doc.right = "ONE\nkeep\nTHREE\n".into();
                doc.hunks = alloy::git::hunks(&doc.left, &doc.right);
            }
            render_fixture(json!({
                "ok": true,
                "message": "Test",
                "snapshot": snapshot,
                "overview": overview,
                "document": doc
            }));
        }
    }

    #[test]
    fn renders_settings_history_tree_and_palette() {
        let dir = tempfile::tempdir().unwrap();
        alloy::git::run(dir.path(), &["init", "-b", "main"], None).unwrap();
        std::fs::write(dir.path().join("demo.rs"), "fn main() {}\n").unwrap();
        let repo = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        let snapshot = repo.snapshot().unwrap();
        let overview = alloy::projects::Overview::from_snapshot(&snapshot);
        let doc = repo.document("demo.rs", false).unwrap();
        let fixture = json!({
            "ok": true,
            "message": "Test",
            "snapshot": snapshot,
            "overview": overview,
            "document": doc
        });
        let mut ui = Ui::headless("", Some(fixture)).unwrap();
        ui.pump();
        ui.sync_diff();
        let mut runtime = rune::Runtime::new(ui, view, (1440.0, 900.0), rune::Env::new(true, 1.0));
        runtime.frame(0.0);

        runtime.state.acp_page_open();
        runtime.state.pump();
        runtime.frame(1.0);

        runtime.state.acp_page_close();
        runtime.state.tree_toggle();
        runtime.state.pump();
        runtime.frame(2.0);

        runtime.state.tree_toggle();
        runtime.state.history_toggle();
        runtime.state.pump();
        runtime.frame(3.0);

        runtime.state.find_action();
        runtime.frame(4.0);
    }

    #[test]
    fn projects_dropdown_opens_commit_buttons_fit_and_themes_render() {
        let dir = tempfile::tempdir().unwrap();
        alloy::git::run(dir.path(), &["init", "-b", "main"], None).unwrap();
        std::fs::write(dir.path().join("demo.rs"), "fn main() {}\n").unwrap();
        let repo = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        let snapshot = repo.snapshot().unwrap();
        let overview = alloy::projects::Overview::from_snapshot(&snapshot);
        let doc = repo.document("demo.rs", false).unwrap();
        let mut diff_doc = doc.clone();
        diff_doc.added = false;
        diff_doc.left = "fn main() {}\n".into();
        diff_doc.right = "fn main() { println!(\"hi\"); }\n".into();
        diff_doc.hunks = alloy::git::hunks(&diff_doc.left, &diff_doc.right);
        let fixture = json!({
            "ok": true,
            "message": "Test",
            "snapshot": snapshot,
            "overview": overview,
            "document": diff_doc
        });
        let mut ui = Ui::headless("", Some(fixture)).unwrap();
        ui.pump();
        ui.sync_diff();
        let mut runtime = rune::Runtime::new(ui, view, (1440.0, 900.0), rune::Env::new(true, 1.0));
        runtime.frame(0.0);

        // 0. Diff viewer must fill the right edge of the window without an empty gap.
        let elements = runtime.elements();
        let diff_rect = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("active-diff"))
            .expect("active-diff rect")
            .target;
        assert!(
            diff_rect[0] + diff_rect[2] >= 1438.0,
            "active-diff ({diff_rect:?}) should reach window right edge (1440.0)"
        );

        // 1. Commit buttons must stay inside the sidebar width.
        let sidebar = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("sidebar"))
            .expect("sidebar rect")
            .target;
        for key in ["ai-commit", "ai-commit-push", "ai-commit-tag"] {
            let rect = elements
                .iter()
                .find(|e| e.key.as_deref() == Some(key))
                .unwrap_or_else(|| panic!("missing {key}"))
                .target;
            assert!(
                rect[0] + rect[2] <= sidebar[0] + sidebar[2] + 0.5,
                "{key} ({rect:?}) overflows sidebar ({sidebar:?})"
            );
        }

        // 2. Clicking projects-trigger opens the popover anchored below it.
        let trigger = elements
            .iter()
            .find(|e| e.key.as_deref() == Some("projects-trigger"))
            .expect("projects-trigger rect")
            .target;
        let cx = trigger[0] + trigger[2] * 0.5;
        let cy = trigger[1] + trigger[3] * 0.5;
        runtime.pointer_down(cx, cy);
        runtime.pointer_up(cx, cy);
        runtime.frame(1.0);
        runtime.frame(2.0);
        assert!(runtime.state.projects_open, "projects dropdown should open on click");
        let after = runtime.elements();
        let menu = after
            .iter()
            .find(|e| e.key.as_deref() == Some("project-menu"))
            .expect("project-menu should mount when open")
            .target;
        assert!(
            menu[1] >= trigger[1] + trigger[3],
            "project-menu ({menu:?}) should sit below trigger ({trigger:?})"
        );

        // 3. Every built-in theme preset renders cleanly.
        runtime.state.projects_toggle(false);
        runtime.state.acp_page_open();
        for (i, preset) in theme::PRESETS.iter().enumerate() {
            runtime.state.theme_change(preset.id);
            runtime.frame(3.0 + i as f64);
        }
    }
}
