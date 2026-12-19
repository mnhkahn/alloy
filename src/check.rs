//! Exercise the actual Rhai lifecycle without requiring a GPU window.
use gpui_rhai::*;
use std::{
    cell::RefCell,
    collections::BTreeMap,
    rc::Rc,
    sync::{Arc, Mutex},
};

pub fn check(fixture: Option<serde_json::Value>) -> Result<(), String> {
    let exercise_large_project = fixture.is_none();
    let sources = EmbeddedScriptSource::new(
        gpui_rhai_registry::BUNDLED_COMPONENT_SOURCES_BY_ID
            .iter()
            .map(|(id, source)| (ModuleId::parse(*id).unwrap(), (*source).to_string()))
            .chain(std::iter::once((
                ModuleId::parse("components/watch_timer").unwrap(),
                include_str!("../ui/watch_timer.rhai").to_string(),
            )))
            .collect(),
    );
    let mut engine = RuntimeEngine::new();
    engine.set_module_resolver(RestrictedModuleResolver::from_source(&sources).map_err(error)?);
    let compiled = engine
        .compile_self_contained_named("main", include_str!("../ui/main.rhai"))
        .map_err(error)?;
    let schema = engine.root_state_schema(&compiled).map_err(error)?;
    let theme_variants: Vec<_> = alloy::themes::all_theme_sources()
        .into_iter()
        .map(|(name, source)| load_theme_source(engine.engine(), &name, &source))
        .collect::<Result<Vec<_>, _>>()
        .map_err(error)?;
    let mut runtime = UiRuntimeState::new();
    runtime
        .assets
        .register(
            "app",
            InMemoryAssetProvider::new(crate::ui_assets().into_iter().collect()),
        )
        .map_err(error)?;
    runtime.theme = Some(
        ThemeManager::from_variants(theme_variants, ThemeSelection::new("Default", "Dark"))
            .map_err(error)?,
    );
    runtime.windows.register_open("main").map_err(error)?;
    crate::bridge::GitExtension {
        initial: String::new(),
        // UI checks must never bootstrap the user's last real repository.
        fixture: Some(fixture.unwrap_or_else(|| {
            serde_json::json!({
                "ok":true,"message":"UI check","snapshot":null,"document":null
            })
        })),
        gate: Arc::new(Mutex::new(())),
        menu_actions: None,
    }
    .configure_runtime(&mut runtime)?;
    AppManifest::new(ModuleId::parse("main").unwrap())
        .with_capability("alloy.boot", "*")
        .map_err(error)?
        .with_capability("alloy.update", "*")
        .map_err(error)?
        .with_capability("alloy.clipboard", "*")
        .map_err(error)?
        .with_capability("alloy.awake", "*")
        .map_err(error)?
        .with_capability("alloy.audio", "*")
        .map_err(error)?
        .with_capability("alloy.theme", "*")
        .map_err(error)?
        .with_capability("alloy.menu", "*")
        .map_err(error)?
        .with_capability("alloy.git", "*")
        .map_err(error)?
        .activate(&mut runtime.capabilities)
        .map_err(error)?;
    let runtime = Rc::new(RefCell::new(runtime));
    let state_path = ComponentInstancePath::root("View", "main");
    let mut life = ScriptLifecycle::new(
        compiled.clone(),
        runtime.clone(),
        ComponentInstancePath::root("View", "main"),
        Some("main".into()),
        BTreeMap::new(),
        &schema,
    )
    .map_err(error)?
    .with_view_id("main");
    life.start(&mut engine).map_err(error)?;
    // Reproduce an AI result while the user already has a changed file open.
    // Reloading that selection would clear the pending confirmation on success.
    let state = |field: &str| {
        runtime
            .borrow()
            .component_state
            .get(&state_path, field)
            .cloned()
            .unwrap()
    };
    if exercise_large_project {
        let saved_busy = state("busy");
        let saved_confirm = state("confirm");
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "busy", UiValue::Bool(true))
            .map_err(error)?;
        let closing = engine.callback(&compiled, "closing").map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &closing, UiValue::Null)
            .map_err(error)?;
        let tree = life.render(&mut engine).map_err(error)?;
        for key in ["confirmation-confirm", "confirmation-cancel"] {
            assert_eq!(
                node_with_key(tree, key)
                    .unwrap()
                    .attributes()
                    .get("disabled"),
                Some(&UiValue::Bool(false)),
                "closing must remain possible during an in-flight operation"
            );
        }
        let cancel = node_with_key(tree, "confirmation-cancel")
            .unwrap()
            .handler("click")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let _ = life
            .invoke_callback_transactional(&engine, &cancel, UiValue::Null)
            .map_err(error)?;
        assert_eq!(state("confirm"), UiValue::String(String::new()));
        assert_eq!(
            state("busy"),
            UiValue::Bool(true),
            "cancelling the dialog must not unlock Git mutations"
        );
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "confirm", UiValue::String("pull".into()))
            .map_err(error)?;
        let tree = life.render(&mut engine).map_err(error)?;
        assert_eq!(
            node_with_key(tree, "confirmation-confirm")
                .unwrap()
                .attributes()
                .get("disabled"),
            Some(&UiValue::Bool(true)),
            "confirmation must not start concurrent Git mutations"
        );
        assert_eq!(
            node_with_key(tree, "confirmation-cancel")
                .unwrap()
                .attributes()
                .get("disabled"),
            Some(&UiValue::Bool(false))
        );
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "busy", saved_busy)
            .map_err(error)?;
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "confirm", saved_confirm)
            .map_err(error)?;
        // Exercise copying and dismissing an operation error banner.
        let saved_error = state("operation_error");
        let saved_copied = state("operation_error_copied");
        runtime
            .borrow_mut()
            .component_state
            .set(
                &state_path,
                "operation_error",
                UiValue::String("提交前检查未通过\nDiff line".into()),
            )
            .map_err(error)?;
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "operation_error_copied", UiValue::Bool(false))
            .map_err(error)?;
        let tree = life.render(&mut engine).map_err(error)?;
        let copy_btn =
            node_with_key(tree, "copy-error").expect("error banner must render a copy button");
        assert_eq!(
            copy_btn.attributes().get("disabled"),
            Some(&UiValue::Bool(false))
        );
        let copy_handler = copy_btn
            .handler("click")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let _ = life
            .invoke_callback_transactional(&engine, &copy_handler, UiValue::Null)
            .map_err(error)?;
        assert_eq!(state("operation_error_copied"), UiValue::Bool(true));
        let tree = life.render(&mut engine).map_err(error)?;
        assert_eq!(text_occurrences(tree, "已复制"), 1);
        let dismiss_handler = node_with_key(tree, "dismiss-error")
            .unwrap()
            .handler("click")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let _ = life
            .invoke_callback_transactional(&engine, &dismiss_handler, UiValue::Null)
            .map_err(error)?;
        assert_eq!(state("operation_error"), UiValue::String(String::new()));
        assert_eq!(state("operation_error_copied"), UiValue::Bool(false));
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "operation_error", saved_error)
            .map_err(error)?;
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "operation_error_copied", saved_copied)
            .map_err(error)?;
    }
    if state("sensitive_review") != UiValue::Null {
        let result = UiValue::Map(BTreeMap::from([
            ("ok".into(), UiValue::Bool(false)),
            ("message".into(), state("operation_error")),
            ("snapshot".into(), state("snapshot")),
            ("document".into(), UiValue::Null),
            ("sensitive_review".into(), state("sensitive_review")),
        ]));
        let callback = engine.callback(&compiled, "ai_finished").map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &callback, result)
            .map_err(error)?;
        assert_eq!(state("confirm"), UiValue::String("sensitive-commit".into()));
        assert_eq!(
            state("selecting"),
            UiValue::Bool(false),
            "confirmation must not trigger a selection reload"
        );
        let tree = life.render(&mut engine).map_err(error)?;
        assert_eq!(text_occurrences(tree, "确认并继续 AI 提交"), 1);
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "selection_id", UiValue::Integer(0))
            .map_err(error)?;
    }

    // Exercise layout modes, ancestor visibility, editor and confirmation branches.
    for (name, payload) in [
        ("set_mode", UiValue::String("unified".into())),
        ("image_zoom", UiValue::Null),
        ("image_zoom", UiValue::Null),
        ("base_toggle", UiValue::Null),
        ("edit", UiValue::Null),
        ("discard", UiValue::Null),
        ("cancel", UiValue::Null),
        ("mode_open", UiValue::Bool(true)),
        ("mode_open", UiValue::Bool(false)),
        ("whitespace_open", UiValue::Bool(true)),
        ("whitespace_change", UiValue::String("ignore_all".into())),
        ("acp_select_open_changed", UiValue::Bool(true)),
        ("acp_select_open_changed", UiValue::Bool(false)),
        ("acp_dropdown_change", UiValue::Null),
        (
            "acp_dropdown_change",
            UiValue::String("agent:Xiaoli".into()),
        ),
        ("acp_dropdown_change", UiValue::String("register".into())),
        ("acp_page_close", UiValue::Null),
    ] {
        let callback = engine.callback(&compiled, name).map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &callback, payload)
            .map_err(error)?;
        life.render(&mut engine).map_err(error)?;
    }
    let get = |field: &str| {
        runtime
            .borrow()
            .component_state
            .get(&state_path, field)
            .cloned()
            .unwrap()
    };
    // Project history has no count cap; only visible dropdown rows are built.
    let saved_projects = get("projects");
    let saved_loading = get("projects_loading");
    let saved_pending = get("summaries_pending");
    let projects = (0..500).map(|i| crate::bridge::to_ui(serde_json::json!({
        "root":format!("/alloy-test/project-{i}"), "name":format!("project-{i}"),
        "branch":"main", "upstream":"origin/main", "files":9868, "added":9868,
        "modified":0, "deleted":0, "staged":0, "conflicts":0, "ahead":1, "behind":2, "error":""
    }))).collect();
    for (field, value) in [
        ("projects", UiValue::Array(projects)),
        ("projects_loading", UiValue::Bool(false)),
        ("summaries_pending", UiValue::Bool(false)),
    ] {
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, field, value)
            .map_err(error)?;
    }
    let cache_projects = engine.callback(&compiled, "set_projects").map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &cache_projects, get("projects"))
        .map_err(error)?;
    let toggle_projects = engine
        .callback(&compiled, "projects_toggle")
        .map_err(error)?;
    let tasks_before_open = runtime.borrow().tasks.active_count();
    let started = std::time::Instant::now();
    let _ = life
        .invoke_callback_transactional(&engine, &toggle_projects, UiValue::Bool(true))
        .map_err(error)?;
    let tree = life.render(&mut engine).map_err(error)?;
    eprintln!("500-project dropdown render: {:?}", started.elapsed());
    let menu = node_with_key(tree, "project-menu").expect("project dropdown is visible");
    assert_eq!(
        overlay_count(menu),
        0,
        "project statistics must not create hundreds of tooltip overlays"
    );
    let spec = match node_with_key(menu, "project-list").unwrap().kind() {
        UiNodeKind::VirtualCollection { spec } => spec,
        _ => panic!("project dropdown must use a virtual list"),
    };
    assert_eq!(spec.data.len(), 500);
    assert!(
        spec.realized.len() < 20,
        "only visible projects should be built"
    );
    let collection_id = spec.id.clone();
    runtime
        .borrow()
        .virtual_requests
        .request(collection_id, [0, 29, 499]);
    life.realize_virtual_requests(&mut engine).map_err(error)?;
    for i in [0, 29, 499] {
        assert!(
            node_with_key(
                life.root().unwrap(),
                &format!("project-/alloy-test/project-{i}")
            )
            .is_some()
        );
    }
    assert_eq!(get("projects_loading"), UiValue::Bool(false));
    assert_eq!(
        runtime.borrow().tasks.active_count(),
        tasks_before_open,
        "opening cached projects must not start a scan"
    );
    let refresh = engine
        .callback(&compiled, "refresh_project_summaries")
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &refresh, UiValue::Null)
        .map_err(error)?;
    assert_eq!(get("summaries_pending"), UiValue::Bool(true));
    let tasks_refreshing = runtime.borrow().tasks.active_count();
    assert_eq!(tasks_refreshing, tasks_before_open + 1);
    for value in [false, true, false] {
        let _ = life
            .invoke_callback_transactional(&engine, &toggle_projects, UiValue::Bool(value))
            .map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &refresh, UiValue::Null)
            .map_err(error)?;
    }
    assert_eq!(
        runtime.borrow().tasks.active_count(),
        tasks_refreshing,
        "reopening during refresh must reuse the pending scan"
    );
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "summaries_pending", UiValue::Bool(false))
        .map_err(error)?;
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "projects_loading", UiValue::Bool(true))
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &refresh, UiValue::Null)
        .map_err(error)?;
    assert_eq!(
        runtime.borrow().tasks.active_count(),
        tasks_refreshing,
        "initial project loading must not overlap a timer scan"
    );
    for (field, value) in [
        ("projects", saved_projects),
        ("projects_loading", saved_loading),
        ("summaries_pending", saved_pending),
    ] {
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, field, value)
            .map_err(error)?;
    }
    let _ = life
        .invoke_callback_transactional(&engine, &cache_projects, get("projects"))
        .map_err(error)?;
    // The same registration page supports direct models, without returning saved keys.
    let original_agents = get("acp_agents");
    let original_acp = get("selected_acp");
    let original_models = get("direct_models");
    let original_model = get("selected_model");
    let saved = crate::bridge::to_ui(serde_json::json!({
        "ok":true,"acp_agents":[],"selected_acp":"Xiaoli","selected_model":"Local model",
        "direct_models":[{"protocol":"openai_chat","name":"Local model","base_url":"http://localhost:8000/v1","model":"test-model","has_api_key":true,"max_tokens":4096}]
    }));
    let callback = engine
        .callback(&compiled, "acp_settings_saved")
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &callback, saved)
        .map_err(error)?;
    assert_eq!(get("selected_model"), UiValue::String("Local model".into()));
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "acp_page_open", UiValue::Bool(true))
        .map_err(error)?;
    let edit_model = engine.callback(&compiled, "model_edit").map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &edit_model, UiValue::String("Local model".into()))
        .map_err(error)?;
    let tree = life.render(&mut engine).map_err(error)?;
    assert!(find_node(tree, "model-base-url").is_some());
    assert!(find_node(tree, "model-api-key").is_some());
    assert_eq!(get("model_id"), UiValue::String("test-model".into()));
    assert_eq!(get("model_protocol"), UiValue::String("openai_chat".into()));
    assert_eq!(get("model_api_key"), UiValue::String(String::new()));
    let key_change = engine
        .callback(&compiled, "model_api_key_change")
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &key_change, UiValue::String("unsaved-key".into()))
        .map_err(error)?;
    let close = engine
        .callback(&compiled, "acp_page_close")
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &close, UiValue::Null)
        .map_err(error)?;
    assert_eq!(get("model_api_key"), UiValue::String(String::new()));
    let tree = life.render(&mut engine).map_err(error)?;
    assert!(
        find_node(tree, "open-settings").is_none(),
        "Settings lives in the macOS application menu, not the header bar"
    );
    let open_settings = runtime
        .borrow()
        .actions
        .dispatch(
            &gpui_rhai::ActionId::parse("alloy.settings").unwrap(),
            UiValue::Null,
        )
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &open_settings.callback, open_settings.payload)
        .map_err(error)?;
    assert_eq!(get("acp_page_open"), UiValue::Bool(true));
    let tree = life.render(&mut engine).map_err(error)?;
    assert!(find_node(tree, "theme-settings").is_none());
    assert!(find_node(tree, "theme-sepia").is_none());
    for (action, expected) in [
        ("alloy.theme_sepia_preview", "sepia"),
        ("alloy.theme_restore", ""),
    ] {
        let preview = runtime
            .borrow()
            .actions
            .dispatch(&gpui_rhai::ActionId::parse(action).unwrap(), UiValue::Null)
            .map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &preview.callback, preview.payload)
            .map_err(error)?;
        assert_eq!(
            get("preview_theme_id"),
            UiValue::String(expected.into()),
            "menu hover previews must be temporary"
        );
        assert_eq!(get("theme_id"), UiValue::String("dark".into()));
    }
    let switch_sepia = runtime
        .borrow()
        .actions
        .dispatch(
            &gpui_rhai::ActionId::parse("alloy.theme_sepia").unwrap(),
            UiValue::Null,
        )
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &switch_sepia.callback, switch_sepia.payload)
        .map_err(error)?;
    assert_eq!(get("theme_id"), UiValue::String("sepia".into()));
    let switch_system = runtime
        .borrow()
        .actions
        .dispatch(
            &gpui_rhai::ActionId::parse("alloy.theme_system").unwrap(),
            UiValue::Null,
        )
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &switch_system.callback, switch_system.payload)
        .map_err(error)?;
    assert_eq!(get("theme_id"), UiValue::String("system".into()));
    let _ = life
        .invoke_callback_transactional(&engine, &close, UiValue::Null)
        .map_err(error)?;
    assert_eq!(get("acp_page_open"), UiValue::Bool(false));
    for (field, value) in [
        ("acp_agents", original_agents),
        ("selected_acp", original_acp),
        ("direct_models", original_models),
        ("selected_model", original_model),
        ("registration_type", UiValue::String("acp".into())),
        ("acp_new_name", UiValue::String(String::new())),
    ] {
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, field, value)
            .map_err(error)?;
    }
    // Keep-awake controls are independent of Git busy state, and status updates
    // must preserve the user's opt-in while showing active tasks and errors.
    assert_eq!(get("awake_enabled"), UiValue::Bool(false));
    let previous_busy = get("busy");
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "busy", UiValue::Bool(true))
        .map_err(error)?;
    let toggle = engine.callback(&compiled, "awake_toggle").map_err(error)?;
    for enabled in [true, false] {
        let _ = life
            .invoke_callback_transactional(&engine, &toggle, UiValue::Null)
            .map_err(error)?;
        assert_eq!(get("awake_enabled"), UiValue::Bool(enabled));
        assert_eq!(get("busy"), UiValue::Bool(true));
        life.render(&mut engine).map_err(error)?;
    }
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "busy", previous_busy)
        .map_err(error)?;
    let awake_update = engine.callback(&compiled, "awake_update").map_err(error)?;
    let _ = life
        .invoke_callback_transactional(
            &engine,
            &awake_update,
            UiValue::Map(BTreeMap::from([
                ("enabled".into(), UiValue::Bool(true)),
                ("active".into(), UiValue::Bool(true)),
                (
                    "agents".into(),
                    UiValue::Array(
                        [
                            ("codex:a", "Codex", "修复登录"),
                            ("herdr:b", "opencode", ""),
                        ]
                        .into_iter()
                        .map(|(id, name, title)| {
                            UiValue::Map(BTreeMap::from([
                                ("id".into(), UiValue::String(id.into())),
                                ("name".into(), UiValue::String(name.into())),
                                ("title".into(), UiValue::String(title.into())),
                                ("project".into(), UiValue::String("/same-project".into())),
                                ("source".into(), UiValue::String("Local".into())),
                            ]))
                        })
                        .collect(),
                    ),
                ),
                (
                    "error".into(),
                    UiValue::String("Agent status unavailable".into()),
                ),
            ])),
        )
        .map_err(error)?;
    assert_eq!(get("awake_active"), UiValue::Bool(true));
    assert!(matches!(get("awake_agents"), UiValue::Array(agents) if agents.len()==2));
    let open = engine
        .callback(&compiled, "awake_open_changed")
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &open, UiValue::Bool(true))
        .map_err(error)?;
    assert_eq!(
        get("awake_enabled"),
        UiValue::Bool(true),
        "opening the list must not toggle prevention"
    );
    let tree = life.render(&mut engine).map_err(error)?;
    assert!(
        matches!(node_with_key(tree, "working-agent-count").map(UiNode::kind), Some(UiNodeKind::Text{text}) if text.as_str()=="2")
    );
    for id in ["codex:a", "herdr:b"] {
        assert!(node_with_key(tree, &format!("working-agent-{id}")).is_some());
    }
    assert_eq!(text_occurrences(tree, "opencode"), 1);
    assert_eq!(
        text_occurrences(tree, "OpenCode"),
        0,
        "a missing task title must stay blank instead of repeating the executable name"
    );
    assert_eq!(text_occurrences(tree, "修复登录"), 1);
    let list = node_with_key(tree, "awake-agent-list").unwrap();
    for label in ["Agent", "标题", "路径"] {
        assert_eq!(
            text_occurrences(list, label),
            2,
            "each agent must retain all three labeled fields"
        );
    }
    // The diff toolbar may legitimately contain "Local"; inspect only the agent list.
    assert_eq!(
        text_occurrences(list, "Local"),
        0,
        "source labels must not appear in the agent list"
    );
    assert_eq!(text_occurrences(tree, "/same-project"), 2);
    assert!(
        matches!(get("awake_detail"), UiValue::String(detail) if detail.contains("Agent status unavailable"))
    );
    life.render(&mut engine).map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &toggle, UiValue::Null)
        .map_err(error)?;
    let _ = life
        .invoke_callback_transactional(&engine, &open, UiValue::Bool(false))
        .map_err(error)?;
    if let UiValue::Map(doc) = get("doc") {
        if let Some(UiValue::Map(images)) = doc.get("images") {
            for side in ["left", "right"] {
                if let Some(UiValue::Map(preview)) = images.get(side) {
                    assert_eq!(
                        preview["error"],
                        UiValue::String(String::new()),
                        "image must load before rendering"
                    );
                    if let UiValue::String(asset) = &preview["asset"] {
                        runtime
                            .borrow()
                            .assets
                            .load_image(&AssetId::parse(asset).unwrap())
                            .unwrap();
                    }
                }
            }
            if images.get("source_available") == Some(&UiValue::Bool(true)) {
                let UiValue::String(path) = &doc["path"] else {
                    unreachable!()
                };
                let image_key = format!("image-right-{path}");
                let tree = life.render(&mut engine).map_err(error)?;
                assert!(node_with_key(tree, &image_key).is_some());
                assert_eq!(text_occurrences(tree, "Show Source"), 1);
                let toggle = engine
                    .callback(&compiled, "toggle_image_source")
                    .map_err(error)?;
                let source_key = UiValue::String(format!("work:{path}"));
                let _ = life
                    .invoke_callback_transactional(&engine, &toggle, source_key.clone())
                    .map_err(error)?;
                let tree = life.render(&mut engine).map_err(error)?;
                assert!(node_with_key(tree, &image_key).is_none());
                assert_eq!(text_occurrences(tree, "Show Preview"), 1);
                let _ = life
                    .invoke_callback_transactional(&engine, &toggle, source_key)
                    .map_err(error)?;
                assert!(
                    node_with_key(life.render(&mut engine).map_err(error)?, &image_key).is_some()
                );
            }
            if let Some(UiValue::Map(right)) = images.get("right")
                && let Some(UiValue::Map(wiring)) = right.get("wiring")
            {
                let UiValue::String(path) = &doc["path"] else {
                    unreachable!()
                };
                let UiValue::Array(nets) = &wiring["nets"] else {
                    unreachable!()
                };
                let canvas_key = format!("image-right-{path}-wires");
                let tree = life.render(&mut engine).map_err(error)?;
                let canvas = node_with_key(tree, &canvas_key).ok_or("Missing wiring canvas")?;
                let UiNodeKind::Canvas { scene } = canvas.kind() else {
                    unreachable!()
                };
                let hit_commands = scene.commands().len();
                assert_eq!(hit_commands, nets.len() * 2);
                let click = canvas
                    .handler("pointer_up")
                    .and_then(UiEventHandler::as_script)
                    .unwrap()
                    .clone();
                let mut last_click = UiValue::Null;
                for net in nets.iter().take(2) {
                    let UiValue::Map(net) = net else {
                        unreachable!()
                    };
                    let UiValue::String(id) = &net["id"] else {
                        unreachable!()
                    };
                    let UiValue::Array(endpoints) = &net["endpoints"] else {
                        unreachable!()
                    };
                    let payload = crate::bridge::to_ui(
                        serde_json::json!({"button":"left","canvas_key":format!("{id}:center")}),
                    );
                    let _ = life
                        .invoke_callback_transactional(&engine, &click, payload.clone())
                        .map_err(error)?;
                    last_click = payload;
                    let UiValue::Map(selected) = get("wire_selection") else {
                        unreachable!()
                    };
                    assert_eq!(selected["id"], UiValue::String(id.clone()));
                    let tree = life.render(&mut engine).map_err(error)?;
                    let UiNodeKind::Canvas { scene } =
                        node_with_key(tree, &canvas_key).unwrap().kind()
                    else {
                        unreachable!()
                    };
                    assert_eq!(
                        scene.commands().len(),
                        hit_commands + 1 + 2 * endpoints.len()
                    );
                    let flash_end = engine
                        .callback(&compiled, "wiring_end_flash")
                        .map_err(error)?;
                    let _ = life
                        .invoke_callback_transactional(
                            &engine,
                            &flash_end,
                            selected["flash"].clone(),
                        )
                        .map_err(error)?;
                }
                let blank =
                    crate::bridge::to_ui(serde_json::json!({"button":"left","canvas_key":null}));
                let _ = life
                    .invoke_callback_transactional(&engine, &click, blank)
                    .map_err(error)?;
                assert_eq!(get("wire_selection"), UiValue::Null);
                let _ = life
                    .invoke_callback_transactional(&engine, &click, last_click)
                    .map_err(error)?;
                let escape = engine.callback(&compiled, "escape_action").map_err(error)?;
                let _ = life
                    .invoke_callback_transactional(&engine, &escape, UiValue::Null)
                    .map_err(error)?;
                assert_eq!(get("wire_selection"), UiValue::Null);
                eprintln!("SVG wiring preview checked: {} nets", nets.len());
            }
        }
        if doc["conflict"] == UiValue::Bool(true) && doc["note"] == UiValue::String(String::new()) {
            let mut merge_snapshot = if let UiValue::Map(fields) = get("snapshot") {
                fields
            } else {
                unreachable!()
            };
            merge_snapshot.insert("merging".into(), UiValue::Bool(true));
            let update = UiValue::Map(BTreeMap::from([
                ("ok".into(), UiValue::Bool(true)),
                (
                    "message".into(),
                    UiValue::String("Merge in progress".into()),
                ),
                ("snapshot".into(), UiValue::Map(merge_snapshot)),
                ("document".into(), UiValue::Map(doc.clone())),
                (
                    "merge_message".into(),
                    UiValue::String("Merge incoming branch".into()),
                ),
            ]));
            let commit_change = engine.callback(&compiled, "commit_change").map_err(error)?;
            let loaded = engine.callback(&compiled, "loaded").map_err(error)?;
            let _ = life
                .invoke_callback_transactional(
                    &engine,
                    &commit_change,
                    UiValue::String("Earlier generated message".into()),
                )
                .map_err(error)?;
            let _ = life
                .invoke_callback_transactional(&engine, &loaded, update.clone())
                .map_err(error)?;
            assert_eq!(
                get("commit"),
                UiValue::String("Merge incoming branch".into())
            );
            let _ = life
                .invoke_callback_transactional(
                    &engine,
                    &commit_change,
                    UiValue::String("Reviewed merge message".into()),
                )
                .map_err(error)?;
            let _ = life
                .invoke_callback_transactional(&engine, &loaded, update)
                .map_err(error)?;
            assert_eq!(
                get("commit"),
                UiValue::String("Reviewed merge message".into())
            );
            life.render(&mut engine).map_err(error)?;
            for key in [
                "three-way-merge",
                "merge-local-pane",
                "merge-result-pane",
                "merge-incoming-pane",
            ] {
                assert!(
                    find_node(life.root().unwrap(), key).is_some(),
                    "Missing merge pane: {key}"
                );
            }
        }
        let snapshot = get("snapshot");
        let path = doc["path"].clone();
        for (name, payload) in [
            ("projects_toggle", UiValue::Bool(true)),
            (
                "projects_loaded",
                UiValue::Map(BTreeMap::from([("projects".into(), get("projects"))])),
            ),
            ("projects_toggle", UiValue::Bool(false)),
            ("project_add", UiValue::Null),
            ("project_add", UiValue::Null),
        ] {
            let callback = engine.callback(&compiled, name).map_err(error)?;
            let _ = life
                .invoke_callback_transactional(&engine, &callback, payload)
                .map_err(error)?;
            life.render(&mut engine).map_err(error)?;
        }
        let call = |engine: &RuntimeEngine,
                    life: &mut ScriptLifecycle,
                    name: &str,
                    payload: UiValue|
         -> Result<(), String> {
            let callback = engine.callback(&compiled, name).map_err(error)?;
            let _ = life
                .invoke_callback_transactional(&engine, &callback, payload)
                .map_err(error)?;
            Ok(())
        };
        // A refresh completed for an older UI context must not be applied or acknowledged.
        let root = if let UiValue::Map(fields) = &snapshot {
            fields["root"].clone()
        } else {
            UiValue::Null
        };
        let response = |epoch| {
            UiValue::Map(BTreeMap::from([
                ("watch_root".into(), root.clone()),
                ("watch_epoch".into(), epoch),
                ("revision".into(), UiValue::Integer(99)),
                ("update".into(), UiValue::Null),
            ]))
        };
        let seen = get("watch_seen");
        call(
            &engine,
            &mut life,
            "watch_loaded",
            response(UiValue::Integer(-1)),
        )?;
        assert_eq!(get("watch_seen"), seen);
        call(
            &engine,
            &mut life,
            "draft_change",
            UiValue::String("unsaved auto-refresh draft".into()),
        )?;
        call(
            &engine,
            &mut life,
            "watch_loaded",
            response(get("watch_epoch")),
        )?;
        assert_eq!(
            get("draft"),
            UiValue::String("unsaved auto-refresh draft".into())
        );
        assert_eq!(
            get("watch_seen"),
            seen,
            "deferred changes must remain pending"
        );
        // Other project summaries refresh even while a draft blocks the worktree watcher.
        let before_doc = get("doc");
        let before_message = get("message");
        let before_agent = get("selected_acp");
        let before_busy = get("busy");
        call(
            &engine,
            &mut life,
            "refresh_project_summaries",
            UiValue::Null,
        )?;
        assert_eq!(get("summaries_pending"), UiValue::Bool(true));
        assert_eq!(get("busy"), before_busy);
        let summary = UiValue::Map(BTreeMap::from([
            (
                "root".into(),
                UiValue::String("/alloy-test/unopened".into()),
            ),
            ("name".into(), UiValue::String("Unopened".into())),
            ("branch".into(), UiValue::String("main".into())),
            ("upstream".into(), UiValue::String("origin/main".into())),
            ("error".into(), UiValue::String(String::new())),
            ("files".into(), UiValue::Integer(3)),
            ("added".into(), UiValue::Integer(1)),
            ("modified".into(), UiValue::Integer(2)),
            ("deleted".into(), UiValue::Integer(0)),
            ("staged".into(), UiValue::Integer(0)),
            ("conflicts".into(), UiValue::Integer(0)),
            ("ahead".into(), UiValue::Integer(1)),
            ("behind".into(), UiValue::Integer(2)),
        ]));
        call(
            &engine,
            &mut life,
            "project_summaries_loaded",
            UiValue::Map(BTreeMap::from([(
                "projects".into(),
                UiValue::Array(vec![summary.clone()]),
            )])),
        )?;
        assert_eq!(get("summaries_pending"), UiValue::Bool(false));
        assert_eq!(get("doc"), before_doc);
        assert_eq!(
            get("draft"),
            UiValue::String("unsaved auto-refresh draft".into())
        );
        assert_eq!(get("message"), before_message);
        assert_eq!(get("selected_acp"), before_agent);
        if let UiValue::Array(projects) = get("projects") {
            assert!(projects.contains(&summary));
        } else {
            unreachable!()
        }
        call(&engine, &mut life, "draft_change", doc["right"].clone())?;
        let before = get("included");
        call(&engine, &mut life, "toggle_include", path.clone())?;
        assert_eq!(
            get("doc"),
            UiValue::Map(doc.clone()),
            "staging must not navigate"
        );
        assert_eq!(
            get("busy"),
            UiValue::Bool(true),
            "checkbox must dispatch Git staging"
        );
        assert_eq!(
            get("included"),
            before,
            "checkbox waits for actual Git status"
        );
        call(
            &engine,
            &mut life,
            "failed",
            UiValue::String("simulated completion".into()),
        )?;
        call(
            &engine,
            &mut life,
            "toggle_group",
            UiValue::Array(vec![path.clone()]),
        )?;
        assert_eq!(get("busy"), UiValue::Bool(true));
        call(
            &engine,
            &mut life,
            "failed",
            UiValue::String("simulated completion".into()),
        )?;
        call(
            &engine,
            &mut life,
            "collapse_group",
            UiValue::String("Changes".into()),
        )?;
        call(
            &engine,
            &mut life,
            "collapse_group",
            UiValue::String("Changes".into()),
        )?;
        call(&engine, &mut life, "select", path.clone())?;
        assert_eq!(
            get("selection_id"),
            UiValue::Integer(0),
            "same-file click must be a no-op"
        );
        let tab = if doc["staged"] == UiValue::Bool(true) {
            "work"
        } else {
            "staged"
        };
        call(&engine, &mut life, "set_tab", UiValue::String(tab.into()))?;
        call(&engine, &mut life, "select", path)?;
        assert_eq!(get("busy"), UiValue::Bool(false));
        assert_eq!(get("selecting"), UiValue::Bool(true));
        assert_eq!(get("snapshot"), snapshot);
        let reply = |id| {
            UiValue::Map(BTreeMap::from([
                ("selection_id".into(), UiValue::Integer(id)),
                ("ok".into(), UiValue::Bool(true)),
                ("message".into(), UiValue::String("selected".into())),
                ("snapshot".into(), UiValue::Null),
                ("document".into(), UiValue::Map(doc.clone())),
            ]))
        };
        call(&engine, &mut life, "selected", reply(1))?;
        assert_eq!(
            get("selecting"),
            UiValue::Bool(true),
            "stale response must be ignored"
        );
        call(&engine, &mut life, "selected", reply(2))?;
        assert_eq!(get("selecting"), UiValue::Bool(false));
        assert_eq!(get("snapshot"), snapshot);
        // AI commits keep write actions locked while file reads complete independently.
        for field in ["busy", "ai_running"] {
            runtime
                .borrow_mut()
                .component_state
                .set(&state_path, field, UiValue::Bool(true))
                .map_err(error)?;
        }
        call(&engine, &mut life, "set_tab", UiValue::String(tab.into()))?;
        assert_eq!(get("selecting"), UiValue::Bool(true));
        assert_eq!(get("selection_id"), UiValue::Integer(3));
        call(&engine, &mut life, "selected", reply(3))?;
        assert_eq!(get("selecting"), UiValue::Bool(false));
        assert_eq!(
            get("busy"),
            UiValue::Bool(true),
            "diff reads must not unlock writes"
        );
        assert_eq!(get("ai_running"), UiValue::Bool(true));
        call(&engine, &mut life, "stage", UiValue::Null)?;
        assert_eq!(get("busy"), UiValue::Bool(true));
        // A completion racing an outstanding diff invalidates that older response.
        call(&engine, &mut life, "set_tab", UiValue::String(tab.into()))?;
        let completion = UiValue::Map(BTreeMap::from([
            ("ok".into(), UiValue::Bool(true)),
            (
                "message".into(),
                UiValue::String("AI commit completed".into()),
            ),
            ("snapshot".into(), snapshot.clone()),
            ("document".into(), UiValue::Map(doc.clone())),
        ]));
        call(&engine, &mut life, "ai_finished", completion)?;
        assert_eq!(get("busy"), UiValue::Bool(false));
        assert_eq!(get("ai_running"), UiValue::Bool(false));
        assert_eq!(get("selecting"), UiValue::Bool(true));
        call(&engine, &mut life, "selected", reply(4))?;
        assert_eq!(get("selecting"), UiValue::Bool(true));
        call(&engine, &mut life, "selected", reply(6))?;
        assert_eq!(get("selecting"), UiValue::Bool(false));
        life.render(&mut engine).map_err(error)?;
        call(
            &engine,
            &mut life,
            "draft_change",
            UiValue::String("unsaved tab draft".into()),
        )?;
        call(
            &engine,
            &mut life,
            "project_choose",
            UiValue::String("/another/project".into()),
        )?;
        assert_eq!(
            get("snapshot"),
            snapshot,
            "project switch must protect unsaved drafts"
        );
        assert_eq!(get("busy"), UiValue::Bool(false));
        call(&engine, &mut life, "close_tab", doc["path"].clone())?;
        assert_eq!(
            get("doc"),
            UiValue::Map(doc.clone()),
            "closing must preserve unsaved drafts"
        );
        call(&engine, &mut life, "closing", UiValue::Null)?;
        assert_eq!(get("confirm"), UiValue::String("close".into()));
        assert_eq!(get("draft"), UiValue::String("unsaved tab draft".into()));
        call(&engine, &mut life, "cancel", UiValue::Null)?;
        call(&engine, &mut life, "discard_now", UiValue::Null)?;
        call(&engine, &mut life, "close_tab", doc["path"].clone())?;
        assert_eq!(get("doc"), UiValue::Null);
        assert_eq!(get("open_tabs"), UiValue::Array(vec![]));
        call(
            &engine,
            &mut life,
            "commit_change",
            UiValue::String("first project message".into()),
        )?;
        call(
            &engine,
            &mut life,
            "filter_change",
            UiValue::String("first filter".into()),
        )?;
        let mut other = if let UiValue::Map(fields) = snapshot.clone() {
            fields
        } else {
            panic!("snapshot missing")
        };
        other.insert(
            "root".into(),
            UiValue::String("/alloy-test/other-project".into()),
        );
        let switch_result = |snapshot| {
            UiValue::Map(BTreeMap::from([
                ("ok".into(), UiValue::Bool(true)),
                ("message".into(), UiValue::String("switched".into())),
                ("snapshot".into(), snapshot),
                ("document".into(), UiValue::Null),
            ]))
        };
        call(
            &engine,
            &mut life,
            "loaded",
            switch_result(UiValue::Map(other)),
        )?;
        assert_eq!(get("commit"), UiValue::String(String::new()));
        assert_eq!(get("filter"), UiValue::String(String::new()));
        assert!(matches!(get("included"), UiValue::Map(_)));
        call(
            &engine,
            &mut life,
            "commit_change",
            UiValue::String("second project message".into()),
        )?;
        call(&engine, &mut life, "loaded", switch_result(snapshot))?;
        assert_eq!(
            get("commit"),
            UiValue::String("first project message".into())
        );
        assert_eq!(get("filter"), UiValue::String("first filter".into()));

        // History uses a separate document and only opens a diff on double-click.
        call(&engine, &mut life, "loaded", reply(2))?;
        let work_doc = get("doc");
        let work_draft = get("draft");
        call(&engine, &mut life, "history_toggle", UiValue::Null)?;
        assert_eq!(get("log_mode"), UiValue::Bool(true));
        let id = UiValue::String("a".repeat(40));
        let commit = UiValue::Map(BTreeMap::from([
            ("id".into(), id.clone()),
            ("parents".into(), UiValue::Array(vec![])),
            ("author".into(), UiValue::String("Test author".into())),
            (
                "date".into(),
                UiValue::String("2026-10-14T10:00:00+08:00".into()),
            ),
            ("subject".into(), UiValue::String("History subject".into())),
        ]));
        let response = |op: &str| {
            BTreeMap::from([
                ("ok".into(), UiValue::Bool(true)),
                ("history_op".into(), UiValue::String(op.into())),
                ("history_root".into(), root.clone()),
                ("history_id".into(), id.clone()),
            ])
        };
        let mut page = response("history");
        page.insert("history_skip".into(), UiValue::Integer(0));
        page.insert(
            "history".into(),
            UiValue::Map(BTreeMap::from([
                ("commits".into(), UiValue::Array(vec![commit.clone()])),
                ("has_more".into(), UiValue::Bool(true)),
            ])),
        );
        call(&engine, &mut life, "history_loaded", UiValue::Map(page))?;
        assert_eq!(get("history_selected"), id);
        let mut details = response("history_commit");
        details.insert(
            "details".into(),
            UiValue::Map(BTreeMap::from([
                ("commit".into(), commit),
                (
                    "message".into(),
                    UiValue::String("History subject\n\nComplete body".into()),
                ),
                (
                    "files".into(),
                    UiValue::Array(vec![UiValue::Map(BTreeMap::from([
                        ("path".into(), doc["path"].clone()),
                        ("old_path".into(), UiValue::String(String::new())),
                        ("status".into(), UiValue::String("A".into())),
                    ]))]),
                ),
            ])),
        );
        call(&engine, &mut life, "history_loaded", UiValue::Map(details))?;
        life.render(&mut engine).map_err(error)?;
        let file_key = if let UiValue::String(path) = &doc["path"] {
            format!("history-file-{path}")
        } else {
            unreachable!()
        };
        let pointer = find_node(life.root().unwrap(), &file_key)
            .unwrap()
            .handler("pointer_up")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let click = |count| {
            UiValue::Map(BTreeMap::from([
                ("button".into(), UiValue::String("left".into())),
                ("click_count".into(), UiValue::Integer(count)),
            ]))
        };
        let _ = life
            .invoke_callback_transactional(&engine, &pointer, click(1))
            .map_err(error)?;
        assert_eq!(get("busy"), UiValue::Bool(false));
        assert_eq!(get("history_doc"), UiValue::Null);
        let _ = life
            .invoke_callback_transactional(&engine, &pointer, click(2))
            .map_err(error)?;
        assert_eq!(get("busy"), UiValue::Bool(true));
        let mut diff = response("history_diff");
        let mut historical = doc.clone();
        historical.insert("editable".into(), UiValue::Bool(false));
        historical.insert("conflict".into(), UiValue::Bool(false));
        diff.insert("document".into(), UiValue::Map(historical));
        call(&engine, &mut life, "history_loaded", UiValue::Map(diff))?;
        life.render(&mut engine).map_err(error)?;
        assert!(find_node(life.root().unwrap(), "history-diff").is_some());
        assert_eq!(get("doc"), work_doc);
        assert_eq!(get("draft"), work_draft);
        call(&engine, &mut life, "history_toggle", UiValue::Null)?;
        assert_eq!(get("log_mode"), UiValue::Bool(false));
        assert_eq!(get("doc"), work_doc);
        assert_eq!(get("draft"), work_draft);
        // Push UI tests use a nonexistent root, so no real remote can be contacted.
        let real_snapshot = get("snapshot");
        let mut push_snapshot = if let UiValue::Map(fields) = real_snapshot.clone() {
            fields
        } else {
            unreachable!()
        };
        push_snapshot.insert(
            "root".into(),
            UiValue::String("/alloy-test/push-ui-only".into()),
        );
        let load_push_context = |snapshot| {
            UiValue::Map(BTreeMap::from([
                ("ok".into(), UiValue::Bool(true)),
                ("message".into(), UiValue::String("Push UI test".into())),
                ("snapshot".into(), snapshot),
                ("document".into(), work_doc.clone()),
            ]))
        };
        call(
            &engine,
            &mut life,
            "loaded",
            load_push_context(UiValue::Map(push_snapshot)),
        )?;
        call(&engine, &mut life, "push_prompt", UiValue::Null)?;
        assert_eq!(get("confirm"), UiValue::String(String::new()));
        assert_eq!(
            get("busy"),
            UiValue::Bool(true),
            "Push must dispatch directly and auto-configure upstream when needed"
        );
        assert_eq!(get("doc"), work_doc);
        assert_eq!(get("draft"), work_draft);
        call(
            &engine,
            &mut life,
            "failed",
            UiValue::String("Simulated push completion".into()),
        )?;
        call(
            &engine,
            &mut life,
            "loaded",
            load_push_context(real_snapshot),
        )?;
        life.render(&mut engine).map_err(error)?;
    }
    // Completion must retain the full generated message in the read-only box,
    // including when the subsequent Git commit fails.
    for (ok, status_text, generated) in [
        (
            true,
            "Committed staged changes.",
            "fix(acp): 修复进程回收\n\n1. 避免生成结果丢失\n2. 保留完整正文",
        ),
        (
            false,
            "Commit failed.",
            "fix(acp): 保留失败时生成的信息\n\n1. 支持查看生成结果",
        ),
    ] {
        let callback = engine.callback(&compiled, "loaded").map_err(error)?;
        let _ = life
            .invoke_callback_transactional(
                &engine,
                &callback,
                UiValue::Map(BTreeMap::from([
                    ("ok".into(), UiValue::Bool(ok)),
                    ("message".into(), UiValue::String(status_text.into())),
                    ("snapshot".into(), UiValue::Null),
                    ("document".into(), UiValue::Null),
                    ("committed".into(), UiValue::Bool(ok)),
                    ("commit_message".into(), UiValue::String(generated.into())),
                ])),
            )
            .map_err(error)?;
        assert_eq!(get("commit"), UiValue::String(generated.into()));
        assert_eq!(get("message"), UiValue::String(status_text.into()));
        life.render(&mut engine).map_err(error)?;
    }
    // Commit text belongs to the staged selection, not the currently previewed file.
    // Drive real lifecycle callbacks so automatic refresh and project-session restore
    // exercise the same invalidation path as interactive staging.
    let invoke = |engine: &RuntimeEngine,
                  life: &mut ScriptLifecycle,
                  name: &str,
                  payload: UiValue|
     -> Result<(), String> {
        let callback = engine.callback(&compiled, name).map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &callback, payload)
            .map_err(error)?;
        Ok(())
    };
    let file = |path: &str, index: &str, work: &str| {
        serde_json::json!({
            "path":path,"old_path":"","index":index,"work":work,"conflict":false
        })
    };
    let selection_snapshot = |root: &str, files: Vec<serde_json::Value>| {
        serde_json::json!({
            "root":root,"branch":"main","upstream":"","ahead":0,"behind":0,
            "merging":false,"files":files
        })
    };
    let selection_reply = |snapshot: serde_json::Value, generated: Option<&str>| {
        let mut reply = serde_json::json!({"ok":true,"message":"Selection check","snapshot":snapshot,"document":null});
        if let Some(message) = generated {
            reply["commit_message"] = message.into();
        }
        crate::bridge::to_ui(reply)
    };
    let staged = file("a.rs", "M", " ");
    let unstaged = file("b.rs", " ", "M");
    let root = "/alloy-test/commit-selection";
    let original = selection_snapshot(root, vec![staged.clone(), unstaged.clone()]);
    invoke(
        &engine,
        &mut life,
        "loaded",
        selection_reply(original.clone(), Some("previous generated message")),
    )?;
    for files in [
        vec![staged.clone(), unstaged.clone()],
        vec![unstaged.clone(), staged.clone()],
        vec![staged.clone(), unstaged.clone(), file("new.rs", "?", "?")],
    ] {
        invoke(
            &engine,
            &mut life,
            "loaded",
            selection_reply(selection_snapshot(root, files), None),
        )?;
        assert_eq!(
            get("commit"),
            UiValue::String("previous generated message".into()),
            "unchanged staging must retain the message"
        );
    }
    let changed = selection_snapshot(root, vec![staged.clone(), file("b.rs", "M", " ")]);
    invoke(
        &engine,
        &mut life,
        "loaded",
        selection_reply(changed.clone(), None),
    )?;
    assert_eq!(
        get("commit"),
        UiValue::String(String::new()),
        "external staging change must clear stale text"
    );
    invoke(
        &engine,
        &mut life,
        "loaded",
        selection_reply(original.clone(), Some("new generated message")),
    )?;
    assert_eq!(
        get("commit"),
        UiValue::String("new generated message".into()),
        "a new generation overrides invalidation in its own result"
    );
    let partial = selection_snapshot(root, vec![file("a.rs", "M", "M"), unstaged.clone()]);
    invoke(&engine, &mut life, "loaded", selection_reply(partial, None))?;
    assert_eq!(
        get("commit"),
        UiValue::String(String::new()),
        "full to partial inclusion must clear stale text"
    );
    for (action, payload) in [
        ("toggle_include", UiValue::String("a.rs".into())),
        (
            "toggle_group",
            UiValue::Array(vec![UiValue::String("a.rs".into())]),
        ),
        ("stage", UiValue::Null),
        ("unstage", UiValue::Null),
    ] {
        invoke(
            &engine,
            &mut life,
            "loaded",
            selection_reply(original.clone(), Some("stale message")),
        )?;
        invoke(&engine, &mut life, action, payload)?;
        assert_eq!(
            get("commit"),
            UiValue::String(String::new()),
            "{action} must clear text before Git responds"
        );
        assert_eq!(get("busy"), UiValue::Bool(true));
        invoke(
            &engine,
            &mut life,
            "failed",
            UiValue::String("simulated staging completion".into()),
        )?;
    }
    invoke(
        &engine,
        &mut life,
        "loaded",
        selection_reply(original.clone(), Some("project A message")),
    )?;
    let other = selection_snapshot("/alloy-test/commit-selection-other", vec![staged]);
    invoke(&engine, &mut life, "loaded", selection_reply(other, None))?;
    invoke(&engine, &mut life, "loaded", selection_reply(changed, None))?;
    assert_eq!(
        get("commit"),
        UiValue::String(String::new()),
        "project restore must reject a message for an older selection"
    );
    let tree = life.render(&mut engine).map_err(error)?;
    for (key, handler) in [
        ("ai-commit", "ai_commit"),
        ("ai-commit-push", "ai_commit_push"),
        ("ai-commit-tag", "ai_commit_tag"),
    ] {
        let button = node_with_key(tree, key).expect("all three commit buttons must be visible");
        assert_eq!(
            button
                .handler("click")
                .and_then(UiEventHandler::as_script)
                .unwrap()
                .name(),
            handler
        );
    }
    let actions = node_with_key(tree, "commit-actions").unwrap();
    for label in ["Commit", "Commit and Push", "Commit, Push & Tag"] {
        assert_eq!(text_occurrences(actions, label), 1);
    }
    assert!(node_with_key(tree, "ai-commit-more").is_none());
    // Audio uses native controls instead of the text editor, including deleted versions.
    let saved_doc = get("doc");
    let saved_draft = get("draft");
    let saved_audio = get("audio_status");
    let audio =
        serde_json::json!({"asset":"audio-ui-fixture","bytes":4096,"format":"MP3","error":""});
    for (left, right, expected_controls) in [
        (serde_json::Value::Null, audio.clone(), 1),
        (audio.clone(), audio.clone(), 2),
        (audio.clone(), serde_json::Value::Null, 1),
    ] {
        let doc = serde_json::json!({"path":"sample.mp3","added":false,"images":null,"audio":{"left":left,"right":right},"left":"","right":"","base":"","ours":"","theirs":"","exists":true,"editable":false,"note":"","conflict":false,"staged":false,"hunks":[],"index_source":null,"staged_hunks":null});
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "doc", crate::bridge::to_ui(doc))
            .map_err(error)?;
        runtime
            .borrow_mut()
            .component_state
            .set(&state_path, "draft", UiValue::String(String::new()))
            .map_err(error)?;
        let tree = life.render(&mut engine).map_err(error)?;
        assert_eq!(text_occurrences(tree, "Audio preview"), 1);
        assert_eq!(text_occurrences(tree, "Play"), expected_controls);
        assert_eq!(text_occurrences(tree, "Restart"), expected_controls);
    }
    for playing in [true, false] {
        runtime.borrow_mut().component_state.set(&state_path,"audio_status",crate::bridge::to_ui(serde_json::json!({"asset":"audio-ui-fixture","playing":playing,"position":65.0,"duration":125.0}))).map_err(error)?;
        let tree = life.render(&mut engine).map_err(error)?;
        assert_eq!(
            text_occurrences(tree, if playing { "Pause" } else { "Play" }),
            1
        );
        assert_eq!(text_occurrences(tree, "1:05 / 2:05"), 1);
    }
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "audio_status", saved_audio)
        .map_err(error)?;
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "doc", saved_doc)
        .map_err(error)?;
    runtime
        .borrow_mut()
        .component_state
        .set(&state_path, "draft", saved_draft)
        .map_err(error)?;
    if exercise_large_project {
        // Cover the reported 177-file workspace and the virtualization boundary.
        // Exercise the realized filename's click handler, not just its data.
        for count in [40, 41, 100, 177, 200, 201] {
            let snapshot = selection_snapshot(
                "/alloy-test/medium",
                (0..count)
                    .map(|i| file(&format!("src/file-{i}.rs"), "M", " "))
                    .collect(),
            );
            invoke(
                &engine,
                &mut life,
                "loaded",
                selection_reply(snapshot, None),
            )?;
            let started = std::time::Instant::now();
            let tree = life.render(&mut engine).map_err(error)?;
            if count == 40 {
                assert!(!matches!(
                    node_with_key(tree, "file-list").unwrap().kind(),
                    UiNodeKind::VirtualCollection { .. }
                ));
                assert_eq!(get("large_file_rows"), UiValue::Null);
                continue;
            }
            let spec = match node_with_key(tree, "file-list").unwrap().kind() {
                UiNodeKind::VirtualCollection { spec } => spec,
                _ => panic!("{count}-file repositories must virtualize their changed files"),
            };
            let id = spec.id.clone();
            assert!(spec.realized.len() < count);
            runtime.borrow().virtual_requests.request(id, [count]);
            life.realize_virtual_requests(&mut engine).map_err(error)?;
            let rows = match node_with_key(life.root().unwrap(), "file-list")
                .unwrap()
                .kind()
            {
                UiNodeKind::VirtualCollection { spec } => &spec.realized,
                _ => unreachable!(),
            };
            let path = format!("src/file-{}.rs", count - 1);
            let label =
                node_with_key(rows.get(&count).unwrap(), &format!("file-label-{path}")).unwrap();
            let callback = label
                .handler("click")
                .and_then(UiEventHandler::as_script)
                .unwrap()
                .clone();
            let _ = life
                .invoke_callback_transactional(&engine, &callback, UiValue::String(path.clone()))
                .map_err(error)?;
            assert_eq!(get("pending_path"), UiValue::String(path));
            assert_eq!(get("selecting"), UiValue::Bool(true));
            eprintln!(
                "{count}-file render, distant row and click: {:?}",
                started.elapsed()
            );
            invoke(
                &engine,
                &mut life,
                "filter_change",
                UiValue::String("absent".into()),
            )?;
            life.render(&mut engine).map_err(error)?;
            invoke(
                &engine,
                &mut life,
                "filter_change",
                UiValue::String(format!("file-{}.rs", count - 1)),
            )?;
            assert!(matches!(get("large_file_rows"), UiValue::Array(rows) if rows.len() == 2));
            life.render(&mut engine).map_err(error)?;
            invoke(
                &engine,
                &mut life,
                "collapse_group",
                UiValue::String("Changes".into()),
            )?;
            assert!(matches!(get("large_file_rows"), UiValue::Array(rows) if rows.len() == 1));
            life.render(&mut engine).map_err(error)?;
            invoke(
                &engine,
                &mut life,
                "selection_failed",
                UiValue::String("Simulated read completion".into()),
            )?;
            invoke(
                &engine,
                &mut life,
                "filter_change",
                UiValue::String(String::new()),
            )?;
            invoke(
                &engine,
                &mut life,
                "collapse_group",
                UiValue::String("Changes".into()),
            )?;
        }
        // Repaint between press/release must not discard a project choice. Use
        // the actual row binding, then complete a large repository transition.
        let projects = crate::bridge::to_ui(serde_json::json!({"projects":[{
            "root":"/alloy-test/large", "name":"large", "branch":"main", "upstream":"",
            "files":9868,"added":9868,"modified":0,"deleted":0,"staged":0,
            "conflicts":0,"ahead":0,"behind":0,"error":""
        }]}));
        invoke(&engine, &mut life, "projects_loaded", projects)?;
        invoke(&engine, &mut life, "projects_toggle", UiValue::Bool(true))?;
        let tree = life.render(&mut engine).map_err(error)?;
        let pointer = node_with_key(tree, "project-/alloy-test/large")
            .unwrap()
            .handler("pointer_up")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let pointer_event =
            |button| crate::bridge::to_ui(serde_json::json!({"button":button,"click_count":1}));
        let _ = life
            .invoke_callback_transactional(&engine, &pointer, pointer_event("right"))
            .map_err(error)?;
        assert_eq!(get("projects_open"), UiValue::Bool(true));
        life.render(&mut engine).map_err(error)?;
        let _ = life
            .invoke_callback_transactional(&engine, &pointer, pointer_event("left"))
            .map_err(error)?;
        assert_eq!(get("projects_open"), UiValue::Bool(false));
        assert_eq!(get("busy"), UiValue::Bool(true));
        let large = selection_snapshot(
            "/alloy-test/large",
            (0..9868)
                .map(|i| file(&format!("untracked/{i}.txt"), "?", "?"))
                .collect(),
        );
        invoke(&engine, &mut life, "loaded", selection_reply(large, None))?;
        assert_eq!(get("busy"), UiValue::Bool(false));
        let started = std::time::Instant::now();
        let tree = life.render(&mut engine).map_err(error)?;
        let spec = match node_with_key(tree, "file-list").unwrap().kind() {
            UiNodeKind::VirtualCollection { spec } => spec,
            _ => panic!("large repositories must virtualize their changed files"),
        };
        let id = spec.id.clone();
        assert!(
            spec.realized.len() < 100,
            "only visible rows should be built"
        );
        runtime
            .borrow()
            .virtual_requests
            .request(id.clone(), [0, 1, 9867, 9868]);
        life.realize_virtual_requests(&mut engine).map_err(error)?;
        eprintln!(
            "9,868-file project render and distant row realization: {:?}",
            started.elapsed()
        );
        let rows = match node_with_key(life.root().unwrap(), "file-list")
            .unwrap()
            .kind()
        {
            UiNodeKind::VirtualCollection { spec } => &spec.realized,
            _ => unreachable!(),
        };
        for index in [0, 1, 9867, 9868] {
            assert!(rows.contains_key(&index));
        }
        invoke(
            &engine,
            &mut life,
            "filter_change",
            UiValue::String("9867.txt".into()),
        )?;
        assert!(
            matches!(get("large_file_rows"),UiValue::Array(rows) if rows.len()==2),
            "filtering must rebuild the virtual data"
        );
        invoke(
            &engine,
            &mut life,
            "collapse_group",
            UiValue::String("Unversioned Files".into()),
        )?;
        assert!(
            matches!(get("large_file_rows"),UiValue::Array(rows) if rows.len()==1),
            "folding must hide file rows"
        );
        invoke(
            &engine,
            &mut life,
            "project_choose",
            UiValue::String("/alloy-test/small".into()),
        )?;
        assert_eq!(
            get("busy"),
            UiValue::Bool(true),
            "large projects must allow another project switch"
        );
        invoke(
            &engine,
            &mut life,
            "failed",
            UiValue::String("Simulated open failure".into()),
        )?;
        assert_eq!(
            get("busy"),
            UiValue::Bool(false),
            "an open failure must permit retry"
        );

        let dir = tempfile::tempdir().map_err(error)?;
        alloy::git::run(dir.path(), &["init", "-b", "main"], None)?;
        std::fs::create_dir(dir.path().join("src")).map_err(error)?;
        std::fs::write(dir.path().join("src/main.rs"), "fn main() {}\n").map_err(error)?;
        std::fs::write(dir.path().join(".git/info/exclude"), "/src/main.rs\n").map_err(error)?;
        std::fs::write(dir.path().join("README.md"), "").map_err(error)?;
        let repo = alloy::git::Repository::open(dir.path().to_str().unwrap())?;
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(".", dir.path().join("loop")).map_err(error)?;
            assert!(repo.directory_entries("loop").is_err());
        }
        assert!(repo.directory_entries(".git").is_err());
        assert!(repo.directory_entries("..").is_err());
        invoke(
            &engine,
            &mut life,
            "loaded",
            crate::bridge::to_ui(serde_json::json!({
                "ok":true, "message":"Tree check", "snapshot":repo.snapshot()?, "document":null
            })),
        )?;
        let wait_for_tree =
            |engine: &RuntimeEngine, life: &ScriptLifecycle| -> Result<(), String> {
                let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
                loop {
                    let deliveries = runtime.borrow_mut().tasks.drain(life.generation());
                    for delivery in deliveries {
                        if matches!(
                            delivery.callback.name(),
                            "tree_loaded"
                                | "tree_failed"
                                | "tree_preview_loaded"
                                | "tree_preview_failed"
                        ) {
                            let _ = life
                                .invoke_async_delivery(engine, delivery)
                                .map_err(error)?;
                            return Ok(());
                        }
                    }
                    if std::time::Instant::now() >= deadline {
                        return Err("Timed out reading the repository tree".into());
                    }
                    std::thread::sleep(std::time::Duration::from_millis(5));
                }
            };
        let tree = life.render(&mut engine).map_err(error)?;
        let toggle = node_with_key(tree, "repository-tree")
            .unwrap()
            .handler("click")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let _ = life
            .invoke_callback_transactional(&engine, &toggle, UiValue::Null)
            .map_err(error)?;
        wait_for_tree(&engine, &life)?;
        let keys = |tree: &UiNode| {
            let UiNodeKind::VirtualCollection { spec } =
                node_with_key(tree, "tree-list").unwrap().kind()
            else {
                panic!("repository tree must use a virtual list");
            };
            let VirtualCollectionData::Values(rows) = &spec.data else {
                unreachable!();
            };
            rows.iter()
                .map(|row| match row {
                    UiValue::Map(fields) => match &fields["key"] {
                        UiValue::String(key) => key.clone(),
                        _ => unreachable!(),
                    },
                    _ => unreachable!(),
                })
                .collect::<Vec<_>>()
        };
        let tree = life.render(&mut engine).map_err(error)?;
        let root_keys = keys(tree);
        assert_eq!(root_keys.first().unwrap(), "tree-entry-src");
        assert!(root_keys.contains(&"tree-entry-README.md".into()));
        assert!(!root_keys.contains(&"tree-entry-.git".into()));
        let expand = node_with_key(tree, "tree-entry-src")
            .unwrap()
            .handler("click")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let folder = UiValue::String("src".into());
        let _ = life
            .invoke_callback_transactional(&engine, &expand, folder.clone())
            .map_err(error)?;
        wait_for_tree(&engine, &life)?;
        let tree = life.render(&mut engine).map_err(error)?;
        assert_eq!(keys(tree)[1], "tree-entry-src/main.rs");
        let UiNodeKind::VirtualCollection { spec } =
            node_with_key(tree, "tree-list").unwrap().kind()
        else {
            unreachable!();
        };
        runtime
            .borrow()
            .virtual_requests
            .request(spec.id.clone(), [1]);
        life.realize_virtual_requests(&mut engine).map_err(error)?;
        let open_file = node_with_key(life.root().unwrap(), "tree-entry-src/main.rs")
            .unwrap()
            .handler("click")
            .and_then(UiEventHandler::as_script)
            .unwrap()
            .clone();
        let _ = life
            .invoke_callback_transactional(
                &engine,
                &open_file,
                UiValue::String("src/main.rs".into()),
            )
            .map_err(error)?;
        wait_for_tree(&engine, &life)?;
        let UiValue::Map(preview) = get("tree_document") else {
            panic!(
                "Ignored working-tree file did not open: {:?}",
                get("tree_preview_error")
            );
        };
        assert_eq!(preview["right"], UiValue::String("fn main() {}\n".into()));
        assert_eq!(get("doc"), UiValue::Null);
        assert!(
            node_with_key(
                life.render(&mut engine).map_err(error)?,
                "tree-file-preview"
            )
            .is_some()
        );
        invoke(&engine, &mut life, "tree_expand", folder)?;
        assert_eq!(keys(life.render(&mut engine).map_err(error)?), root_keys);
        invoke(&engine, &mut life, "refresh", UiValue::Null)?;
        invoke(&engine, &mut life, "tree_toggle", UiValue::Null)?;
        wait_for_tree(&engine, &life)?;
        assert!(!matches!(get("tree_mode"), UiValue::Bool(true)));
        assert_eq!(get("tree_folders"), UiValue::Map(BTreeMap::new()));
    }
    Ok(())
}
fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

