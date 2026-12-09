mod app_icon;
mod audio_player;
mod bridge;
mod check;
mod shortcuts;
mod updater;
use gpui_rhai::{
    ActionId, AppManifest, DispatchScriptAction, EmbeddedScriptSource, EmbeddedScriptView,
    KeyBindingSpec, ModuleId, ScriptApplication,
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};

fn ui_assets() -> Vec<(String, gpui_rhai::AssetData)> {
    gpui_rhai_registry::BUNDLED_ASSET_SOURCES
        .iter()
        .map(|(name, source)| {
            (
                name.trim_end_matches(".svg").to_string(),
                gpui_rhai::AssetData {
                    mime_type: "image/svg+xml".into(),
                    bytes: source.as_bytes().to_vec(),
                },
            )
        })
        .collect()
}

fn prepare(
    initial: String,
    fixture: Option<serde_json::Value>,
    menu_actions: Option<bridge::MenuActionQueue>,
) -> Result<gpui_rhai::PreparedScriptView, gpui_rhai::ScriptViewError> {
    let entry = ModuleId::parse("main").unwrap();
    let mut sources = BTreeMap::from([(entry.clone(), include_str!("../ui/main.rhai").into())]);
    sources.insert(
        ModuleId::parse("components/watch_timer").unwrap(),
        include_str!("../ui/watch_timer.rhai").into(),
    );
    for &(id, source) in gpui_rhai_registry::BUNDLED_COMPONENT_SOURCES_BY_ID {
        if [
            "components/tooltip",
            "components/context_menu",
            "components/menu",
            "components/divider",
            "components/input",
            "components/select",
            "components/combobox",
            "components/textarea",
            "components/diff_viewer",
            "components/code_viewer",
        ]
        .contains(&id)
        {
            sources.insert(ModuleId::parse(id).unwrap(), source.into());
        }
    }
    let manifest = AppManifest::new(entry.clone())
        .with_capability("alloy.boot", "*")
        .unwrap()
        .with_capability("alloy.update", "*")
        .unwrap()
        .with_capability("alloy.clipboard", "*")
        .unwrap()
        .with_capability("alloy.awake", "*")
        .unwrap()
        .with_capability("alloy.audio", "*")
        .unwrap()
        .with_capability("alloy.theme", "*")
        .unwrap()
        .with_capability("alloy.menu", "*")
        .unwrap()
        .with_capability("alloy.git", "*")
        .unwrap();
    let mut view = EmbeddedScriptView::new(
        entry,
        EmbeddedScriptSource::new(sources),
        alloy::themes::primary_theme_source(),
    )
    .theme_sources(alloy::themes::extra_theme_sources())
    .asset_sources(ui_assets())
    .manifest(manifest)
    .extension(bridge::GitExtension {
        initial,
        fixture,
        gate: Arc::new(Mutex::new(())),
        menu_actions,
    });
    for &(key, action, _, _, _) in shortcuts::SHORTCUTS {
        view = view.key_binding(
            KeyBindingSpec::new(
                key,
                ActionId::parse(action).unwrap(),
                Some("GPUIRhaiHost".into()),
            )
            .unwrap(),
        );
    }
    view.prepare()
}
fn app_menus() -> Vec<gpui_rhai::gpui::Menu> {
    let theme_items = alloy::themes::MENU_ITEMS
        .iter()
        .map(|item| {
            gpui_rhai::gpui::MenuItem::action(
                item.label,
                DispatchScriptAction {
                    id: item.action.into(),
                },
            )
        })
        .collect();
    vec![
        gpui_rhai::gpui::Menu {
            name: "Alloy".into(),
            disabled: false,
            items: vec![
                gpui_rhai::gpui::MenuItem::action(
                    "Settings…",
                    DispatchScriptAction {
                        id: "alloy.settings".into(),
                    },
                ),
                gpui_rhai::gpui::MenuItem::separator(),
                gpui_rhai::gpui::MenuItem::action(
                    "Quit Alloy",
                    DispatchScriptAction {
                        id: "alloy.quit".into(),
                    },
                ),
            ],
        },
        gpui_rhai::gpui::Menu {
            name: "视图".into(),
            disabled: false,
            items: vec![gpui_rhai::gpui::MenuItem::submenu(gpui_rhai::gpui::Menu {
                name: "主题".into(),
                disabled: false,
                items: theme_items,
            })],
        },
    ]
}