fn find_node<'a>(node: &'a UiNode, key: &str) -> Option<&'a UiNode> {
    if node.key().is_some_and(|k| k.as_str() == key) {
        return Some(node);
    }
    match node.kind() {
        UiNodeKind::Box { children } | UiNodeKind::Fragment { children } => {
            children.iter().find_map(|n| find_node(n, key))
        }
        _ => None,
    }
}

fn node_with_key<'a>(node: &'a UiNode, key: &str) -> Option<&'a UiNode> {
    if node.key().is_some_and(|value| value.as_str() == key) {
        return Some(node);
    }
    match node.kind() {
        UiNodeKind::Box { children } | UiNodeKind::Fragment { children } => {
            children.iter().find_map(|child| node_with_key(child, key))
        }
        UiNodeKind::Overlay {
            trigger, content, ..
        } => node_with_key(trigger, key).or_else(|| node_with_key(content, key)),
        UiNodeKind::Layer { content, .. } => node_with_key(content, key),
        UiNodeKind::VirtualCollection { spec } => spec
            .realized
            .values()
            .find_map(|child| node_with_key(child, key)),
        _ => None,
    }
}

fn text_occurrences(node: &UiNode, value: &str) -> usize {
    match node.kind() {
        UiNodeKind::Text { text } => usize::from(text.as_str() == value),
        UiNodeKind::Box { children } | UiNodeKind::Fragment { children } => children
            .iter()
            .map(|child| text_occurrences(child, value))
            .sum(),
        UiNodeKind::Overlay {
            trigger, content, ..
        } => text_occurrences(trigger, value) + text_occurrences(content, value),
        UiNodeKind::Layer { content, .. } => text_occurrences(content, value),
        _ => 0,
    }
}