fn main() {
    let args: Vec<String> = std::env::args().skip(1).collect();
    if args
        .first()
        .is_some_and(|arg| arg == "--install-agent-integrations")
    {
        if let Err(error) = alloy::awake::install_integrations() {
            eprintln!("{error}");
            std::process::exit(1);
        }
        return;
    }

    if args.first().is_some_and(|v| v == "--updater-probe") {
        #[cfg(target_os = "macos")]
        #[allow(deprecated)]
        unsafe {
            use cocoa::{appkit::NSApplication, base::nil};
            NSApplication::sharedApplication(nil);
        }
        updater::start();
        if updater::available() {
            println!("Sparkle updater initialized successfully");
        } else {
            eprintln!("Updater is unavailable in this bundle");
            std::process::exit(1);
        }
        return;
    }
    let check = args.first().is_some_and(|v| v == "--check");
    let initial = args
        .iter()
        .find(|v| !v.starts_with('-'))
        .cloned()
        .unwrap_or_default();
    let fixture = if check && !initial.is_empty() {
        match alloy::git::Repository::open(&initial).and_then(|repo| {
            let snapshot = repo.snapshot()?;
            let document = snapshot.files.first().map(|file| repo.document(&file.path, false)).transpose()?;
            Ok(serde_json::json!({"ok":true,"message":"UI check","snapshot":snapshot,"overview":alloy::projects::Overview::from_snapshot(&snapshot),"document":document}))
        }) {
            Ok(value) => Some(value),
            Err(error) => { eprintln!("Alloy: {error}"); std::process::exit(1); }
        }
    } else {
        None
    };
    if check && let Err(error) = check::check(fixture.clone()) {
        eprintln!("Alloy UI: {error}");
        std::process::exit(1);
    }
    let menu_actions = (!check).then(bridge::MenuActionQueue::default);
    match prepare(initial, fixture, menu_actions.clone()) {
        Ok(prepared) if check => {
            drop(prepared);
            println!("Alloy UI prepared successfully");
        }
        Ok(prepared) => {
            if let Err(error) = ScriptApplication::new(prepared)
                .window_size(1440.0, 900.0)
                .window_options(move |mut options, cx| {
                    app_icon::install();
                    if let Some(queue) = menu_actions {
                        cx.on_action(move |action: &DispatchScriptAction, _| {
                            queue.push(action.id.clone());
                        });
                    }
                    cx.set_menus(app_menus());
                    updater::start();
                    if let Some(titlebar) = options.titlebar.as_mut() {
                        titlebar.title = Some("Alloy".into());
                    }
                    options.window_min_size = Some(gpui_rhai::gpui::size(
                        gpui_rhai::gpui::px(1200.0),
                        gpui_rhai::gpui::px(780.0),
                    ));
                    options
                })
                .run()
            {
                let message = error.to_string();
                eprintln!("Alloy: {message}");
                updater::show_fatal_error(&message);
                std::process::exit(1);
            }
        }
        Err(error) => {
            let message = error.to_string();
            eprintln!("Alloy: {message}");
            if !check {
                updater::show_fatal_error(&message);
            }
            std::process::exit(1);
        }
    }
}
#[cfg(test)]
mod tests {
    #[test]
    fn ui_prepares() {
        super::prepare(String::new(), None, None).unwrap();
        super::check::check(None).unwrap();
    }
}

#[cfg(test)]
mod render_tests {
    use serde_json::json;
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
        super::check::check(Some(json!({
            "ok":false,"message":"AI commit blocked: sensitive filenames require your confirmation.",
            "snapshot":repo.snapshot().unwrap(),"document":repo.document("assets/code-signing-cert.pem", false).unwrap(),
            "sensitive_review":{"files":["assets/code-signing-cert.pem"],"tree":"reviewed-tree","root":repo.root.to_string_lossy()}
        }))).unwrap();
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
        let r = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        for path in ["image.png", "image.svg"] {
            let mut doc = r.document(path, false).unwrap();
            for single in [true, false] {
                doc.added = single;
                if !single {
                    doc.images.as_mut().unwrap().left = doc.images.as_ref().unwrap().right.clone();
                }
                super::check::check(Some(
                    json!({"ok":true,"message":"Test","snapshot":r.snapshot().unwrap(),"overview":alloy::projects::Overview::from_snapshot(&r.snapshot().unwrap()),"document":doc}),
                ))
                .unwrap();
            }
        }
    }
    #[test]
    fn renders_real_document_states() {
        let dir = tempfile::tempdir().unwrap();
        alloy::git::run(dir.path(), &["init", "-b", "main"], None).unwrap();
        std::fs::write(dir.path().join("demo.rs"), "fn main() {}\n").unwrap();
        let r = alloy::git::Repository::open(dir.path().to_str().unwrap()).unwrap();
        let snapshot = r.snapshot().unwrap();
        let mut doc = r.document("demo.rs", false).unwrap();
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
            super::check::check(Some(
                json!({"ok":true,"message":"Test","snapshot":snapshot,"overview":alloy::projects::Overview::from_snapshot(&snapshot),"document":doc}),
            ))
            .unwrap();
        }
    }
}