fn overlay_count(node: &UiNode) -> usize {
    match node.kind() {
        UiNodeKind::Box { children } | UiNodeKind::Fragment { children } => {
            children.iter().map(overlay_count).sum()
        }
        UiNodeKind::Overlay {
            trigger, content, ..
        } => 1 + overlay_count(trigger) + overlay_count(content),
        UiNodeKind::Layer { content, .. } => overlay_count(content),
        UiNodeKind::VirtualCollection { spec } => spec.realized.values().map(overlay_count).sum(),
        _ => 0,
    }
}

#[cfg(test)]
mod commit_cancel_tests {
    use super::*;

    #[test]
    fn all_three_commit_buttons_show_cancel_and_recover_after_cancel() {
        let sources = EmbeddedScriptSource::new(
            gpui_rhai_registry::BUNDLED_COMPONENT_SOURCES_BY_ID
                .iter()
                .map(|(id, source)| (ModuleId::parse(*id).unwrap(), (*source).to_string()))
                .chain(std::iter::once((
                    ModuleId::parse("components/watch_timer").unwrap(),
                    include_str!("../ui/watch_timer.rhai").to_string(),
                )))
                .collect(),
        );
        let mut engine = RuntimeEngine::new();
        engine.set_module_resolver(RestrictedModuleResolver::from_source(&sources).unwrap());
        let compiled = engine
            .compile_self_contained_named("main", include_str!("../ui/main.rhai"))
            .unwrap();
        let schema = engine.root_state_schema(&compiled).unwrap();
        let theme_variants: Vec<_> = alloy::themes::all_theme_sources()
            .into_iter()
            .map(|(name, source)| load_theme_source(engine.engine(), &name, &source))
            .collect::<Result<Vec<_>, _>>()
            .unwrap();
        let mut runtime = UiRuntimeState::new();
        runtime
            .assets
            .register(
                "app",
                InMemoryAssetProvider::new(crate::ui_assets().into_iter().collect()),
            )
            .unwrap();
        runtime.theme = Some(
            ThemeManager::from_variants(theme_variants, ThemeSelection::new("Default", "Dark"))
                .unwrap(),
        );
        runtime.windows.register_open("main").unwrap();

        let dir = tempfile::tempdir().unwrap();
        let root = dir.path().to_string_lossy().into_owned();
        let snapshot = serde_json::json!({
            "root": root,
            "branch": "main",
            "merging": false,
            "files": [{
                "path": "a.txt",
                "old_path": "",
                "index": "M",
                "work": " ",
                "conflict": false
            }]
        });
        let fixture = serde_json::json!({
            "ok": true,
            "message": "Loaded",
            "snapshot": snapshot,
            "document": null,
            "committed_paths": []
        });
        crate::bridge::GitExtension {
            initial: String::new(),
            fixture: Some(fixture),
            gate: Arc::new(Mutex::new(())),
            menu_actions: None,
        }
        .configure_runtime(&mut runtime)
        .unwrap();
        AppManifest::new(ModuleId::parse("main").unwrap())
            .with_capability("alloy.boot", "*")
            .unwrap()
            .with_capability("alloy.git", "*")
            .unwrap()
            .with_capability("alloy.audio", "*")
            .unwrap()
            .with_capability("alloy.awake", "*")
            .unwrap()
            .with_capability("alloy.theme", "*")
            .unwrap()
            .with_capability("alloy.menu", "*")
            .unwrap()
            .with_capability("alloy.update", "*")
            .unwrap()
            .with_capability("alloy.clipboard", "*")
            .unwrap()
            .activate(&mut runtime.capabilities)
            .unwrap();

        let runtime = Rc::new(RefCell::new(runtime));
        let state_path = ComponentInstancePath::root("View", "main");
        let mut life = ScriptLifecycle::new(
            compiled.clone(),
            runtime.clone(),
            state_path.clone(),
            Some("main".into()),
            BTreeMap::new(),
            &schema,
        )
        .unwrap()
        .with_view_id("main");
        life.start(&mut engine).unwrap();

        for (button_key, expected_label) in [
            ("ai-commit", "AI 提交中…"),
            ("ai-commit-push", "AI 提交并推送中…"),
            ("ai-commit-tag", "AI 提交、推送并打标签中…"),
        ] {
            let tree = life.render(&mut engine).unwrap();
            let btn = node_with_key(tree, button_key).expect("commit button must exist");
            let click = btn
                .handler("click")
                .and_then(UiEventHandler::as_script)
                .unwrap()
                .clone();
            let _ = life
                .invoke_callback_transactional(&engine, &click, UiValue::Null)
                .unwrap();

            // While committing, the 3 buttons are replaced by status text + Cancel button.
            let tree = life.render(&mut engine).unwrap();
            assert!(node_with_key(tree, "ai-commit").is_none());
            let actions = node_with_key(tree, "commit-actions").unwrap();
            assert_eq!(text_occurrences(actions, expected_label), 1);
            let cancel_btn = node_with_key(tree, "ai-commit-cancel")
                .expect("cancel button must appear while committing");
            assert_eq!(
                cancel_btn.attributes().get("disabled"),
                Some(&UiValue::Bool(false)),
                "cancel button must be clickable"
            );
            assert_eq!(
                cancel_btn
                    .handler("click")
                    .and_then(UiEventHandler::as_script)
                    .unwrap()
                    .name(),
                "cancel_commit"
            );

            // Clicking Cancel switches to cancelling state and disables the button.
            let cancel_click = cancel_btn
                .handler("click")
                .and_then(UiEventHandler::as_script)
                .unwrap()
                .clone();
            let _ = life
                .invoke_callback_transactional(&engine, &cancel_click, UiValue::Null)
                .unwrap();
            let tree = life.render(&mut engine).unwrap();
            let cancel_btn = node_with_key(tree, "ai-commit-cancel").unwrap();
            assert_eq!(
                cancel_btn.attributes().get("disabled"),
                Some(&UiValue::Bool(true)),
                "cancel button must disable while cancelling"
            );
            assert_eq!(text_occurrences(cancel_btn, "正在取消…"), 1);

            // Receiving the cancelled result restores all 3 commit buttons with no error banner.
            let cb = engine.callback(&compiled, "ai_finished").unwrap();
            let _ = life
                .invoke_callback_transactional(
                    &engine,
                    &cb,
                    crate::bridge::to_ui(serde_json::json!({
                        "ok": true,
                        "cancelled": true,
                        "committed": false,
                        "message": "已取消提交",
                        "snapshot": snapshot,
                        "document": null
                    })),
                )
                .unwrap();
            let err = runtime
                .borrow()
                .component_state
                .get(&state_path, "operation_error")
                .cloned()
                .unwrap();
            assert_eq!(err, UiValue::String(String::new()));
            let tree = life.render(&mut engine).unwrap();
            assert!(node_with_key(tree, "ai-commit").is_some());
            assert!(node_with_key(tree, "ai-commit-push").is_some());
            assert!(node_with_key(tree, "ai-commit-tag").is_some());
            assert!(node_with_key(tree, "ai-commit-cancel").is_none());
        }
    }
}
