import "components/context_menu" as context_menu;
import "components/menu" as menu;
import "components/tooltip" as tooltip;
import "components/watch_timer" as watch_timer;
import "components/input" as input;
import "components/select" as select;
import "components/textarea" as textarea;
import "components/diff_viewer" as diff;
import "components/code_viewer" as code;

fn string_field(value) { #{ schema: #{ type: "string" }, "default": #{ type: "string", value: value } } }
fn bool_field(value) { #{ schema: #{ type: "bool" }, "default": #{ type: "bool", value: value } } }
fn state_schema() { #{ fields: #{
    watch_epoch: #{schema:#{type:"integer"}, "default":#{type:"integer",value:0}},
    watch_seen: #{schema:#{type:"integer"}, "default":#{type:"integer",value:0}},
    watch_pending: bool_field(false), watch_deferred: bool_field(false), watch_root: string_field(""),
    awake_enabled: bool_field(false), awake_active: bool_field(false), awake_detail: string_field("勾选后，在 Codex、Kimi、OpenCode 或 Claude Code 工作时保持系统和屏幕唤醒，防止闲置熄屏后自动锁屏。"),
    awake_open: bool_field(false), awake_error: string_field(""),
    awake_agents: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    app_version: string_field(""),
    root: string_field(""), url: string_field(""), filter: string_field(""), message: string_field("Opening Alloy…"), commit: string_field(""),
    draft: string_field(""), mode: string_field("split"), tab: string_field("work"), confirm: string_field(""),
    hide_unchanged: bool_field(true), mode_open: bool_field(false), whitespace_open: bool_field(false), whitespace: string_field("exact"),
    open_tabs: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    summaries_pending: bool_field(false), summaries_error: string_field(""),
    large_file_rows: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    project_rows: #{schema:#{type:"ui_value"}, "default":#{type:"array",value:[]}},
    projects_open: bool_field(false), projects_loading: bool_field(false), add_project: bool_field(false), add_project_path: string_field(""),
    acp_page_open: bool_field(false), acp_select_open: bool_field(false),
    theme_id: string_field("dark"), preview_theme_id: string_field(""),
    themes: #{ schema: #{ type: "ui_value" }, "default": #{ type: "array", value: [] } },
    acp_agents: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    direct_models: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    selected_model: string_field(""), registration_type: string_field("acp"),
    model_protocol: string_field("openai_chat"), model_protocol_open: bool_field(false), model_base_url: string_field(""), model_id: string_field(""), model_api_key: string_field(""),
    selected_acp: string_field("Xiaoli"), acp_new_name: string_field(""), acp_new_command: string_field(""), acp_clear_new_fields: bool_field(false), acp_message: string_field(""),
    pre_commit_enabled: bool_field(true), pre_commit_rust: bool_field(true), pre_commit_go: bool_field(true), pre_commit_js: bool_field(true),
    pre_commit_repo_commands: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    pre_commit_repo_cmd_input: string_field(""),
    projects: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    project_sessions: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    selecting: bool_field(false), pending_path: string_field(""), pending_staged: bool_field(false),
    selection_id: #{ schema: #{ type: "ui_value" }, "default": #{ type: "integer", value: 0 } },
    sidebar_visible: bool_field(true), palette: string_field(""), palette_query: string_field(""),
    focus_commit_id: #{ schema: #{ type: "ui_value" }, "default": #{ type: "integer", value: 0 } },
    focus_filter_id: #{ schema: #{ type: "ui_value" }, "default": #{ type: "integer", value: 0 } },
    focus_editor_id: #{ schema: #{ type: "ui_value" }, "default": #{ type: "integer", value: 0 } },
    shortcuts: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    advanced: bool_field(false), image_actual: bool_field(false), svg_source: string_field(""),
    wire_selection: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    wire_sequence: #{schema:#{type:"integer"}, "default":#{type:"integer",value:0}},
    audio_status: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    partial: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    included: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    collapsed: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    tag: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    tag_choice: string_field(""),
    log_mode: bool_field(false), history_more: bool_field(false), history_selected: string_field(""), history_file: string_field(""),
    history_commits: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    history_details: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    history_doc: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    tree_mode: bool_field(false),
    tree_epoch: #{schema:#{type:"integer"}, "default":#{type:"integer",value:0}},
    tree_folders: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    tree_preview_id: #{schema:#{type:"integer"}, "default":#{type:"integer",value:0}},
    tree_file: string_field(""), tree_preview_error: string_field(""),
    tree_document: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    file_menu: string_field(""), file_menu_anchor: #{schema:#{type:"ui_value"}, "default":#{type:"null"}}, rollback_path: string_field(""), delete_path: string_field(""),
    committed_paths: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    operation_error: string_field(""), operation_error_copied: bool_field(false),
    copied_path: string_field(""),
    sensitive_review: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    committing_repos: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    commit_results: #{schema:#{type:"ui_value"}, "default":#{type:"null"}},
    busy: bool_field(false), ai_running: bool_field(false), editor: bool_field(false), base_view: bool_field(false),
    snapshot: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } },
    doc: #{ schema: #{ type: "ui_value" }, "default": #{ type: "null" } }
} } }
fn committing_map(ctx) { let m = ctx.get_state("committing_repos"); if m == () { #{} } else { m } }
fn commit_result_map(ctx) { let m = ctx.get_state("commit_results"); if m == () { #{} } else { m } }
fn repo_committing(ctx, root) { if root == "" { return false; } let m = committing_map(ctx); root in m && m[root] != () }
fn active_commit_info(ctx) { let s = ctx.get_state("snapshot"); if s == () || s.root == "" { return (); } let m = committing_map(ctx); if s.root in m { m[s.root] } else { () } }
fn active_committing(ctx) { active_commit_info(ctx) != () }
fn has_committing_repos(ctx) { let m = committing_map(ctx); for k in m.keys() { if m[k] != () { return true; } } false }
fn active_busy(ctx) { ctx.get_state("busy") || active_committing(ctx) }
fn update_project_overview(ctx, overview) {
    if overview == () { return; }
    let projects = project_list(ctx);
    let found = false;
    for i in 0..projects.len() {
        if projects[i].root == overview.root { projects[i] = overview; found = true; }
    }
    if !found { projects.push(overview); }
    set_projects(ctx, projects);
}
fn dirty(ctx) { let d = ctx.get_state("doc"); d != () && ctx.get_state("draft") != d.right }
fn status(ctx, message) { ctx.set_state("message", message); }
fn set_error(ctx, message) { ctx.set_state("operation_error", message); ctx.set_state("operation_error_copied", false); }
fn failed(ctx, error) { ctx.set_state("busy", false); set_error(ctx, `${error}`); status(ctx, `${error}`); }
fn dismiss_error(ctx,payload) {set_error(ctx,"");}
fn copy_error(ctx, payload) {
    let message = ctx.get_state("operation_error");
    if message == "" { return; }
    try {
        ctx.call_capability("alloy.clipboard", "write", message);
        ctx.set_state("operation_error_copied", true);
        status(ctx, "已复制错误明细到剪贴板");
    } catch (error) {
        status(ctx, `复制失败：${error}`);
    }
}
fn copy_file_path(ctx, path) {
    if path == "" { return; }
    try {
        ctx.call_capability("alloy.clipboard", "write", path);
        ctx.set_state("copied_path", path);
        status(ctx, `已复制路径：${path}`);
    } catch (error) {
        status(ctx, `复制失败：${error}`);
    }
}
fn prepare_images(ctx, document) {
    if document == () || document.images == () { return document; }
    for side in ["left", "right"] {
        let preview = document.images[side];
        if preview != () && preview.error == "" {
            try { ctx.load_image(asset(preview.asset)); }
            catch (error) { document.images[side].error = `${error}`; }
            if "wiring" in preview && preview.wiring != () {
                try { ctx.load_image(asset(preview.wiring.muted_asset)); }
                catch (ignored) { document.images[side].wiring = (); }
            }
        }
    }
    document
}
fn image_source_available(d) { d.images != () && d.images.source_available }
fn show_image_preview(ctx, d, key) {
    d.images != () && !(image_source_available(d) && ctx.get_state("svg_source") == key)
}
fn toggle_image_source(ctx, key) {
    ctx.set_state("svg_source", if ctx.get_state("svg_source") == key { "" } else { key });
}
fn image_source_button(ctx, d, key) {
    button(ctx, if show_image_preview(ctx,d,key) { "Show Source" } else { "Show Preview" }, Fn("toggle_image_source"), key, true)
}
// Compare staged file membership and full/partial inclusion independently of file order.
fn commit_selection(snapshot) {
    let selected = #{};
    if snapshot != () {for file in snapshot.files {
        if file.index != " " && file.index != "?" && !file.conflict {
            selected[file.path] = #{index:file.index,old_path:file.old_path,full:file.work == " "};
        }
    }}
    selected
}
fn loaded(ctx, result) {
    let prior=ctx.get_state("snapshot");
    let entering_merge=result.snapshot != () && result.snapshot.merging && (prior==() || !prior.merging);
    if "document" in result {
        result.document = prepare_images(ctx, result.document);
        if !ctx.get_state("log_mode") && !ctx.get_state("tree_mode") {audio_sync(ctx,result.document);}
    }
    if !ctx.get_state("ai_running") {ctx.set_state("busy", false);}
    let did_commit = "committed" in result && result.committed;
    if "cancelled" in result && result.cancelled && !did_commit { status(ctx, result.message); return; }
    status(ctx, result.message);
    if !result.ok {set_error(ctx,result.message);}
    if "sensitive_review" in result {ctx.set_state("sensitive_review",result.sensitive_review);ctx.set_state("confirm","sensitive-commit");}
    if "tag_retry" in result { ctx.set_state("tag",result.tag_retry); ctx.set_state("confirm","tag-retry"); }
    if "overview" in result { update_project_overview(ctx, result.overview); }
    let switched = false;
    if result.snapshot != () {
        ctx.set_state("file_menu", "");
        if "committed_paths" in result { ctx.set_state("committed_paths",result.committed_paths); }
        let previous_snapshot = ctx.get_state("snapshot");
        switched = previous_snapshot == () || previous_snapshot.root != result.snapshot.root;
        if switched {
            tree_close(ctx);
            ctx.set_state("svg_source", "");
            ctx.set_state("wire_selection", ());
            ctx.set_state("log_mode",false);ctx.set_state("history_commits",[]);ctx.set_state("history_details",());ctx.set_state("history_doc",());ctx.set_state("history_file","");ctx.set_state("history_selected","");ctx.set_state("history_more",false);
            let sessions = ctx.get_state("project_sessions"); if sessions == () { sessions = #{}; }
            if previous_snapshot != () { sessions[previous_snapshot.root] = #{commit:ctx.get_state("commit"),filter:ctx.get_state("filter"),selection:commit_selection(previous_snapshot)}; }
            let saved = if result.snapshot.root in sessions {sessions[result.snapshot.root]} else {#{commit:"",filter:"",selection:#{}}};
            ctx.set_state("commit",if result.snapshot.merging || saved.selection == commit_selection(result.snapshot) {saved.commit} else {""}); ctx.set_state("filter",saved.filter); ctx.set_state("project_sessions",sessions);
            ctx.set_state("included",#{}); ctx.set_state("collapsed",#{}); ctx.set_state("editor",false); ctx.set_state("base_view",false);
        }
        if !switched && !result.snapshot.merging && commit_selection(previous_snapshot) != commit_selection(result.snapshot) {
            ctx.set_state("commit", "");
        }
        let current = #{}; let mixed = #{};
        if switched {ctx.set_state("open_tabs",[]);}
        for file in result.snapshot.files {
            let staged = file.index != " " && file.index != "?" && !file.conflict;
            current[file.path] = staged && file.work == " ";
            if staged && file.work != " " {mixed[file.path]=true;}
        }
        ctx.set_state("partial",mixed); ctx.set_state("included",current); ctx.set_state("snapshot",result.snapshot);sync_file_rows(ctx);
    }
    if "commit_message" in result && result.commit_message != () {ctx.set_state("commit",result.commit_message);}
    if "merge_message" in result && result.merge_message != () && (entering_merge || ctx.get_state("commit")=="") {ctx.set_state("commit",result.merge_message);}
    if result.snapshot != () && result.snapshot.merging && conflict_count(result.snapshot)>0 {ctx.set_state("log_mode",false);ctx.set_state("sidebar_visible",true);}
    if !result.ok {
        if !dirty(ctx) && result.document != () {
            ctx.set_state("doc", result.document); ctx.set_state("draft", result.document.right);
            ctx.set_state("editor", result.document.conflict); ctx.set_state("tab", "work");
        }
        return;
    }
    if "draft" in result { ctx.set_state("draft", result.draft); return; }
    let previous = ctx.get_state("doc");
    ctx.set_state("doc", result.document);
    if result.document != () { let tabs = opened(ctx); if !tabs.contains(result.document.path) { tabs.push(result.document.path); ctx.set_state("open_tabs", tabs); } }
    ctx.set_state("confirm", "");
    if result.ok && result.snapshot != () { ctx.set_state("add_project",false); }
    if result.snapshot != () { ctx.set_state("root", result.snapshot.root); }
    if result.document != () { ctx.set_state("draft", result.document.right); ctx.set_state("tab", if result.document.staged {"staged"} else {"work"}); if previous == () || previous.path != result.document.path { ctx.set_state("editor", result.document.conflict); } }
    else { ctx.set_state("draft", ""); }
    if "tag_preview" in result { ctx.set_state("tag",result.tag_preview); ctx.set_state("confirm","tag"); }
    if "tagged" in result { ctx.set_state("tag",()); ctx.set_state("tag_choice",""); }
    if switched && result.snapshot != () {
        let root = result.snapshot.root;
        let results = commit_result_map(ctx);
        if root in results && results[root] != () {
            let pending = results[root];
            results[root] = ();
            ctx.set_state("commit_results", results);
            status(ctx, pending.message);
            if !pending.ok { set_error(ctx, pending.message); } else { set_error(ctx, ""); }
            if pending.sensitive_review != () { ctx.set_state("sensitive_review", pending.sensitive_review); ctx.set_state("confirm", "sensitive-commit"); }
            if pending.tag_retry != () { ctx.set_state("tag", pending.tag_retry); ctx.set_state("confirm", "tag-retry"); }
            if pending.commit_message != () && !pending.committed { ctx.set_state("commit", pending.commit_message); }
        } else if repo_committing(ctx, root) {
            let info = committing_map(ctx)[root];
            status(ctx, if "cancelling" in info && info.cancelling { "正在取消提交…" } else { `${info.label}（可切换其他项目）` });
        }
    }
}
fn request(ctx, op, extra) {
    watch_invalidate(ctx);
    if ctx.get_state("selecting") { return; }
    let is_commit = op == "commit" || op == "ai_commit";
    if is_commit {
        if ctx.get_state("busy") { return; }
    } else if op == "open" {
        if ctx.get_state("busy") { return; }
    } else {
        if active_busy(ctx) { return; }
    }
    let d = ctx.get_state("doc");
    let active = ctx.get_state("snapshot");
    let repo_root = if op == "open" || op == "clone" || active == () { ctx.get_state("root") } else { active.root };
    if "root" in extra && extra.root != () && extra.root != "" { repo_root = extra.root; }
    if is_commit && repo_committing(ctx, repo_root) { return; }
    let data = #{ op: op, root: repo_root, path: if d == () { "" } else { d.path }, staged: ctx.get_state("tab") == "staged" };
    for key in extra.keys() { data[key] = extra[key]; }
    // Clear immediately when a staging change starts, including changing blocks in
    // an already selected file; waiting for Git's reply leaves stale text visible.
    if active != () && !active.merging && ["stage_paths","stage_hunks","stage","unstage"].contains(op) {
        ctx.set_state("commit", "");
    }
    set_error(ctx,"");
    if is_commit {
        let action = if "after_commit" in extra { extra.after_commit } else { "commit" };
        let label = if op == "ai_commit" {
            if action == "tag" { "AI 提交、推送并打标签中…" }
            else if action == "push" { "AI 提交并推送中…" }
            else { "AI 提交中…" }
        } else { "提交中…" };
        let map = committing_map(ctx);
        map[repo_root] = #{ op: op, action: action, label: label, cancelling: false };
        ctx.set_state("committing_repos", map);
        let results = commit_result_map(ctx);
        if repo_root in results { results[repo_root] = (); ctx.set_state("commit_results", results); }
        sync_update_guard(ctx);
        status(ctx, `${label}（可切换其他项目）`);
        ctx.start_task("alloy.git", "execute", data, Fn("commit_finished").curry(repo_root, op), Fn("commit_failed").curry(repo_root, op));
        return;
    }
    ctx.set_state("busy", true); sync_update_guard(ctx);status(ctx, `${op}…`);
    ctx.start_task("alloy.git", "execute", data, Fn("loaded"), Fn("failed"));
}
fn navigation_blocked(ctx) {ctx.get_state("busy") && !ctx.get_state("ai_running")}
fn ai_failed(ctx,error) {ctx.set_state("ai_running",false);failed(ctx,error);}
fn ai_finished(ctx,result) {
    let root = if result.snapshot != () { result.snapshot.root } else { let s = ctx.get_state("snapshot"); if s != () { s.root } else { "" } };
    ctx.set_state("ai_running",false);
    commit_finished(root, "ai_commit", ctx, result);
}
fn commit_failed(repo_root, op, ctx, error) {
    let map = committing_map(ctx);
    map[repo_root] = ();
    ctx.set_state("committing_repos", map);
    sync_update_guard(ctx);
    let active = ctx.get_state("snapshot");
    let msg = `${error}`;
    if active != () && active.root == repo_root {
        set_error(ctx, msg);
        status(ctx, msg);
    } else {
        let results = commit_result_map(ctx);
        results[repo_root] = #{ ok: false, message: msg, sensitive_review: (), tag_retry: (), commit_message: (), committed: false };
        ctx.set_state("commit_results", results);
        status(ctx, `后台提交失败：${file_name(repo_root)} · ${msg}`);
    }
}
fn commit_finished(repo_root, op, ctx, result) {
    let map = committing_map(ctx);
    if repo_root != "" && repo_root in map {
        map[repo_root] = ();
        ctx.set_state("committing_repos", map);
    }
    if "overview" in result { update_project_overview(ctx, result.overview); }
    sync_update_guard(ctx);
    let active = ctx.get_state("snapshot");
    let is_active = active != () && (repo_root == "" || active.root == repo_root);
    let did_commit = if "committed" in result { result.committed } else { result.ok };
    let was_cancelled = "cancelled" in result && result.cancelled;
    if !is_active {
        let sessions = ctx.get_state("project_sessions"); if sessions == () { sessions = #{}; }
        let saved = if repo_root in sessions { sessions[repo_root] } else { #{commit:"",filter:"",selection:#{}} };
        if did_commit { saved.commit = ""; }
        else if "commit_message" in result && result.commit_message != () { saved.commit = result.commit_message; }
        sessions[repo_root] = saved;
        ctx.set_state("project_sessions", sessions);
        let results = commit_result_map(ctx);
        results[repo_root] = #{
            ok: result.ok,
            message: result.message,
            sensitive_review: if "sensitive_review" in result { result.sensitive_review } else { () },
            tag_retry: if "tag_retry" in result { result.tag_retry } else { () },
            commit_message: if "commit_message" in result { result.commit_message } else { () },
            committed: did_commit
        };
        ctx.set_state("commit_results", results);
        let prefix = if was_cancelled { "后台提交已取消" } else if result.ok { "后台提交完成" } else { "后台提交失败" };
        status(ctx, `${prefix}：${file_name(repo_root)} · ${result.message}`);
        return;
    }
    if was_cancelled && !did_commit {
        set_error(ctx, "");
        status(ctx, result.message);
        return;
    }
    let current=ctx.get_state("doc");
    let path=if ctx.get_state("selecting") {ctx.get_state("pending_path")} else if current!=() {current.path} else {""};
    let staged=if ctx.get_state("selecting") {ctx.get_state("pending_staged")} else {ctx.get_state("tab")=="staged"};
    let keep=false;
    if op == "ai_commit" && result.snapshot!=() {for file in result.snapshot.files {if file.path==path {keep=true;}}}
    if op == "ai_commit" {
        ctx.set_state("selection_id",ctx.get_state("selection_id")+1);
        ctx.set_state("selecting",false);ctx.set_state("pending_path","");
        if keep {result.document=current;}
    }
    loaded(ctx,result);
    if did_commit && !("commit_message" in result && result.commit_message != ()) {
        ctx.set_state("commit", "");
    }
    if op == "ai_commit" && keep && !("sensitive_review" in result) && !("tag_retry" in result) {load_selection(ctx,path,staged);}
}
fn sync_update_guard(ctx) {
 let s=ctx.get_state("snapshot");
 let blocked=watch_blocked(ctx);
 ctx.call_capability("alloy.update","guard",#{blocked:blocked || has_committing_repos(ctx) || (s!=() && s.merging)});
 if !blocked && ctx.get_state("watch_deferred") && !ctx.get_state("watch_pending") {
  watch_trigger(ctx,ctx.get_state("watch_seen")+1);
 }
}
fn watch_invalidate(ctx) {ctx.set_state("watch_epoch",ctx.get_state("watch_epoch")+1);}
fn watch_blocked(ctx) {active_busy(ctx) || ctx.get_state("selecting") || dirty(ctx) || ctx.get_state("confirm") != ""}
fn watch_trigger(ctx,revision) {
 if ctx.get_state("acp_page_open") {ctx.set_state("watch_deferred",true);return;}
 let s=ctx.get_state("snapshot");
 if s == () {return;}
 if ctx.get_state("watch_pending") || watch_blocked(ctx) {ctx.set_state("watch_deferred",true);return;}
 if ctx.get_state("watch_root") != s.root {ctx.set_state("watch_root",s.root);ctx.set_state("watch_seen",0);}
 let d=ctx.get_state("doc");
 ctx.set_state("watch_deferred",false);
 ctx.set_state("watch_pending",true);
 ctx.start_task("alloy.git","execute",#{op:"watch_refresh",root:s.root,path:if d==() {""} else {d.path},staged:ctx.get_state("tab")=="staged",revision:revision,epoch:ctx.get_state("watch_epoch")},Fn("watch_loaded"),Fn("watch_failed"));
}
fn watch_event(ctx,payload) {
 if payload == () {return;}
 if "error" in payload {status(ctx,`Auto-refresh: ${payload.error}`);return;}
 let s=ctx.get_state("snapshot");
 if s == () || payload.watch_root != s.root {return;}
 watch_trigger(ctx,payload.revision);
}
fn audio_pushed(ctx,status) {
 if ctx.get_state("audio_status") != status {ctx.set_state("audio_status",status);}
}
fn watch_failed(ctx,error) {ctx.set_state("watch_pending",false);status(ctx,`Auto-refresh: ${error}`);}
fn watch_loaded(ctx,result) {
 ctx.set_state("watch_pending",false);
 let s=ctx.get_state("snapshot");
 if s==() || s.root!=result.watch_root || ctx.get_state("watch_epoch")!=result.watch_epoch || watch_blocked(ctx) {return;}
 if result.revision==() {return;}
 ctx.set_state("watch_seen",result.revision);
 let update=result.update;
 if update!=() {
  if ctx.get_state("doc")==() {update.document=();}
  if s!=update.snapshot || ctx.get_state("doc")!=update.document {
   let message=ctx.get_state("message"); let editing=ctx.get_state("editor"); let tab=ctx.get_state("tab");
   loaded(ctx,update);
   ctx.set_state("message",message);ctx.set_state("editor",editing);ctx.set_state("tab",tab);
  }
 }
 if ctx.get_state("watch_deferred") && !watch_blocked(ctx) {
  watch_trigger(ctx,ctx.get_state("watch_seen")+1);
 }
}
fn guard(ctx) {
    if ctx.get_state("selecting") { return false; }
    if active_busy(ctx) { return false; }
    if dirty(ctx) { status(ctx, "You have an unsaved draft. Save it or discard it before changing context."); return false; }
    true
}
fn switch_guard(ctx) {
    if ctx.get_state("selecting") { return false; }
    if ctx.get_state("busy") { return false; }
    if dirty(ctx) { status(ctx, "You have an unsaved draft. Save it or discard it before changing context."); return false; }
    true
}
fn init(ctx) {
    ctx.set_state("app_version", ctx.call_capability("alloy.boot", "version", ()));
    let shortcuts = ctx.call_capability("alloy.boot","shortcuts",()); ctx.set_state("shortcuts",shortcuts);
    let registered = []; for shortcut in shortcuts { if !registered.contains(shortcut.action) {ctx.register_action(shortcut.action,Fn(shortcut.handler)); registered.push(shortcut.action);} }
    let themes = ctx.call_capability("alloy.theme","catalog",()); ctx.set_state("themes",themes);
    for t in themes {
        ctx.register_action(t.action,Fn("select_theme_action").curry(t.id));
        ctx.register_action(`${t.action}_preview`,Fn("preview_theme_action").curry(t.id));
    }
    ctx.register_action("alloy.theme_restore",Fn("restore_theme_action"));
    apply_theme(ctx,ctx.call_capability("alloy.theme","get",()));
    ctx.start_task("alloy.menu","next",(),Fn("menu_action_received"),Fn("menu_action_failed"));
    ctx.set_close_handler(Fn("closing"));
    ctx.set_state("projects_loading",true);ctx.start_task("alloy.git","execute",#{op:"projects"},Fn("projects_loaded"),Fn("projects_failed"));
    let fixture = ctx.call_capability("alloy.boot", "state", ());
    if fixture == () { request(ctx, "bootstrap", #{}); } else { loaded(ctx, fixture); }
}
fn close_active(ctx, payload) { let d = ctx.get_state("doc"); if d != () {close_tab(ctx,d.path);} }
fn move_tab(ctx, direction) {
    if !guard(ctx) {return;} let tabs = opened(ctx); let d = ctx.get_state("doc");
    if d == () || tabs.len() < 2 {return;}
    let i = tabs.index_of(d.path); select(ctx,tabs[(i + direction + tabs.len()) % tabs.len()]);
}
fn next_tab(ctx,payload) {move_tab(ctx,1);}
fn previous_tab(ctx,payload) {move_tab(ctx,-1);}
fn focus_commit(ctx,payload) { if ctx.get_state("snapshot") != () {ctx.set_state("sidebar_visible",true); ctx.set_state("focus_commit_id",ctx.get_state("focus_commit_id")+1);} }
fn focus_files(ctx,payload) {ctx.set_state("sidebar_visible",true); ctx.set_state("focus_filter_id",ctx.get_state("focus_filter_id")+1);}
fn toggle_sidebar(ctx,payload) {ctx.set_state("sidebar_visible",!ctx.get_state("sidebar_visible"));}
fn hide_sidebar(ctx,payload) {ctx.set_state("sidebar_visible",false); focus_diff(ctx,());}
fn focus_diff(ctx,payload) { let d=ctx.get_state("doc"); if d != () && !show_image_preview(ctx,d,`work:${d.path}`) && d.note == "" { try {ctx.focus("active-diff");} catch (ignored) {} } }
fn edit_focus(ctx,payload) {let d=ctx.get_state("doc"); if d != () && d.editable && !active_busy(ctx) && !ctx.get_state("selecting") {if image_source_available(d) {ctx.set_state("svg_source",`work:${d.path}`);} ctx.set_state("editor",true);ctx.set_state("focus_editor_id",ctx.get_state("focus_editor_id")+1);} }
fn diff_settings(ctx,payload) { let d=ctx.get_state("doc"); if d != () && !show_image_preview(ctx,d,`work:${d.path}`) {ctx.set_state("mode_open",true);} }
fn escape_action(ctx,payload) {ctx.set_state("palette","");ctx.set_state("confirm","");ctx.set_state("projects_open",false);ctx.set_state("mode_open",false);ctx.set_state("whitespace_open",false);ctx.set_state("add_project",false);ctx.set_state("wire_selection",());focus_diff(ctx,());}
fn push_prompt(ctx,payload) { if ctx.get_state("snapshot") != () {network(ctx,"push");} }
fn pull_prompt(ctx,payload) {if guard(ctx) && ctx.get_state("snapshot") != () {ctx.set_state("confirm","pull");}}
fn network_confirm(ctx,payload) {if !guard(ctx) {return;}let op=ctx.get_state("confirm");if op == "pull" {ctx.set_state("confirm","");network(ctx,op);}}
fn commit_shortcut(ctx,payload) {if ctx.get_state("snapshot") != () && has_message(ctx) && selected_count(ctx)>0 {commit(ctx,());} else {status(ctx,"Stage changes and enter a commit message first.");}}
fn sensitive_commit_now(ctx,payload) {
    let review=ctx.get_state("sensitive_review"); let s=ctx.get_state("snapshot");
    if review==() || s==() || review.root!=s.root {return;}
    if guard(ctx) {ctx.set_state("confirm","");ctx.set_state("sensitive_review",());request(ctx,"ai_commit",#{confirmed_tree:review.tree,after_commit:if "after_commit" in review {review.after_commit} else {"commit"},push_tag:if "push_tag" in review {review.push_tag} else {false}});}
}
fn ai_commit_action(ctx,action) {if guard(ctx) && ctx.get_state("snapshot") != () {request(ctx,"ai_commit",#{after_commit:action,push_tag:action=="tag"});}}
fn ai_commit(ctx,payload) {ai_commit_action(ctx,"commit");}
fn ai_commit_push(ctx,payload) {ai_commit_action(ctx,"push");}
fn ai_commit_tag(ctx,payload) {ai_commit_action(ctx,"tag");}
fn cancel_commit(ctx,payload) {
    let s = ctx.get_state("snapshot");
    if s == () { return; }
    let root = s.root;
    let map = committing_map(ctx);
    if !(root in map) || map[root] == () { return; }
    let info = map[root];
    if "cancelling" in info && info.cancelling { return; }
    info.cancelling = true;
    map[root] = info;
    ctx.set_state("committing_repos", map);
    status(ctx, "正在取消提交…");
    ctx.start_task("alloy.git", "execute", #{ op: "cancel_commit", root: root }, Fn("cancel_commit_ack"), Fn("cancel_commit_ack"));
}
fn cancel_commit_ack(ctx,result) {}
fn palette_open(ctx,mode) {ctx.set_state("palette_query","");ctx.set_state("palette",mode);}
fn find_action(ctx,payload) {palette_open(ctx,"actions");}
fn vcs_actions(ctx,payload) {palette_open(ctx,"vcs");}
fn recent_files(ctx,payload) {palette_open(ctx,"recent");}
fn find_file(ctx,payload) {palette_open(ctx,"files");}
fn palette_query(ctx,value) {ctx.set_state("palette_query",value);}
fn palette_items(ctx) {
    let result=[]; let mode=ctx.get_state("palette"); let q=ctx.get_state("palette_query").to_lower();
    if mode == "actions" || mode == "vcs" {
        let seen=[]; for item in ctx.get_state("shortcuts") {
            if !seen.contains(item.action) && (mode != "vcs" || item.group == "VCS") && (q == "" || item.label.to_lower().contains(q) || item.key.contains(q)) { result.push(#{label:item.label,hint:"",value:item.action}); seen.push(item.action); }
        }
    } else {
        let paths=opened(ctx); let s=ctx.get_state("snapshot");
        if mode == "files" { paths=[]; if s != () {for f in s.files {paths.push(f.path);}} }
        for path in paths {if q == "" || path.to_lower().contains(q) {result.push(#{label:file_name(path),hint:path,value:path});}}
    }
    result
}
fn palette_choose(ctx,value) {
    let mode=ctx.get_state("palette");ctx.set_state("palette","");
    if mode == "actions" || mode == "vcs" {ctx.dispatch_action(value,());} else if ctx.get_state("snapshot") != () {select(ctx,value);}
}
fn palette_submit(ctx,payload) {let items=palette_items(ctx);if items.len()>0 {palette_choose(ctx,items[0].value);}}
fn palette_view(ctx) {
    let mode=ctx.get_state("palette");if mode == "" {return row([]);}
    let nodes=[row([text(if mode == "recent" {"Recent / open files"} else if mode == "files" {"Go to changed file"} else {"Find action"}),button(ctx,"Close",Fn("escape_action"),(),true)]).with_style(style().justify_between()),input::Input(#{key:`palette-${mode}`,label:"Search",value:ctx.get_state("palette_query"),placeholder:"Type to filter",autofocus:true,on_change:Fn("palette_query"),on_submit:Fn("palette_submit")})];
    for item in palette_items(ctx) {nodes.push(row([text(item.label),small(item.hint)]).with_key(item.value).with_style(style().padding(px(5)).justify_between().hover(style().background(theme_color("selection")))).tab_index(0).on_key_value("enter",Fn("palette_choose"),item.value).on_click_value(Fn("palette_choose"),item.value));}
    column(nodes).with_key("action-palette").with_style(style().padding(px(10)).gap(px(4)).max_height(px(300)).overflow_y_scroll().flex_shrink(false).background(theme_color("surface_raised")))
}
fn closing(ctx, payload) {
    if dirty(ctx) || ctx.get_state("busy") || has_committing_repos(ctx) { ctx.set_state("confirm", "close"); }
    else { ctx.close_window(ctx.window_id()); }
}
fn close_now(ctx, payload) { ctx.close_window(ctx.window_id()); }
fn cancel(ctx, payload) { ctx.set_state("sensitive_review",()); ctx.set_state("confirm", ""); ctx.set_state("tag", ()); ctx.set_state("tag_choice", ""); }
fn project_list(ctx) { let value = ctx.get_state("projects"); if value == () {[]} else {value} }
fn set_projects(ctx,projects) {
    ctx.set_state("projects",projects);
    ctx.set_state("project_rows",ctx.call_capability("alloy.boot","project_rows",if projects==() {[]} else {projects}));
}
fn refresh_project_summaries(ctx,payload) {
    if ctx.get_state("summaries_pending") || ctx.get_state("projects_loading") {return;}
    ctx.set_state("summaries_pending",true);
    ctx.start_task("alloy.git","execute",#{op:"project_summaries"},Fn("project_summaries_loaded"),Fn("project_summaries_failed"));
}
fn project_summaries_loaded(ctx,result) {
    ctx.set_state("summaries_pending",false);ctx.set_state("summaries_error","");
    // Keep the active repository's newer, document-associated snapshot.
    let s=ctx.get_state("snapshot");let current=();
    if s!=() {for project in project_list(ctx) {if project.root==s.root {current=project;}}}
    let projects=result.projects;let found=false;
    if current!=() {for i in 0..projects.len() {if projects[i].root==current.root {projects[i]=current;found=true;break;}}}
    if current!=() && !found {projects.push(current);}
    set_projects(ctx,projects);
}
fn project_summaries_failed(ctx,error) {ctx.set_state("summaries_pending",false);ctx.set_state("summaries_error",`Project summaries: ${error}`);}
fn projects_loaded(ctx, result) {
    ctx.set_state("projects_loading",false); set_projects(ctx,result.projects);
    if "acp_agents" in result {apply_ai_settings(ctx,result);}
}
fn projects_failed(ctx, error) { ctx.set_state("projects_loading",false); if ctx.get_state("acp_page_open") {acp_status(ctx,`无法加载 ACP 配置：${error}`);} else {status(ctx,`Cannot refresh projects: ${error}`);} }
fn projects_toggle(ctx, value) {
    ctx.set_state("projects_open",value);
    // The cached list opens immediately; the background subscription owns refreshes.
}
fn acp_page_open(ctx, payload) {
    ctx.set_state("acp_page_open",true);
    ctx.set_state("acp_message","");
    ctx.set_state("projects_open",false);
    sync_pre_commit_repo_input(ctx);
    if !ctx.get_state("projects_loading") {
        ctx.set_state("projects_loading",true); ctx.start_task("alloy.git","execute",#{op:"projects"},Fn("projects_loaded"),Fn("projects_failed"));
    }
}
fn acp_page_close(ctx, payload) {ctx.set_state("model_api_key","");apply_theme(ctx,ctx.get_state("theme_id"));ctx.set_state("acp_page_open",false);sync_update_guard(ctx);}
fn theme_list(ctx) {let themes=ctx.get_state("themes"); if themes==() {[]} else {themes}}
fn paint_theme(ctx, id) {
    for t in theme_list(ctx) {
        if t.id==id {
            if t.system {ctx.set_theme_system(t.family);} else {ctx.set_theme(t.family,t.variant);}
            return;
        }
    }
}
fn apply_theme(ctx, id) {
    paint_theme(ctx,id);
    ctx.set_state("preview_theme_id","");
    for t in theme_list(ctx) {if t.id==id {ctx.set_state("theme_id",t.id);return;}}
}
fn preview_theme(ctx, payload) {
    if payload.hovered {
        paint_theme(ctx,payload.value);
        ctx.set_state("preview_theme_id",payload.value);
    } else {
        apply_theme(ctx,ctx.get_state("theme_id"));
    }
}
fn select_theme(ctx, id) {
    apply_theme(ctx,id);
    try {ctx.call_capability("alloy.theme","set",id);}
    catch(error) {
        if ctx.get_state("acp_page_open") {acp_status(ctx,`保存主题失败：${error}`);}
        else {status(ctx,`保存主题失败：${error}`);}
    }
}
fn select_theme_action(id, ctx, payload) {select_theme(ctx,id);}
fn preview_theme_action(id, ctx, payload) {preview_theme(ctx,#{hovered:true,value:id});}
fn restore_theme_action(ctx, payload) {preview_theme(ctx,#{hovered:false,value:""});}
fn menu_action_received(ctx, id) {
    if id != () && id != "" {
        try { ctx.dispatch_action(id, ()); } catch (ignored) {}
        ctx.start_task("alloy.menu","next",(),Fn("menu_action_received"),Fn("menu_action_failed"));
    }
}
fn menu_action_failed(ctx, error) {}
fn acp_agent_list(ctx) {let agents=ctx.get_state("acp_agents");if agents==() {[]} else {agents}}
fn direct_model_list(ctx) {let models=ctx.get_state("direct_models");if models==() {[]} else {models}}
fn sync_pre_commit_repo_input(ctx) {
    let s=ctx.get_state("snapshot");
    let map=ctx.get_state("pre_commit_repo_commands");
    if s!=() && map!=() && s.root in map {
        ctx.set_state("pre_commit_repo_cmd_input", map[s.root]);
    } else {
        ctx.set_state("pre_commit_repo_cmd_input", "");
    }
}
fn apply_ai_settings(ctx,result) {
    ctx.set_state("acp_agents",result.acp_agents);ctx.set_state("selected_acp",result.selected_acp);
    if "direct_models" in result {ctx.set_state("direct_models",result.direct_models);ctx.set_state("selected_model",result.selected_model);}
    if "pre_commit" in result && result.pre_commit != () {
        let pc=result.pre_commit;
        ctx.set_state("pre_commit_enabled", pc.enabled);
        ctx.set_state("pre_commit_rust", pc.rust);
        ctx.set_state("pre_commit_go", pc["go"]);
        ctx.set_state("pre_commit_js", pc.js);
        ctx.set_state("pre_commit_repo_commands", pc.repo_commands);
        sync_pre_commit_repo_input(ctx);
    }
}
fn save_pre_commit(ctx, extra) {
    if ctx.get_state("busy") || ctx.get_state("projects_loading") {return;}
    let data=#{
        op:"save_pre_commit_settings",
        enabled:ctx.get_state("pre_commit_enabled"),
        rust:ctx.get_state("pre_commit_rust"),
        "go":ctx.get_state("pre_commit_go"),
        js:ctx.get_state("pre_commit_js")
    };
    for key in extra.keys() {data[key]=extra[key];}
    ctx.set_state("busy",true);sync_update_guard(ctx);acp_status(ctx,"正在保存提交前检查配置…");
    ctx.start_task("alloy.git","execute",data,Fn("acp_settings_saved"),Fn("acp_settings_failed"));
}
fn pre_commit_toggle(ctx, field) {
    let key=`pre_commit_${field}`;
    let next=!ctx.get_state(key);
    ctx.set_state(key, next);
    let extra=#{}; extra[field]=next;
    save_pre_commit(ctx, extra);
}
fn pre_commit_repo_cmd_change(ctx, value) {ctx.set_state("pre_commit_repo_cmd_input", value);}
fn pre_commit_save_repo_cmd(ctx, payload) {
    let s=ctx.get_state("snapshot"); if s==() {return;}
    save_pre_commit(ctx, #{repo_root:s.root, repo_command:ctx.get_state("pre_commit_repo_cmd_input")});
}
fn pre_commit_clear_repo_cmd(ctx, payload) {
    let s=ctx.get_state("snapshot"); if s==() {return;}
    ctx.set_state("pre_commit_repo_cmd_input", "");
    save_pre_commit(ctx, #{repo_root:s.root, repo_command:""});
}
fn acp_agent_command(agent) {if "command" in agent && agent.command!="" {agent.command} else {`${agent.path} acp`}}
fn acp_options(ctx) {
    let options=[];
    for agent in acp_agent_list(ctx) {options.push(#{value:`agent:${agent.name}`,label:`ACP · ${agent.name}`});}
    for model in direct_model_list(ctx) {options.push(#{value:`model:${model.name}`,label:`模型 · ${model.name}`});}
    options.push(#{value:"register",label:"手动注册"});options
}
fn acp_agent_selector(ctx) {
    let selected=if ctx.get_state("selected_model")!="" {`model:${ctx.get_state("selected_model")}`} else {`agent:${ctx.get_state("selected_acp")}`};
    let options=acp_options(ctx);let found=false;for option in options {if option.value==selected {found=true;}}
    if !found {selected="register";}
    select::Select(#{key:"acp-agent-selector",label:"AI provider",placement:"top",disabled:ctx.get_state("busy"),options:options,value:selected,open:ctx.get_state("acp_select_open"),query:"",empty_text:"No providers",size:"xs",width:px(176),on_change:Fn("acp_dropdown_change"),on_open_change:Fn("acp_select_open_changed")})
}
fn acp_dropdown_change(ctx,value) {
    if value==() {return;}
    ctx.set_state("acp_select_open",false);
    if value=="register" {acp_page_open(ctx,());return;}
    if value.starts_with("model:") {model_settings_request(ctx,"select_model",#{name:value.sub_string(6)});return;}
    if value.starts_with("agent:") {acp_select_change(ctx,value.sub_string(6));}
}
fn acp_select_open_changed(ctx,value) {ctx.set_state("acp_select_open",value);}
fn acp_status(ctx,message) {ctx.set_state("acp_message",message);status(ctx,message);}
fn acp_settings_saved(ctx,result) {
    if !result.ok {acp_settings_failed(ctx,result.message);return;}
    ctx.set_state("busy",false);apply_ai_settings(ctx,result);
    acp_status(ctx,if ctx.get_state("acp_clear_new_fields") {"已注册并设为当前 AI 提供方。"} else {"AI 配置已保存。"});
    if ctx.get_state("acp_clear_new_fields") {
        ctx.set_state("acp_new_name","");ctx.set_state("acp_new_command","");
        ctx.set_state("model_base_url","");ctx.set_state("model_id","");ctx.set_state("model_api_key","");
        ctx.set_state("acp_clear_new_fields",false);
    }
}
fn acp_settings_failed(ctx,error) {ctx.set_state("busy",false);ctx.set_state("acp_clear_new_fields",false);acp_status(ctx,`保存失败：${error}`);}
fn save_acp_settings(ctx,agents,selected,activate) {
    if ctx.get_state("busy") {return;}
    ctx.set_state("busy",true);sync_update_guard(ctx);acp_status(ctx,"正在保存 ACP 配置…");
    ctx.start_task("alloy.git","execute",#{op:"save_acp_settings",acp_agents:agents,selected_acp:selected,activate_acp:activate},Fn("acp_settings_saved"),Fn("acp_settings_failed"));
}
fn acp_select_change(ctx,value) {save_acp_settings(ctx,acp_agent_list(ctx),value,true);}
fn acp_new_name_change(ctx,value) {ctx.set_state("acp_new_name",value);}
fn acp_new_command_change(ctx,value) {ctx.set_state("acp_new_command",value);}
fn acp_add_agent(ctx,payload) {
    if ctx.get_state("busy") || ctx.get_state("projects_loading") {return;}
    let name=ctx.get_state("acp_new_name");name.trim();
    let command=ctx.get_state("acp_new_command");command.trim();
    if name=="" || command=="" {acp_status(ctx,"请填写名称和命令字符串。");return;}
    let agents=acp_agent_list(ctx);
    for agent in agents {if agent.name==name {acp_status(ctx,`名称 ${name} 已存在，请使用其他名称。`);return;}}
    agents.push(#{name:name,path:"",command:command});ctx.set_state("acp_clear_new_fields",true);
    save_acp_settings(ctx,agents,name,true);
}
fn registration_type_change(ctx,value) {ctx.set_state("registration_type",value);ctx.set_state("model_api_key","");}
fn model_protocol_change(ctx,value) {ctx.set_state("model_protocol",value);ctx.set_state("model_protocol_open",false);}
fn model_protocol_open(ctx,value) {ctx.set_state("model_protocol_open",value);}
fn model_base_url_change(ctx,value) {ctx.set_state("model_base_url",value);}
fn model_id_change(ctx,value) {ctx.set_state("model_id",value);}
fn model_api_key_change(ctx,value) {ctx.set_state("model_api_key",value);}
fn model_settings_request(ctx,op,extra) {
    if ctx.get_state("busy") || ctx.get_state("projects_loading") {return;}
    let data=#{op:op};for key in extra.keys() {data[key]=extra[key];}
    ctx.set_state("busy",true);sync_update_guard(ctx);acp_status(ctx,"正在保存模型配置…");
    ctx.start_task("alloy.git","execute",data,Fn("acp_settings_saved"),Fn("acp_settings_failed"));
}
fn model_register(ctx,payload) {
    if ctx.get_state("busy") || ctx.get_state("projects_loading") {return;}
    let name=ctx.get_state("acp_new_name");name.trim();
    let base=ctx.get_state("model_base_url");base.trim();let model=ctx.get_state("model_id");model.trim();
    if name=="" || base=="" || model=="" {acp_status(ctx,"请填写名称、Base URL 和模型名。");return;}
    ctx.set_state("acp_clear_new_fields",true);
    model_settings_request(ctx,"register_model",#{model:#{protocol:ctx.get_state("model_protocol"),name:name,base_url:base,model:model,api_key:ctx.get_state("model_api_key"),max_tokens:4096}});
}
fn model_choose(ctx,name) {model_settings_request(ctx,"select_model",#{name:name});}
fn model_remove(ctx,name) {model_settings_request(ctx,"remove_model",#{name:name});}
fn model_edit(ctx,name) {
    for model in direct_model_list(ctx) {if model.name==name {
        ctx.set_state("registration_type","model");ctx.set_state("acp_new_name",name);
        ctx.set_state("model_protocol",model.protocol);ctx.set_state("model_base_url",model.base_url);ctx.set_state("model_id",model.model);ctx.set_state("model_api_key","");
        acp_status(ctx,"编辑后点注册 / 更新。API Key 留空保留已有密钥。");return;
    }}
}
fn acp_remove_agent(ctx,name) {
    let agents=acp_agent_list(ctx);if agents.len()<2 {acp_status(ctx,"至少保留一个 ACP 代理。");return;}
    let remaining=[];for agent in agents {if agent.name!=name {remaining.push(agent);}}
    let selected=ctx.get_state("selected_acp");if selected==name {selected=remaining[0].name;}
    save_acp_settings(ctx,remaining,selected,false);
}
fn project_pointer(root,ctx,event) {
    if event.button=="left" {project_choose(ctx,root);}
}
fn project_choose(ctx, root) {
    audio_stop(ctx);
    if !switch_guard(ctx) { return; }
    let s = ctx.get_state("snapshot");
    ctx.set_state("projects_open",false);
    if s != () && s.root == root { return; }
    request(ctx,"open",#{root:root,staged:false,path:"",skip_stage:repo_committing(ctx,root)});
}
fn project_add(ctx, payload) {
    if switch_guard(ctx) {
        let next = !ctx.get_state("add_project");
        ctx.set_state("projects_open",false);
        ctx.set_state("add_project",next);
        if next { ctx.set_state("add_project_path",""); }
    }
}
fn project_add_open_change(ctx, open) { ctx.set_state("add_project", open); }
fn add_project_path_change(ctx, value) { ctx.set_state("add_project_path", value); }
fn open_add_project(ctx, payload) {
    if !switch_guard(ctx) { return; }
    let target = ctx.get_state("add_project_path");
    target.trim();
    if target == "" { return; }
    request(ctx, "open", #{root: target, staged: false, path: "", skip_stage: repo_committing(ctx, target)});
}
fn root_change(ctx, value) { ctx.set_state("root", value); }
fn url_change(ctx, value) { ctx.set_state("url", value); }
fn filter_change(ctx, value) { ctx.set_state("filter", value);sync_file_rows(ctx); }
fn commit_change(ctx, value) { ctx.set_state("commit", value); }
fn draft_change(ctx, value) { watch_invalidate(ctx); if !ctx.get_state("selecting") { ctx.set_state("draft", value); } sync_update_guard(ctx); }
fn open_repo(ctx, payload) { if guard(ctx) { request(ctx, "open", #{}); } }
fn browse(ctx, payload) { if guard(ctx) { request(ctx, "browse", #{}); } }
fn clone_repo(ctx, payload) { if guard(ctx) { request(ctx, "clone", #{url:ctx.get_state("url")}); } }
fn refresh(ctx, payload) {
    if ctx.get_state("tree_mode") {tree_reload(ctx);return;}
    if ctx.get_state("log_mode") {if guard(ctx) {history_request(ctx,"history",#{skip:0});} return;}
    if guard(ctx) && ctx.get_state("snapshot") != () { request(ctx, "refresh", #{default_selection:true}); }
}
fn file_menu_open(path, ctx, open) { ctx.set_state("file_menu",if open {path} else {""}); }
fn file_context_request(path, ctx, event) {
    if event.button != "right" { return propagate(); }
    ctx.set_state("file_menu_anchor", #{ x: event.window.x, y: event.window.y, width: 0.0, height: 0.0 });
    ctx.set_state("file_menu", path);
    event_response().prevent_default().stop()
}
fn can_rollback(ctx, path) { let paths=ctx.get_state("committed_paths"); if paths==() {return false;} for file in ctx.get_state("snapshot").files {if file.path==path {return paths.contains(path) || paths.contains(file.old_path);}} false }
fn file_action(path, ctx, action) {
    ctx.set_state("file_menu", "");
    if action == "open-file" || action == "open-folder" {
        ctx.start_task("alloy.git","execute",#{op:if action=="open-file" {"open_file"} else {"open_folder"},root:ctx.get_state("snapshot").root,path:path},Fn("file_opened"),Fn("file_open_failed"));
        return;
    }
    if action == "add-to-gitignore" && guard(ctx) && !ctx.get_state("snapshot").merging {request(ctx,"add_to_gitignore",#{path:path,staged:false});}
    if action == "rollback" && guard(ctx) && can_rollback(ctx,path) {ctx.set_state("rollback_path",path);ctx.set_state("confirm","rollback");}
    if action == "delete-file" && guard(ctx) && !ctx.get_state("snapshot").merging {ctx.set_state("delete_path",path);ctx.set_state("confirm","delete-file");}
}
fn file_opened(ctx, result) {status(ctx,result.message);}
fn file_open_failed(ctx, error) {status(ctx,`${error}`);}
fn delete_file_now(ctx, payload) {
    if guard(ctx) {request(ctx,"delete_file",#{path:ctx.get_state("delete_path"),staged:false});}
}
fn format_files(ctx, payload) { if guard(ctx) && ctx.get_state("snapshot") != () { request(ctx,"format_files",#{}); } }
fn rollback_all(ctx, payload) { if guard(ctx) {ctx.set_state("confirm","rollback-all");} }
fn rollback_now(ctx, payload) {
    if !guard(ctx) {return;}
    if ctx.get_state("confirm")=="rollback-all" {request(ctx,"rollback_all",#{});}
    else {request(ctx,"rollback",#{path:ctx.get_state("rollback_path")});}
}
fn selection_failed(ctx, error) {
    ctx.set_state("selecting", false); ctx.set_state("pending_path", ""); status(ctx, `${error}`);
}
fn selected(ctx, result) {
    if result.selection_id != ctx.get_state("selection_id") { return; }
    ctx.set_state("selecting", false); ctx.set_state("pending_path", "");
    if result.ok { loaded(ctx, result); ctx.set_state("tab", if result.document.staged {"staged"} else {"work"}); }
    else { status(ctx, result.message); }
}
fn select_file(ctx, path, staged) {
    watch_invalidate(ctx);
    if navigation_blocked(ctx) { return; }
    if dirty(ctx) { status(ctx, "You have an unsaved draft. Save it or discard it before changing context."); return; }
    let d = ctx.get_state("doc");
    if !ctx.get_state("selecting") && d != () && d.path == path && d.staged == staged { return; }
    load_selection(ctx,path,staged);
}
fn load_selection(ctx,path,staged) {
    audio_stop(ctx);
    let old_path = "";
    for file in ctx.get_state("snapshot").files { if file.path == path { old_path = file.old_path; } }
    let id = ctx.get_state("selection_id") + 1;
    ctx.set_state("selection_id", id); ctx.set_state("pending_path", path); ctx.set_state("pending_staged", staged); ctx.set_state("selecting", true);sync_update_guard(ctx);
    ctx.start_task("alloy.git", "execute", #{op:"select", root:ctx.get_state("snapshot").root, path:path, old_path:old_path, staged:staged, selection_id:id}, Fn("selected"), Fn("selection_failed"));
}
fn select(ctx, path) { select_file(ctx, path, ctx.get_state("tab") == "staged"); }
fn set_tab(ctx, value) { let d = ctx.get_state("doc"); if d != () { select_file(ctx, d.path, value == "staged"); } }
fn opened(ctx) { let tabs = ctx.get_state("open_tabs"); if tabs == () {[]} else {tabs} }
fn close_tab(ctx, path) {
    watch_invalidate(ctx);
    let d = ctx.get_state("doc");
    if ctx.get_state("selecting") || navigation_blocked(ctx) { return; }
    if d != () && d.path == path && dirty(ctx) { return; }
    let tabs = []; for item in opened(ctx) { if item != path { tabs.push(item); } }
    ctx.set_state("open_tabs", tabs);
    if d != () && d.path == path {
        if tabs.len() > 0 { select(ctx, tabs[tabs.len()-1]); }
        else { ctx.set_state("doc", ()); ctx.set_state("draft", ""); }
    }
}
fn mode_open(ctx, value) { ctx.set_state("mode_open",value); }
fn whitespace_open(ctx, value) { ctx.set_state("whitespace_open",value); }
fn whitespace_change(ctx, value) { if value != () {ctx.set_state("whitespace",value);} ctx.set_state("whitespace_open",false); }
fn file_name(path) { let parts = path.split("/"); parts[parts.len()-1] }
fn document_tabs(ctx,d) {
    let tabs = [];
    for path in opened(ctx) {
        let active = path == d.path;
        tabs.push(row([
            text(`⇄ Commit: ${file_name(path)}`).with_style(style().padding_x(px(10)).padding_y(px(8))).on_click_value(Fn("select"),path),
            text("×").with_style(style().padding_x(px(6)).padding_y(px(8)).text_color(theme_color("text_muted"))).accessibility_role("button").accessibility_label(`Close ${path}`).on_click_value(Fn("close_tab"),path)
        ]).with_key(`tab-${path}`).with_style(style().flex_shrink(false).items_center().border_bottom(px(3)).border_color(if active {theme_color("accent")} else {theme_color("surface")}).background(theme_color("surface"))));
    }
    row(tabs).with_key("document-tabs").with_style(style().height(px(38)).flex_shrink(false).overflow_x_scroll().background(theme_color("surface")))
}
fn toggle_unchanged(ctx, payload) { ctx.set_state("hide_unchanged", !ctx.get_state("hide_unchanged")); }
fn set_mode(ctx, value) { if value != () {ctx.set_state("mode", value);} ctx.set_state("mode_open",false); }
fn edit(ctx, payload) { ctx.set_state("editor", !ctx.get_state("editor")); }
fn base_toggle(ctx, payload) { ctx.set_state("base_view", !ctx.get_state("base_view")); }
fn save_data(ctx) { let d = ctx.get_state("doc"); #{expected:d.right, exists:d.exists, content:ctx.get_state("draft")} }
fn save(ctx, payload) { let d = ctx.get_state("doc"); if d != () && d.editable { request(ctx, "save", save_data(ctx)); } }
fn discard(ctx, payload) { ctx.set_state("confirm", "discard"); }
fn discard_now(ctx, payload) { ctx.set_state("draft", ctx.get_state("doc").right); ctx.set_state("confirm", ""); status(ctx, "Draft discarded; disk was not modified."); }
fn stage(ctx, payload) { if guard(ctx) { request(ctx, "stage", #{}); } }
fn unstage(ctx, payload) { if guard(ctx) { request(ctx, "unstage", #{}); } }
fn resolve(ctx, payload) { request(ctx, "resolve", save_data(ctx)); }
fn delete_prompt(ctx, payload) { ctx.set_state("confirm", "delete"); }
fn delete_now(ctx, payload) { request(ctx, "delete", save_data(ctx)); }
fn shortcut_label(ctx,label,action) {for item in ctx.get_state("shortcuts") {if item.action==action {return `${label}  ${item.display_key}`;}} label}
fn shortcut_key(ctx,action) {for item in ctx.get_state("shortcuts") {if item.action==action {return item.display_key;}} ""}
fn fetch(ctx,payload) { if ctx.get_state("snapshot") != () {network(ctx,"fetch");} }
fn network(ctx, op) { if guard(ctx) { request(ctx, op, #{}); } }
fn tag_prompt(ctx, payload) { if guard(ctx) && ctx.get_state("snapshot") != () { request(ctx,"tag_prepare",#{}); } }
fn tag_choose(ctx, level) { let t=ctx.get_state("tag"); if t == () {return;} ctx.set_state("tag_choice",t.versions[level]); ctx.set_state("confirm","tag-go"); }
fn tag_mode(ctx, mode) { let t=ctx.get_state("tag"); if t == () {return;} request(ctx,"tag_create",#{version:ctx.get_state("tag_choice"),head:t.head,push:mode=="push",remote:t.remote,push_url:t.push_url}); }
fn tag_retry(ctx, payload) { let t=ctx.get_state("tag"); if t == () {return;} request(ctx,"tag_push",#{version:t.version,commit:t.commit,remote:t.remote,push_url:t.push_url}); }
fn partials(ctx) { let value = ctx.get_state("partial"); if value == () {#{} } else {value} }
fn selected_count(ctx) { checked_paths(ctx).len() + partials(ctx).len() }
fn hunk_action(ctx, event) {
    let d = ctx.get_state("doc");
    if d == () || active_busy(ctx) || ctx.get_state("selecting") || dirty(ctx) { return; }
    if d.path != event.path || d.left != event.left || d.right != event.right { return; }
    if event.index < 0 || event.index >= d.hunks.len() { return; }
    if event.action == "restore" { restore(ctx,event.index); return; }
    if event.action != "toggle" { return; }
    if d.staged_hunks == () || d.index_source == () {status(ctx,"Refresh or use the file checkbox for this staged change.");return;}
    let indices = d.staged_hunks;
    if indices.contains(event.index) {let next=[];for i in indices {if i != event.index {next.push(i);}} indices=next;}
    else {indices.push(event.index);}
    request(ctx,"stage_hunks",#{selection:#{left:d.left,right:d.right,indices:indices},expected_index:d.index_source});
}
fn hunk_controls(ctx) {
    let d=ctx.get_state("doc");let result=[];
    if d == () || d.conflict || d.staged || d.added || !d.exists || dirty(ctx) || d.staged_hunks == () || ctx.get_state("whitespace") != "exact" || active_busy(ctx) || ctx.get_state("selecting") {return result;}
    let i=0;for h in d.hunks {result.push(#{index:i,old_start:h.old_start,new_start:h.start,checked:d.staged_hunks.contains(i)});i+=1;} result
}

fn inclusion(ctx) { let value = ctx.get_state("included"); if value == () {#{} } else {value} }
fn checked_paths(ctx) { let result = []; let checked = inclusion(ctx); for path in checked.keys() { if checked[path] { result.push(path); } } result }
fn toggle_include(ctx,path) {
    if !guard(ctx) {return;}
    let checked=inclusion(ctx);
    request(ctx,"stage_paths",#{paths:[path],checked:!(path in checked && checked[path])});
}
fn toggle_group(ctx,paths) {
    if !guard(ctx) || paths.len() == 0 {return;}
    let checked=inclusion(ctx);let all=true;
    for path in paths {if !(path in checked && checked[path]) {all=false;}}
    request(ctx,"stage_paths",#{paths:paths,checked:!all});
}
fn collapse_group(ctx, group) {
    let groups = ctx.get_state("collapsed"); if groups == () { groups = #{}; }
    groups[group] = !(group in groups && groups[group]); ctx.set_state("collapsed", groups);sync_file_rows(ctx);
}
fn staging_toggle(ctx, payload) { if guard(ctx) { ctx.set_state("advanced", !ctx.get_state("advanced")); if !ctx.get_state("advanced") { set_tab(ctx,"work"); } } }
fn commit(ctx, payload) { if guard(ctx) { request(ctx, "commit", #{message:ctx.get_state("commit")}); } }
fn commit_index(ctx, payload) { if guard(ctx) { request(ctx, "commit", #{message:ctx.get_state("commit")}); } }
fn navigate(ctx, direction) {
    let s = ctx.get_state("snapshot"); if s == () { return; }
    let files = []; let filter = ctx.get_state("filter").to_lower();
    for file in s.files { if filter == "" || file.path.to_lower().contains(filter) { files.push(file.path); } }
    let path = if ctx.get_state("selecting") {ctx.get_state("pending_path")} else {let d = ctx.get_state("doc"); if d == () {""} else {d.path}};
    let index = files.index_of(path); let next = index + direction;
    if next >= 0 && next < files.len() { select(ctx,files[next]); }
}
fn previous_file(ctx, payload) { navigate(ctx,-1); }
fn next_file(ctx, payload) { navigate(ctx,1); }
fn restore(ctx, number) { request(ctx, "hunk", #{left:ctx.get_state("doc").left,content:ctx.get_state("draft"),number:number}); }
fn choose(ctx, data) { request(ctx, "choose", #{content:ctx.get_state("draft"),number:data.number,choice:data.choice}); }
fn accept_file(ctx, side) { let d = ctx.get_state("doc"); if merge_side_deleted(ctx,d,side) {ctx.set_state("confirm","delete");return;} ctx.set_state("draft", if side == "ours" {d.ours} else {d.theirs}); ctx.set_state("editor",true); status(ctx,"Replaced the draft with the selected side. Review before marking resolved."); }
fn small(value) { text(value).with_style(style().typography("caption").text_color(theme_color("text_muted"))) }
fn button(ctx, label, handler, payload, enabled) {
    text(label).with_style(style().font_size(px(12)).line_height(px(18)).padding_x(px(7)).padding_y(px(3)).radius(px(3))
        .background(theme_color("surface_raised"))
        .hover(style().background(theme_color("surface_hover"))).disabled(style().opacity(0.4))).disabled(!enabled || active_busy(ctx))
        .accessibility_role("button").accessibility_label(label).on_click_value(handler,payload)
}
fn navigation_button(ctx,label,handler,payload,enabled) {
    button(ctx,label,handler,payload,enabled).disabled(!enabled || navigation_blocked(ctx))
}
fn tab(ctx, label, value) {
    navigation_button(ctx,label,Fn("set_tab"),value,true).with_style(style().background(if ctx.get_state("tab") == value {theme_color("selection")} else {theme_color("surface_raised")}))
}
fn audio_sync(ctx,d) {
    let player=ctx.call_capability("alloy.audio","status",());
    if player.asset=="" {return;}
    if d!=() && "audio" in d && d.audio!=() {
        for side in ["left","right"] {let preview=d.audio[side];if preview!=() && preview.asset==player.asset {return;}}
    }
    audio_stop(ctx);
}
fn audio_stop(ctx) { ctx.set_state("audio_status",ctx.call_capability("alloy.audio","stop",())); }
fn audio_toggle(ctx,asset) { try {ctx.set_state("audio_status",ctx.call_capability("alloy.audio","toggle",asset));} catch(error) {failed(ctx,error);} }
fn audio_restart(ctx,asset) { try {ctx.set_state("audio_status",ctx.call_capability("alloy.audio","restart",asset));} catch(error) {failed(ctx,error);} }
fn audio_time(seconds) {let n=seconds.to_int();let rest=n%60;`${n/60}:${if rest<10 {"0"} else {""}}${rest}`}
fn audio_pane(ctx,preview,label) {
    let nodes=[text(label).with_style(style().padding(px(8)).background(theme_color("surface_raised")))];
    if preview==() {nodes.push(small("No audio in this version"));}
    else if preview.error!="" {nodes.push(text(preview.error).with_style(style().padding(px(16)).text_color(theme_color("warning"))));}
    else {
        let player=ctx.get_state("audio_status");
        if player==() {player=#{asset:"",playing:false,position:0.0,duration:0.0};}
        let active=player.asset==preview.asset;
        nodes.push(small(`${preview.format} · ${preview.bytes/1024} KB`));
        nodes.push(row([button(ctx,if active && player.playing {"Pause"} else {"Play"},Fn("audio_toggle"),preview.asset,true),button(ctx,"Restart",Fn("audio_restart"),preview.asset,true),small(if active {`${audio_time(player.position)} / ${audio_time(player.duration)}`} else {"Ready to play"})]).with_style(style().gap(px(8)).items_center()));
    }
    column(nodes).with_style(style().flex_basis(px(0)).flex_grow().min_width(px(0)).padding(px(12)).gap(px(12)))
}
fn image_zoom(ctx, payload) { ctx.set_state("image_actual", !ctx.get_state("image_actual")); }
fn wiring_clicked(key, image_asset, ctx, event) {
    if event.button != "left" { return; }
    if event.canvas_key == () { ctx.set_state("wire_selection", ()); return; }
    let sequence = ctx.get_state("wire_sequence") + 1;
    ctx.set_state("wire_sequence", sequence);
    ctx.set_state("wire_selection", #{ key:key, asset:image_asset, id:event.canvas_key.split(":")[0], flash:sequence });
}
fn wiring_end_flash(ctx, sequence) {
    let selected = ctx.get_state("wire_selection");
    if selected != () && selected.flash == sequence {
        selected.flash = 0;
        ctx.set_state("wire_selection", selected);
    }
}
fn wiring_path(segments, sx, sy) {
    let path = [];
    for segment in segments {
        let verb = segment[0].to_int();
        path.push(switch verb {
            0 => path_move(segment[1].to_float()*sx, segment[2].to_float()*sy),
            1 => path_line(segment[1].to_float()*sx, segment[2].to_float()*sy),
            2 => path_quadratic(segment[1].to_float()*sx, segment[2].to_float()*sy, segment[3].to_float()*sx, segment[4].to_float()*sy),
            3 => path_cubic(segment[1].to_float()*sx, segment[2].to_float()*sy, segment[3].to_float()*sx, segment[4].to_float()*sy, segment[5].to_float()*sx, segment[6].to_float()*sy),
            _ => path_close()
        });
    }
    path
}
fn wiring_image(ctx, preview, key, w, h) {
    let selected = ctx.get_state("wire_selection");
    if selected != () && (selected.key != key || selected.asset != preview.asset) { selected = (); }
    let sx = w / preview.width.to_float();
    let sy = h / preview.height.to_float();
    let wide = [];
    let center = [];
    let overlay = [];
    let status = "Click a wire to see its endpoints. Press Esc to clear.";
    for net in preview.wiring.nets {
        let path = wiring_path(net.segments, sx, sy);
        wide.push(canvas_stroke_path(`${net.id}:wide`, path, 14.0, rgba(0x00000000)));
        center.push(canvas_stroke_path(`${net.id}:center`, path, 4.0, rgba(0x00000000)));
        if selected != () && selected.id == net.id {
            overlay.push(canvas_stroke_path(`${net.id}:selected`, path, 4.0, rgb(0x1672d4)));
            status = net.name + " · ";
            let index = 0;
            for endpoint in net.endpoints {
                if index > 0 { status += " ↔ "; }
                status += endpoint.device;
                if endpoint.pin != "" { status += " " + endpoint.pin; }
                if selected.flash > 0 {
                    let x = endpoint.x.to_float()*sx;
                    let y = endpoint.y.to_float()*sy;
                    overlay.push(canvas_circle(`${net.id}:point-${index}`, x, y, 7.0, rgba(0x1672d4df)));
                    overlay.push(canvas_circle(`${net.id}:center-${index}`, x, y, 3.0, rgb(0xffffff)));
                }
                index += 1;
            }
            if selected.flash > 0 { timeout(`wire-flash-${selected.flash}`, 420, false, Fn("wiring_end_flash"), selected.flash); }
        }
    }
    let image_asset = if selected == () { preview.asset } else { preview.wiring.muted_asset };
    let image = image_source(asset(image_asset)).with_style(style().width(px(w)).height(px(h)).flex_shrink(false));
    let hit_layer = canvas(canvas_scene(overlay + wide + center)).with_key(`${key}-wires`)
        .accessibility_label("Wiring diagram").on("pointer_up", Fn("wiring_clicked").curry(key,preview.asset))
        .with_style(style().absolute().left(px(0)).top(px(0)).width(px(w)).height(px(h)));
    let diagram = column([image,hit_layer]).with_style(style().relative().width(px(w)).height(px(h)).flex_shrink(false));
    [diagram, small(status).with_key(`${key}-endpoints`).with_style(style().padding_x(px(8)).padding_y(px(4)).flex_shrink(false))]
}
fn image_pane(ctx, key, preview, label, single) {
    let nodes = [text(label).with_style(style().padding(px(8)).background(theme_color("surface_raised")))];
    if preview == () { nodes.push(small("No image in this version")); }
    else if preview.error != "" { nodes.push(text(preview.error).with_style(style().padding(px(16)).text_color(theme_color("warning")))); }
    else {
        nodes.push(small(`${preview.format} · ${preview.width} × ${preview.height} · ${preview.bytes / 1024} KB`).with_style(style().padding_x(px(8)).padding_y(px(4))));
        let w = preview.width.to_float(); let h = preview.height.to_float();
        if !ctx.get_state("image_actual") {
            let limit = if single {760.0} else {400.0};
            let scale = min(1.0, min(limit / w, 540.0 / h)); w *= scale; h *= scale;
        }
        let backdrop = if preview.format == "SVG" { rgba(0x85878aff) } else { rgba(0x303236ff) };
        let contents = if "wiring" in preview && preview.wiring != () { wiring_image(ctx,preview,key,w,h) }
            else { [image_source(asset(preview.asset)).with_style(style().width(px(w)).height(px(h)).flex_shrink(false))] };
        nodes.push(column([contents[0]])
            .with_key(key).with_style(style().flex_grow().min_height(px(0)).min_width(px(0)).padding(px(12)).overflow_x_scroll().overflow_y_scroll().background(backdrop)));
        if contents.len() > 1 { nodes.push(contents[1]); }
    }
    column(nodes).with_style(style().flex_basis(px(0)).flex_grow().min_width(px(0)).min_height(px(0)))
}
fn viewer(ctx,key,left,right,left_label,right_label,file,mode) {
    diff::DiffViewer(#{key:`${key}-${ctx.get_state("hide_unchanged")}`,left:#{source:left,label:left_label,file_name:file},right:#{source:right,label:right_label,file_name:file},mode:mode,context_lines:if ctx.get_state("hide_unchanged") {3} else {"all"},whitespace:ctx.get_state("whitespace"),hunk_controls:hunk_controls(ctx),show_hunk_controls:ctx.get_state("doc") != () && !ctx.get_state("doc").conflict && !ctx.get_state("doc").staged,on_hunk_action:Fn("hunk_action")})
        .tab_index(0).with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))
}
fn editor(ctx,d) {
    column([
        row([text(if d.conflict {"MERGE RESULT"} else {"WORKING TREE · EDIT"}).with_style(style().font_weight(600)),small(if dirty(ctx) {"● Unsaved draft"} else {"Saved"})]).with_style(style().justify_between()),
        textarea::Textarea(#{ key:`editor-${d.path}-${ctx.get_state("focus_editor_id")}`, autofocus:ctx.get_state("focus_editor_id")>0, label:"Editable file content", value:ctx.get_state("draft"), rows:15, on_change:Fn("draft_change"), disabled:ctx.get_state("busy") || ctx.get_state("selecting"), part_styles:#{editor:style().font_family("Menlo").font_size(px(12))} })
    ]).with_style(style().gap(px(4)).padding(px(6)).background(theme_color("surface_raised")))
}
fn tag_bar_style() { style().width(relative(1)).padding_x(px(8)).padding_y(px(4)).gap(px(6)).items_center().overflow_x_scroll().background(theme_color("selection")) }
fn tag_bump_bar(ctx) {
    let t = ctx.get_state("tag"); if t == () { return row([]); }
    row([text(`Tag ${t.branch} @ ${t.head_short}`).with_style(style().max_width(px(190)).min_width(px(0)).text_ellipsis().overflow_hidden()),
        text(t.summary).with_style(style().max_width(px(280)).min_width(px(0)).text_ellipsis().overflow_hidden().text_color(theme_color("text_muted"))),
        small(`base ${t.base}`),
        button(ctx,`patch → ${t.versions.s}`,Fn("tag_choose"),"s",true),
        button(ctx,`minor → ${t.versions.m}`,Fn("tag_choose"),"m",true),
        button(ctx,`major → ${t.versions.l}`,Fn("tag_choose"),"l",true),
        button(ctx,"Cancel",Fn("cancel"),(),true)]).with_style(tag_bar_style())
}
fn tag_go_bar(ctx) {
    let t = ctx.get_state("tag"); if t == () { return row([]); }
    let nodes = [text(`Create tag ${ctx.get_state("tag_choice")} at ${t.head_short}?`)];
    if t.remote != "" { nodes.push(button(ctx,`Create and push to ${t.remote}`,Fn("tag_mode"),"push",true)); }
    nodes.push(button(ctx,"Create local tag only",Fn("tag_mode"),"local",true));
    nodes.push(button(ctx,"Cancel",Fn("cancel"),(),true));
    row(nodes).with_style(tag_bar_style())
}
fn tag_retry_bar(ctx) {
    let t = ctx.get_state("tag"); if t == () { return row([]); }
    row([text(`Tag ${t.version} exists locally; push failed. Retry or cancel (the tag is kept).`),
        button(ctx,`Retry push to ${t.remote}`,Fn("tag_retry"),(),true),
        button(ctx,"Cancel",Fn("cancel"),(),true)]).with_style(tag_bar_style())
}
fn confirmation(ctx) {
    let c = ctx.get_state("confirm");
    if c == "" { return row([]); }
    if c == "sensitive-commit" {
        let review=ctx.get_state("sensitive_review"); if review==() {return row([]);}
        let files=""; for path in review.files {if files!="" {files+="\n";} files+=path;}
        return column([
            text("AI 提交已拦截：以下文件名命中敏感文件规则").with_style(style().font_weight(700).text_color(theme_color("danger"))),
            text(files).with_style(style().max_height(px(120)).overflow_y_scroll()),
            text("请人工确认这些文件可以发送给所选 ACP 代理或直连模型并提交到 Git。授权仅对本次暂存内容有效。"),
            text(if "after_commit" in review && review.after_commit=="tag" {"本次操作：生成 Message、Commit、Push 分支，再创建并推送 patch Tag。"} else if "after_commit" in review && review.after_commit=="push" {"本次操作：生成 Message、Commit 并 Push 分支。"} else {"本次操作：生成 Message 并 Commit。"}),
            row([button(ctx,"确认并继续 AI 提交",Fn("sensitive_commit_now"),(),true),button(ctx,"取消",Fn("cancel"),(),true)]).with_style(style().gap(px(8)))
        ]).with_style(style().padding(px(12)).gap(px(8)).flex_shrink(false).background(theme_color("surface_raised")).border(px(1)).border_color(theme_color("danger")));
    }
    if c == "tag" { return tag_bump_bar(ctx); }
    if c == "tag-go" { return tag_go_bar(ctx); }
    if c == "tag-retry" { return tag_retry_bar(ctx); }
    let label = if c == "abort-merge" {"Abort this Git merge and restore the pre-merge state?"} else if c == "rollback-all" {"Roll back all committed files to HEAD? New files will be kept."} else if c == "delete-file" {`Delete ${ctx.get_state("delete_path")} from disk?`} else if c == "rollback" {`Roll back ${ctx.get_state("rollback_path")} to HEAD?`} else if c == "pull" {"Pull and merge changes from the configured upstream?"} else if c == "close" {"Close Alloy and discard unsaved work? An in-flight Git operation may still finish."} else if c == "delete" {"Delete this conflicted file and stage the deletion?"} else {"Discard your unsaved draft?"};
    let handler = if c == "abort-merge" {Fn("abort_merge_now")} else if c == "delete-file" {Fn("delete_file_now")} else if c == "rollback" || c == "rollback-all" {Fn("rollback_now")} else if c == "pull" {Fn("network_confirm")} else if c == "close" {Fn("close_now")} else if c == "delete" {Fn("delete_now")} else {Fn("discard_now")};
    row([text(label),button(ctx,"Confirm",handler,(),true).with_key("confirmation-confirm").disabled(c!="close" && active_busy(ctx)),button(ctx,"Cancel",Fn("cancel"),(),true).with_key("confirmation-cancel").disabled(false)])
        .with_style(style().padding(px(12)).gap(px(10)).items_center().background(theme_color("selection")))
}
fn has_message(ctx) { let value = ctx.get_state("commit"); value.trim(); value != "" }
fn check_box(ctx, label, checked, mixed, handler, payload, enabled) {
    text(if mixed {"−"} else if checked {"✓"} else {""}).with_style(style().width(px(16)).height(px(16)).flex_shrink(false).text_center().font_size(px(12)).radius(px(3)).border(px(1)).border_color(theme_color("text_muted")))
        .accessibility_role("checkbox").accessibility_label(label).accessibility_checked(if mixed {"mixed"} else {checked})
        .disabled(!enabled || active_busy(ctx)).on_click_value(handler,payload)
}
fn file_group(file) { if file.conflict {"Merge Conflicts"} else if file.index == "?" {"Unversioned Files"} else {"Changes"} }
fn awake_agents(ctx) {let agents=ctx.get_state("awake_agents");if agents==() {[]} else {agents}}
fn awake_update(ctx,result) {
    if ctx.get_state("awake_enabled")!=result.enabled {ctx.set_state("awake_enabled",result.enabled);}
    if ctx.get_state("awake_active")!=result.active {ctx.set_state("awake_active",result.active);}
    if ctx.get_state("awake_agents")!=result.agents {ctx.set_state("awake_agents",result.agents);}
    if ctx.get_state("awake_error")!=result.error {ctx.set_state("awake_error",result.error);}
    let detail=if !result.enabled {"防休眠已关闭；勾选后在 Agent 工作时保持系统唤醒。"} else if result.active {"正在保持系统和屏幕唤醒，防止闲置熄屏后自动锁屏；仍可手动锁屏。"} else {"防休眠已启用，等待 Agent 开始工作。"};
    if result.error!="" {detail+=" 检测异常："+result.error;}
    if ctx.get_state("awake_detail")!=detail {ctx.set_state("awake_detail",detail);}
}
fn awake_toggle(ctx,payload) {
    try {
        awake_update(ctx,ctx.call_capability("alloy.awake","set_enabled",!ctx.get_state("awake_enabled")));
        if ctx.get_state("awake_enabled") {ctx.set_state("awake_open",true);}
    }
    catch(error) {status(ctx,`保持唤醒：${error}`);}
}
fn awake_open_changed(ctx,open) {ctx.set_state("awake_open",open);}
fn awake_menu(ctx) {
    if !ctx.get_state("awake_open") {return row([]);}
    let agents=awake_agents(ctx);
    let nodes=[
        row([text("工作中的 Agent").with_style(style().font_size(px(12)).font_weight(600)),text(`${agents.len()}`).with_style(style().font_size(px(11)).text_color(theme_color("text_muted")))]).with_style(style().gap(px(6)).items_center()),
        text(ctx.get_state("awake_detail")).with_style(style().font_size(px(11)).line_height(px(16)).text_color(theme_color("text_muted")))
    ];
    if agents.len()==0 {nodes.push(text("暂无正在工作的 Agent").with_style(style().font_size(px(12)).padding_y(px(12)).text_color(theme_color("text_muted"))));}
    for agent in agents {
        let rows=[
            row([text("Agent").with_style(style().font_size(px(10)).width(px(36)).flex_shrink(false).text_color(theme_color("text_muted"))),text(agent.name).with_style(style().font_size(px(12)).font_weight(600).line_height(px(18)))]).with_style(style().min_height(px(18)).gap(px(6)).items_center())
        ];
        let title=if agent.title==() {""} else {`${agent.title}`};title.trim();
        if title!="" {
            rows.push(row([text("标题").with_style(style().font_size(px(10)).width(px(36)).flex_shrink(false).text_color(theme_color("text_muted"))),text(title).with_style(style().font_size(px(12)).line_height(px(18)))]).with_style(style().min_height(px(18)).gap(px(6))));
        }
        rows.push(row([text("路径").with_style(style().font_size(px(10)).width(px(36)).flex_shrink(false).text_color(theme_color("text_muted"))),text(agent.project).with_style(style().font_size(px(10)).line_height(px(18)).min_width(px(0)).text_color(theme_color("text_muted")).text_ellipsis().overflow_hidden())]).with_style(style().min_height(px(18)).gap(px(6)).items_center()));
        nodes.push(column(rows).with_key(`working-agent-${agent.id}`).with_style(style().padding_y(px(8)).gap(px(3)).min_width(px(0)).border_top(px(1)).border_color(theme_color("border"))));
    }
    column(nodes).with_key("awake-agent-list").accessibility_role("dialog").accessibility_label("工作中的 Agent 列表")
      .with_style(style().width(px(420)).max_height(px(360)).overflow_y_scroll().padding_x(px(12)).padding_y(px(10)).gap(px(8)).radius(px(5)).border(px(1)).border_color(theme_color("border")).background(theme_color("surface_raised")).text_color(theme_color("text_primary")))
}
fn awake_checkbox(ctx) {
    let checked=ctx.get_state("awake_enabled");let agents=awake_agents(ctx);
    let checkbox=text(if checked {"✓"} else {""}).with_key("keep-awake-checkbox")
      .with_style(style().width(px(14)).height(px(14)).line_height(px(12)).flex_shrink(false).text_center().font_size(px(11)).font_weight(400).radius(px(3)).border(px(1)).border_color(if checked {theme_color("accent")} else {theme_color("text_muted")}).background(if checked {theme_color("accent")} else {theme_color("surface")}).text_color(theme_color("on_accent")))
      .accessibility_role("checkbox").accessibility_label("Agent 工作时保持唤醒").accessibility_checked(checked).tab_index(0)
      .on_key_value("space",Fn("awake_toggle"),()).on_key_value("enter",Fn("awake_toggle"),()).on_click(Fn("awake_toggle"));
    let trigger=row([
        text("保持唤醒").with_style(style().font_size(px(12)).font_weight(400).line_height(px(18))),
        text(`${agents.len()}`).with_key("working-agent-count").with_style(style().font_size(px(10)).font_weight(500).line_height(px(14)).min_width(px(18)).padding_x(px(4)).text_center().radius(px(8)).background(theme_color("surface")).text_color(if ctx.get_state("awake_active") {theme_color("success")} else {theme_color("text_muted")})),
        text("▾").with_style(style().font_size(px(10)).font_weight(400).text_color(theme_color("text_muted")))
    ]).with_style(style().height(px(24)).gap(px(5)).items_center().hover(style().background(theme_color("surface_hover"))))
      .accessibility_role("button").accessibility_label(`查看 ${agents.len()} 个工作中的 Agent`);
    row([checkbox,overlay(trigger,awake_menu(ctx),#{id:"awake-agents",kind:"popover",placement:"bottom",open:ctx.get_state("awake_open"),gap:6,modal:false,dismiss_on_escape:true,dismiss_on_outside:true,match_trigger_width:false,initial_focus:"first"}).on_open_change(Fn("awake_open_changed"))])
      .with_key("keep-awake").with_style(style().height(px(24)).flex_shrink(false).padding_x(px(7)).gap(px(6)).items_center().radius(px(3)).background(theme_color("surface_raised")))
}

// File rows include menus and controls; eagerly rebuilding a few screens of
// these on every timer tick already stalls input, well below 200 files.
fn virtualize_files(s) {s != () && s.files.len()>40}
fn sync_file_rows(ctx) {
    let s=ctx.get_state("snapshot");
    if !virtualize_files(s) {ctx.set_state("large_file_rows",());return;}
    ctx.set_state("large_file_rows",ctx.call_capability("alloy.boot","file_rows",#{files:s.files,checked:inclusion(ctx),partial:partials(ctx),collapsed:ctx.get_state("collapsed"),filter:ctx.get_state("filter")}));
}
fn sidebar_file(ctx,f,merging,included,mixed) {
    let selected = if ctx.get_state("selecting") {ctx.get_state("pending_path") == f.path} else {ctx.get_state("doc") != () && ctx.get_state("doc").path == f.path};
    let color = if f.conflict || f.index == "D" || f.work == "D" {theme_color("danger")} else if f.index == "?" || f.index == "A" {theme_color("success")} else {theme_color("accent")};
    let parts = f.path.split("/"); let name = parts[parts.len()-1];
    let directory = if parts.len() > 1 { f.path.sub_string(0, f.path.len()-name.len()-1) } else {""};
    let status = if f.conflict {"!"} else if f.index == "?" {"?"} else if f.index != " " {f.index} else {f.work};
    let label = row([
        text(status).with_style(style().width(px(14)).flex_shrink(false).font_family("Menlo").font_size(px(11)).text_center().text_color(color)),
        text(name).with_style(style().flex_shrink(false).text_color(color)),
        text(directory).with_style(style().text_color(theme_color("text_muted")).min_width(px(0)).text_ellipsis().overflow_hidden())
    ]).with_style(style().height(relative(1)).flex_grow().min_width(px(0)).gap(px(5)).items_center().whitespace_nowrap().overflow_hidden())
        .with_key(`file-label-${f.path}`).accessibility_label(f.path).on_click_value(Fn("select"),f.path).disabled(navigation_blocked(ctx));
    let row_style = style().height(px(26)).min_height(px(26)).flex_shrink(false).padding_left(px(22)).padding_right(px(6)).gap(px(6)).items_center();
    let row_style = row_style.radius(px(3)).background(if selected {theme_color("selection")} else {theme_color("surface_raised")}).hover(style().background(theme_color("surface_hover")));
    let file_row = row([check_box(ctx,`Stage ${f.path}`,included,mixed,Fn("toggle_include"),f.path,!f.conflict && !merging),label]).with_key(`file-${f.path}`).with_style(row_style).on("pointer_down",Fn("file_context_request").curry(f.path));
    if ctx.get_state("file_menu") != f.path { return file_row; }
    let anchor = ctx.get_state("file_menu_anchor");
    menu::Menu(#{key:`file-menu-${f.path}`,label:`Actions for ${f.path}`,trigger:file_row,open:true,active_value:"open-file",anchor:if anchor == () { #{x:0.0,y:0.0,width:0.0,height:0.0} } else { anchor },activate_on_trigger:false,items:[#{kind:"item",value:"open-file",label:"Open",disabled:f.work == "D" || f.index == "D" && f.work == " "},#{kind:"item",value:"open-folder",label:"Open Folder"},#{kind:"separator"},#{kind:"item",value:"add-to-gitignore",label:"Add to .gitignore",disabled:f.path == ".gitignore" || merging || active_busy(ctx) || ctx.get_state("selecting") || dirty(ctx)},#{kind:"item",value:"rollback",label:"Rollback",disabled:!can_rollback(ctx,f.path) || merging || active_busy(ctx) || ctx.get_state("selecting") || dirty(ctx)},#{kind:"item",value:"delete-file",label:"Delete",disabled:f.work == "D" || f.index == "D" && f.work == " " || merging || active_busy(ctx) || ctx.get_state("selecting") || dirty(ctx)}],on_open_change:Fn("file_menu_open").curry(f.path),on_action:Fn("file_action").curry(f.path)})
}
fn sidebar_virtual_row(merging,ctx,payload) {
    let item=payload.item;
    if item.kind=="file" {return sidebar_file(ctx,item.file,merging,item.included,item.mixed);}
    sidebar_group(ctx,item.group,item.count,item.total,item.mixed,item.folded,item.paths,merging)
}
fn sidebar_virtual_list(ctx,s,items) {
    let config=#{key:`file-list-${s.root}`,label:"Changed files",data:items,estimated_height:26,fill_height:true,overdraw_pixels:104};
    let d=ctx.get_state("doc");
    let path=if ctx.get_state("selecting") {ctx.get_state("pending_path")} else if d!=() {d.path} else {""};
    if path!="" && path.to_lower().contains(ctx.get_state("filter").to_lower()) {
        let groups=ctx.get_state("collapsed");
        for file in s.files {if file.path==path {
            let group=file_group(file);
            if groups==() || !(group in groups && groups[group]) {config.reveal_key=`file-${path}`;}
            break;
        }}
    }
    virtual_collection(config,Fn("sidebar_virtual_row").curry(s.merging)).with_key("file-list").with_style(style().flex_grow().min_height(px(0)))
}
fn toggle_visible_group(ctx,group) {
    let paths=ctx.call_capability("alloy.boot","file_rows",#{files:ctx.get_state("snapshot").files,group:group,filter:ctx.get_state("filter")});
    toggle_group(ctx,paths);
}
fn sidebar_group(ctx,group,count,total,mixed,folded,paths,merging) {
    let title=row([text(if folded {"›"} else {"⌄"}),text(group).with_style(style().font_weight(600)),small(`${total} files`)])
        .with_style(style().flex_grow().gap(px(6)).items_center()).on_click_value(Fn("collapse_group"),group);
    row([check_box(ctx,`Stage ${group}`,count==total && !mixed,mixed || (count>0 && count<total),if paths==() {Fn("toggle_visible_group")} else {Fn("toggle_group")},if paths==() {group} else {paths},group!="Merge Conflicts" && !merging),title])
        .with_key(`group-${group}`).with_style(style().height(px(28)).min_height(px(28)).flex_shrink(false).padding_x(px(6)).gap(px(6)).items_center())
}

fn commit_actions(ctx,enabled) {
    let info = active_commit_info(ctx);
    if info != () && info.op == "ai_commit" {
        let cancelling = "cancelling" in info && info.cancelling;
        let label = if cancelling { "正在取消…" } else { info.label };
        let cancel_btn = button(ctx, if cancelling { "正在取消…" } else { "取消" }, Fn("cancel_commit"), (), !cancelling)
            .with_key("ai-commit-cancel").accessibility_label("取消当前提交")
            .disabled(cancelling)
            .with_style(style().height(px(28)).padding_x(px(10)).padding_y(px(4)).flex_shrink(false).border(px(1)).border_color(theme_color("danger")).text_color(theme_color("danger")));
        return row([
            text(label).with_style(style().font_size(px(12)).text_color(theme_color("text_muted")).flex_grow().min_width(px(0)).whitespace_nowrap().text_ellipsis().overflow_hidden()),
            cancel_btn
        ]).with_key("commit-actions").with_style(style().gap(px(8)).items_center());
    }
    let primary=button(ctx,"Commit",Fn("ai_commit"),(),enabled)
        .with_key("ai-commit").accessibility_label(shortcut_label(ctx,"Commit","alloy.ai_commit"))
        .with_style(style().height(px(28)).padding_y(px(4)).flex_shrink(false).border(px(1)).border_color(theme_color("accent")).background(theme_color("accent")).text_color(theme_color("on_accent")).hover(style().background(theme_color("accent_hover"))));
    let push=button(ctx,"Commit and Push",Fn("ai_commit_push"),(),enabled)
        .with_key("ai-commit-push").accessibility_label(shortcut_label(ctx,"Commit and Push","alloy.ai_commit_push"))
        .with_style(style().height(px(28)).padding_y(px(4)).flex_shrink(false).border(px(1)).border_color(theme_color("border")));
    let tag=button(ctx,"Commit, Push & Tag",Fn("ai_commit_tag"),(),enabled)
        .with_key("ai-commit-tag").accessibility_label(shortcut_label(ctx,"Commit, Push & Tag","alloy.ai_commit_tag"))
        .with_style(style().height(px(28)).padding_y(px(4)).flex_shrink(false).border(px(1)).border_color(theme_color("border")));
    row([primary,push,tag]).with_key("commit-actions").with_style(style().gap(px(4)).items_center())
}

fn sidebar(ctx,s) {
    let virtualized=virtualize_files(s);
    let items = []; let checked = inclusion(ctx); let partial = partials(ctx); let groups = ctx.get_state("collapsed");
    let filter = ctx.get_state("filter").to_lower();
    if virtualized {
        items=ctx.get_state("large_file_rows");
    } else {
        for group in ["Merge Conflicts", "Changes", "Unversioned Files"] {
            let files = []; let paths = []; let count = 0; let mixed = false;
            for file in s.files {
                if file_group(file) != group || (filter != "" && !file.path.to_lower().contains(filter)) { continue; }
                files.push(file); paths.push(file.path);
                if file.path in checked && checked[file.path] { count += 1; }
                if file.path in partial { mixed = true; }
            }
            if files.len() == 0 { continue; }
            let folded = groups != () && group in groups && groups[group];
            items.push(sidebar_group(ctx,group,count,files.len(),mixed,folded,paths,s.merging));
            if folded { continue; }
            for f in files {
                let included=f.path in checked && checked[f.path];let mixed=f.path in partial;
                items.push(sidebar_file(ctx,f,s.merging,included,mixed));
            }
        }
    }
    let can_commit = selected_count(ctx) > 0 && !ctx.get_state("selecting") && !dirty(ctx);
    let footer = [
        row([small("AI provider"),acp_agent_selector(ctx)]).with_style(style().items_center().justify_between()),
        textarea::Textarea(#{key:`commit-${ctx.get_state("focus_commit_id")}`,autofocus:ctx.get_state("focus_commit_id")>0,label:"Commit message",value:ctx.get_state("commit"),placeholder:"生成的提交信息会显示在这里",read_only:!s.merging,on_change:Fn("commit_change"),min_rows:4,max_rows:10})
    ];
    if s.merging {
        let unresolved=conflict_count(s);
        footer.push(small(if unresolved>0 {`${unresolved} conflict files remaining`} else {"All conflicts resolved · commit to finish the merge"}));
        footer.push(button(ctx,"Commit merge",Fn("commit_index"),(),unresolved==0 && has_message(ctx)));
        footer.push(button(ctx,"Abort merge…",Fn("abort_merge_prompt"),(),true));
    }
    if ctx.get_state("advanced") && !s.merging { footer.push(button(ctx,"Commit staged index",Fn("commit_index"),(),has_message(ctx))); }
    footer.push(commit_actions(ctx,can_commit));
    column([
        row([
            text(if s.merging {"Merge"} else {"Commit"}).with_style(style().font_size(px(14)).font_weight(600).flex_shrink(false).whitespace_nowrap()),
            button(ctx,"Refresh",Fn("refresh"),(),true).with_style(style().flex_shrink(false).whitespace_nowrap()),
            button(ctx,"Format",Fn("format_files"),(),!s.merging && s.files.len()>0).with_style(style().flex_shrink(false).whitespace_nowrap()),
            button(ctx,"Rollback all",Fn("rollback_all"),(),!s.merging && s.files.len()>0).with_style(style().flex_shrink(false).whitespace_nowrap()),
            button(ctx,if ctx.get_state("advanced") {"Hide staging"} else {"Staging…"},Fn("staging_toggle"),(),true).with_style(style().flex_shrink(false).whitespace_nowrap())
        ]).with_style(style().padding_x(px(4)).gap(px(4)).items_center().overflow_x_scroll()),
        input::Input(#{key:`filter-${ctx.get_state("focus_filter_id")}`,autofocus:ctx.get_state("focus_filter_id")>0,label:"Filter changed files",value:ctx.get_state("filter"),placeholder:"Filter files…",on_change:Fn("filter_change"),part_styles:#{input:style().height(px(26)).font_size(px(12))}}),
        if virtualized {sidebar_virtual_list(ctx,s,items)}
        else {column(items).with_key("file-list").with_style(style().flex_grow().min_height(px(0)).overflow_y_scroll())},
        column(footer).with_style(style().border_top(px(1)).border_color(theme_color("border")).padding_top(px(6)).gap(px(5)))
    ]).with_style(style().width(px(350)).min_height(px(0)).flex_shrink(false).padding(px(6)).gap(px(4)).border_right(px(1)).border_color(theme_color("border")).background(theme_color("surface_raised")))
}
fn diff_path_bar(ctx,path,old_path,key) {
    let root=ctx.get_state("snapshot").root;
    let full_path=`${root}/${path}`;
    let label=if old_path=="" {full_path} else {`${root}/${old_path} → ${full_path}`};
    let trigger=text(label).selectable(true).accessibility_label(`File path: ${label}`).with_style(style().font_size(px(11)).font_family("Menlo").min_width(px(0)).whitespace_nowrap().text_ellipsis().overflow_hidden().text_color(theme_color("text_muted")));
    let path_node=tooltip::Tooltip(#{key:key,label:label,trigger:trigger,content:text(label),placement:"bottom"}).with_style(style().flex_grow().min_width(px(0)));
    let copied=ctx.get_state("copied_path")==full_path;
    let copy_btn=button(ctx,if copied {"已复制"} else {"复制"},Fn("copy_file_path"),full_path,true)
        .with_key(`${key}-copy`)
        .accessibility_label(`Copy file path: ${full_path}`)
        .disabled(false)
        .with_style(style().font_size(px(11)).padding_x(px(6)).padding_y(px(1)).flex_shrink(false).whitespace_nowrap());
    row([path_node,copy_btn]).with_key(`${key}-bar`).with_style(style().height(px(26)).min_height(px(26)).flex_shrink(false).min_width(px(0)).padding_x(px(10)).gap(px(8)).items_center().background(theme_color("surface_raised")))
}
fn conflict_count(s) {let count=0;for file in s.files {if file.conflict {count+=1;}} count}
fn merge_markers(ctx) {for line in ctx.get_state("draft").split("\n") {for prefix in ["<<<<<<<","|||||||","=======",">>>>>>>"] {if line.starts_with(prefix) {return true;}}} false}
fn abort_merge_prompt(ctx,payload) {if guard(ctx) {ctx.set_state("confirm","abort-merge");}}
fn abort_merge_now(ctx,payload) {if guard(ctx) {request(ctx,"abort_merge",#{});}}
fn merge_side_deleted(ctx,d,side) {for file in ctx.get_state("snapshot").files {if file.path==d.path && file.conflict {return if side=="ours" {file.index=="D"} else {file.work=="D"};}} false}
fn merge_source(ctx,d,key,label,source,side) {
    let header=row([text(label).with_style(style().font_weight(600).flex_grow()),button(ctx,if merge_side_deleted(ctx,d,side) {"Keep deletion"} else if side=="ours" {"Use Local"} else {"Use Incoming"},Fn("accept_file"),side,true)]).with_style(style().height(px(32)).padding_x(px(6)).gap(px(6)).items_center().background(theme_color("surface_raised")));
    let source_view=code::CodeViewer(#{key:key,source:source,file_name:d.path,label:label,show_line_numbers:true,wrap:"none"}).with_style(style().flex_grow().min_width(px(0)).min_height(px(0)));
    column([header,source_view]).with_key(`${key}-pane`).with_style(style().flex_basis(px(0)).flex_grow().min_width(px(0)).min_height(px(0)))
}
fn merge_view(ctx,d) {
    let result_header=row([text("RESULT").with_style(style().font_weight(600).flex_grow()),small(if dirty(ctx) {"● Unsaved"} else {"Saved"})]).with_style(style().height(px(32)).padding_x(px(6)).gap(px(6)).items_center().background(theme_color("selection")));
    let result_editor=textarea::Textarea(#{key:`merge-result-${d.path}`,label:"Final merged version",value:ctx.get_state("draft"),rows:24,on_change:Fn("draft_change"),disabled:ctx.get_state("busy") || ctx.get_state("selecting"),part_styles:#{root:style().flex_grow().min_height(px(0)),editor:style().font_family("Menlo").font_size(px(12)).radius(px(0)).border(px(0)).height(relative(1))}}).with_style(style().flex_grow().min_height(px(0)));
    let result=column([result_header,result_editor]).with_key("merge-result-pane").with_style(style().flex_basis(px(0)).flex_grow().min_width(px(0)).min_height(px(0)).overflow_y_scroll());
    row([merge_source(ctx,d,"merge-local","LOCAL",d.ours,"ours"),result,merge_source(ctx,d,"merge-incoming","INCOMING",d.theirs,"theirs")]).with_key("three-way-merge").with_style(style().flex_grow().min_width(px(0)).min_height(px(0)).gap(px(1)))
}
fn content(ctx) {
    let d = ctx.get_state("doc");
    if d == () {
        return column([text("Select a file to review").with_style(style().typography("display")),small("Choose a changed file on the left. File changes refresh automatically.")])
            .with_style(style().flex_grow().items_center().justify_center().gap(px(12)));
    }
    let source_key = `work:${d.path}`;
    let show_image = show_image_preview(ctx,d,source_key);
    let toolbar = [
        navigation_button(ctx,"←",Fn("previous_file"),(),true), navigation_button(ctx,"→",Fn("next_file"),(),true),
        button(ctx,if ctx.get_state("editor") {"Hide editor"} else {"Edit"},Fn("edit"),(),d.editable),
        select::Select(#{key:"viewer-mode",label:"Diff layout",options:[#{value:"split",label:"Side-by-side viewer"},#{value:"unified",label:"Unified viewer"}],value:ctx.get_state("mode"),open:ctx.get_state("mode_open"),query:"",empty_text:"No options",size:"xs",width:px(176),on_change:Fn("set_mode"),on_open_change:Fn("mode_open")}),
        select::Select(#{key:"whitespace",label:"Whitespace comparison",options:[#{value:"exact",label:"Do not ignore"},#{value:"ignore_changes",label:"Ignore changes"},#{value:"ignore_all",label:"Ignore all spaces"}],value:ctx.get_state("whitespace"),open:ctx.get_state("whitespace_open"),query:"",empty_text:"No options",size:"xs",width:px(156),on_change:Fn("whitespace_change"),on_open_change:Fn("whitespace_open")})
    ];
    toolbar.push(navigation_button(ctx,if ctx.get_state("hide_unchanged") {"Show all lines"} else {"Hide unchanged"},Fn("toggle_unchanged"),(),true));
    if "audio" in d && d.audio != () { toolbar = [navigation_button(ctx,"←",Fn("previous_file"),(),true),navigation_button(ctx,"→",Fn("next_file"),(),true),small("Audio preview")]; }
    if show_image { toolbar = [navigation_button(ctx,"←",Fn("previous_file"),(),true),navigation_button(ctx,"→",Fn("next_file"),(),true),small("Image preview"),navigation_button(ctx,if ctx.get_state("image_actual") {"Reduced size"} else {"Actual size (100%)"},Fn("image_zoom"),(),true)]; }
    if image_source_available(d) { toolbar.insert(2,image_source_button(ctx,d,source_key)); }
    if d.conflict {toolbar=[navigation_button(ctx,"←",Fn("previous_file"),(),true),navigation_button(ctx,"→",Fn("next_file"),(),true),small("Merge conflict · edit the center result")];}
    if dirty(ctx) { toolbar.push(button(ctx,"Save",Fn("save"),(),d.editable)); toolbar.push(button(ctx,"Discard",Fn("discard"),(),true)); }
    if ctx.get_state("advanced") && !d.conflict {
        toolbar.push(tab(ctx,"Local","work")); toolbar.push(tab(ctx,"Staged","staged"));
        toolbar.push(button(ctx,"Stage",Fn("stage"),(),!d.conflict)); toolbar.push(button(ctx,"Unstage",Fn("unstage"),(),!d.conflict));
    }
    let old_path="";for file in ctx.get_state("snapshot").files {if file.path==d.path {old_path=file.old_path;}}
    let children = [document_tabs(ctx,d),diff_path_bar(ctx,d.path,old_path,"work-diff-path"),row(toolbar).with_style(style().height(px(34)).flex_shrink(false).gap(px(4)).padding_x(px(6)).items_center().overflow_x_scroll().background(theme_color("surface_raised")))];
    if show_image {
        let panes = [];
        if !d.added { panes.push(image_pane(ctx,`image-left-${d.path}`,d.images.left,"HEAD",false)); }
        panes.push(image_pane(ctx,`image-right-${d.path}`,d.images.right,if d.staged {"Staged version"} else {"Current version"},d.added));
        children.push(row(panes).with_style(style().flex_grow().min_width(px(0)).min_height(px(0)).gap(px(1))));
    }
    else if "audio" in d && d.audio != () {
        let panes=[];
        if !d.added {panes.push(audio_pane(ctx,d.audio.left,"HEAD"));}
        panes.push(audio_pane(ctx,d.audio.right,if d.staged {"Staged version"} else {"Current version"}));
        children.push(row(panes).with_style(style().flex_grow().min_width(px(0)).min_height(px(0))));
    }
    else if d.note != "" { children.push(text(d.note).with_style(style().padding(px(24)).text_color(theme_color("warning")))); }
    else if d.conflict {
        children.push(row([small("MERGE · Local → Result ← Incoming"),button(ctx,"Base",Fn("base_toggle"),(),true),button(ctx,"Mark resolved",Fn("resolve"),(),!merge_markers(ctx)),button(ctx,"Resolve as deletion",Fn("delete_prompt"),(),true)]).with_style(style().gap(px(6)).items_center().overflow_x_scroll()));
        children.push(merge_view(ctx,d));
        if ctx.get_state("base_view") {
            children.push(code::CodeViewer(#{key:`base-${d.path}`,source:d.base,file_name:d.path,label:"COMMON ANCESTOR"}).with_style(style().height(px(160))));
        }
        let actions = [];
        let number = 0;
        for line in ctx.get_state("draft").split("\n") {
            if line.starts_with("<<<<<<<") {
                actions.push(small(`Block ${number+1}`));
                for choice in ["ours","theirs","both"] { let label=if choice=="ours" {"Local"} else if choice=="theirs" {"Incoming"} else {"Both"};actions.push(button(ctx,label,Fn("choose"),#{number:number,choice:choice},true)); }
                number += 1;
            }
        }
        children.push(row(actions).with_key("conflict-actions").with_style(style().gap(px(6)).overflow_x_scroll().min_height(px(28))));
    } else {
        if d.added {
            children.push(row([text(if d.staged {"Staged version"} else {"Current version"}),small(d.path)]).with_style(style().height(px(26)).flex_shrink(false).padding_x(px(8)).gap(px(8)).items_center().background(theme_color("surface_raised"))));
            children.push(code::CodeViewer(#{key:`added-${d.path}-${d.staged}`,source:ctx.get_state("draft"),file_name:d.path,label:"Current version",part_styles:#{root:style().border(px(0)),line:style().background(rgba(0x284434ff)),gutter:style().background(rgba(0x284434ff)),text:style().font_family("Menlo").font_size(px(13))}}).tab_index(0).with_style(style().flex_grow().min_height(px(0)).min_width(px(0))));
        } else {
            children.push(viewer(ctx,`diff-${d.path}-${d.staged}`,d.left,ctx.get_state("draft"),"HEAD",if d.staged {"Staged version"} else {"Current version"},d.path,ctx.get_state("mode")));
        }
        if ctx.get_state("whitespace") != "exact" { children.push(small("Choose Do not ignore to select or restore exact change blocks.")); }

    }
    if !show_image && ctx.get_state("editor") && d.editable && !d.conflict { children.push(editor(ctx,d)); }
    column(children).disabled(ctx.get_state("selecting")).with_style(style().flex_grow().min_width(px(0)).min_height(px(0)))
}
fn project_form(ctx) {
    let open = ctx.get_state("add_project");
    let busy = ctx.get_state("busy");
    let target = ctx.get_state("add_project_path");
    target.trim();
    let header_row = row([
        text("添加项目").with_style(style().font_size(px(16)).font_weight(700).flex_grow()),
        button(ctx,"×",Fn("project_add"),(),true).with_key("add-project-close").with_style(style().padding_x(px(8)).padding_y(px(2)))
    ]).with_style(style().items_center().gap(px(8)));
    let browse_style = style().padding_x(px(12)).padding_y(px(6)).border(px(1)).border_color(theme_color("accent"));
    let browse_style = browse_style.background(theme_color("accent")).text_color(theme_color("on_accent")).hover(style().background(theme_color("accent_hover")));
    let browse_btn = button(ctx,"选择文件夹…",Fn("browse"),(),!busy).with_key("add-project-browse").with_style(browse_style);
    let browse_row = row([browse_btn, small("打开 macOS 目录选择器（也可按 ⌘O）")]).with_style(style().items_center().gap(px(10)));
    let path_input = input::Input(#{
        key:"repository",
        label:"或输入本地仓库路径",
        value:ctx.get_state("add_project_path"),
        placeholder:"/path/to/repository",
        on_change:Fn("add_project_path_change"),
        on_submit:Fn("open_add_project"),
        disabled:busy
    });
    let footer_row = row([
        row([]).with_style(style().flex_grow()),
        button(ctx,"取消",Fn("project_add"),(),!busy).with_key("add-project-cancel"),
        button(ctx,"打开",Fn("open_add_project"),(),!busy && target != "").with_key("add-project-open")
    ]).with_style(style().gap(px(8)).items_center());
    let panel_style = style().width(px(520)).padding(px(18)).gap(px(12)).radius(px(6));
    let panel_style = panel_style.border(px(1)).border_color(theme_color("border")).background(theme_color("surface")).text_color(theme_color("text_primary"));
    let panel = column([
        header_row,
        small("从系统访达选择 Git 仓库文件夹，或直接输入本地路径。"),
        browse_row,
        path_input,
        footer_row
    ]).accessibility_role("dialog").accessibility_label("添加项目").with_style(panel_style);
    overlay(
        row([]),
        panel,
        #{
            id:"add-project-dialog",
            kind:"dialog",
            placement:"center",
            open:open,
            gap:0,
            modal:true,
            dismiss_on_escape:true,
            dismiss_on_outside:true,
            initial_focus:"first"
        }
    ).with_key("add-project-dialog").on_open_change(Fn("project_add_open_change"))
}
fn project_virtual_row(ctx,payload) {
    let p=payload.item;let s=ctx.get_state("snapshot");
    let active=s!=() && s.root==p.root;
    let committing=repo_committing(ctx,p.root);
    let results=commit_result_map(ctx);
    let finished=if p.root in results {results[p.root]} else {()};
    let title_items=[text(if active {`✓ ${p.name}`} else {p.name}).with_style(style().font_weight(600).flex_shrink(false))];
    if committing {
        title_items.push(text("提交中…").with_style(style().typography("caption").font_weight(600).text_color(theme_color("accent")).flex_shrink(false)));
    } else if finished!=() {
        title_items.push(text(if finished.ok {"✓ 已提交"} else {"! 提交失败"}).with_style(style().typography("caption").font_weight(600).text_color(if finished.ok {theme_color("success")} else {theme_color("danger")}).flex_shrink(false)));
    }
    title_items.push(small(p.branch));
    title_items.push(small(p.root).with_style(style().flex_grow().min_width(px(0)).text_ellipsis().overflow_hidden()));
    let counts=if p.error!="" {text("! Repository unavailable · choose to retry").with_style(style().text_color(theme_color("danger")).font_weight(600))} else {git_metrics(`project-status-${p.root}`,p,false)};
    column([
        row(title_items).with_style(style().gap(px(12)).items_center().whitespace_nowrap()),
        counts
    ]).with_key(`project-${p.root}`).with_style(style().height(px(54)).min_height(px(54)).flex_shrink(false).padding_x(px(12)).padding_y(px(6)).gap(px(2)).background(if active {theme_color("selection")} else {theme_color("surface_raised")}).hover(style().background(theme_color("surface_hover"))))
    .tab_index(0).on_key_value("enter",Fn("project_choose"),p.root).accessibility_role("button").accessibility_label(`Open project ${p.root}`).on("pointer_up",Fn("project_pointer").curry(p.root)).disabled(ctx.get_state("busy") || ctx.get_state("selecting"))
}
fn project_menu(ctx) {
    if !ctx.get_state("projects_open") { return row([]); }
    let nodes=[small(if ctx.get_state("summaries_error")!="" {ctx.get_state("summaries_error")} else if ctx.get_state("projects_loading") || ctx.get_state("summaries_pending") {"Refreshing project summaries…"} else {"Recent projects · refreshed automatically · remote counts reflect the last Fetch"}).with_style(style().padding_x(px(10)))];
    let projects=ctx.get_state("project_rows");
    if projects.len()>0 {
        let height=if projects.len()>5 {324} else {projects.len()*54};
        nodes.push(virtual_collection(#{key:"recent-projects",label:"Recent projects",data:projects,estimated_height:54,height:height,overdraw_pixels:108},Fn("project_virtual_row")).with_key("project-list"));
    } else if !ctx.get_state("projects_loading") {nodes.push(small("No recent projects. Add a repository to begin."));}
    column(nodes).with_key("project-menu").with_style(style().width(px(960)).flex_shrink(false).padding(px(6)).gap(px(3)).background(theme_color("surface_raised")))
}
fn acp_config_page(ctx) {
    let agents=acp_agent_list(ctx);let rows=[];
    for agent in agents {
        rows.push(row([
            column([text(agent.name).with_style(style().font_weight(600)),small(acp_agent_command(agent))]).with_style(style().flex_grow().gap(px(2))),
            button(ctx,if ctx.get_state("selected_model")=="" && ctx.get_state("selected_acp")==agent.name {"Selected"} else {"Select"},Fn("acp_select_change"),agent.name,(ctx.get_state("selected_model")!="" || ctx.get_state("selected_acp")!=agent.name) && !ctx.get_state("busy")),
            button(ctx,"Remove",Fn("acp_remove_agent"),agent.name,agents.len()>1 && !ctx.get_state("busy"))
        ]).with_key(`acp-agent-${agent.name}`).with_style(style().padding(px(8)).gap(px(8)).items_center().background(theme_color("surface_raised"))));
    }
    for model in direct_model_list(ctx) {
        rows.push(row([
            column([text(`模型 · ${model.name}`).with_style(style().font_weight(600)),small(`${model.model} · ${model.base_url}`),small(if model.has_api_key {"API Key 已保存"} else {"未设置 API Key"})]).with_style(style().flex_grow().gap(px(2))),
            button(ctx,if ctx.get_state("selected_model")==model.name {"Selected"} else {"Select"},Fn("model_choose"),model.name,ctx.get_state("selected_model")!=model.name),
            button(ctx,"编辑",Fn("model_edit"),model.name,true),button(ctx,"Remove",Fn("model_remove"),model.name,true)
        ]).with_key(`direct-model-${model.name}`).with_style(style().padding(px(8)).gap(px(8)).items_center().background(theme_color("surface_raised"))));
    }
    let fields=if ctx.get_state("registration_type")=="model" {[
        select::Select(#{key:"model-protocol",label:"模型协议",options:[#{value:"openai_chat",label:"OpenAI Chat Completions"},#{value:"openai_responses",label:"OpenAI Responses"},#{value:"anthropic",label:"Anthropic Messages"}],value:ctx.get_state("model_protocol"),open:ctx.get_state("model_protocol_open"),query:"",empty_text:"No protocols",on_change:Fn("model_protocol_change"),on_open_change:Fn("model_protocol_open"),disabled:ctx.get_state("busy")}),
        input::Input(#{key:"model-base-url",label:"Base URL",value:ctx.get_state("model_base_url"),placeholder:"https://api.example.com/v1",on_change:Fn("model_base_url_change"),disabled:ctx.get_state("busy")}),
        input::Input(#{key:"model-id",label:"模型名",value:ctx.get_state("model_id"),placeholder:"服务商提供的模型 ID",on_change:Fn("model_id_change"),disabled:ctx.get_state("busy")}),
        input::Input(#{key:"model-api-key",label:"API Key（可选）",value:ctx.get_state("model_api_key"),placeholder:"新建可留空；更新时留空保留已有密钥",on_change:Fn("model_api_key_change"),disabled:ctx.get_state("busy")}),
        small("选择服务支持的协议。Base URL 可填服务根地址、/v1 地址或对应协议的完整接口地址。")
    ]} else {[
        input::Input(#{key:"acp-agent-command",label:"命令字符串",value:ctx.get_state("acp_new_command"),placeholder:"opencode acp",on_change:Fn("acp_new_command_change"),on_submit:Fn("acp_add_agent"),disabled:ctx.get_state("busy")}),
        small("命令支持参数及引号，例如 opencode acp。")
    ]};
    let active_root = if ctx.get_state("snapshot") == () {""} else {ctx.get_state("snapshot").root};
    column([
        watch_timer::WatchTimer(#{key:"watch-timer",root:active_root,on_watch:Fn("watch_event"),on_awake:Fn("awake_update"),on_audio:Fn("audio_pushed"),on_summaries:Fn("project_summaries_loaded")}),
        row([button(ctx,"← Back",Fn("acp_page_close"),(),true),text("Settings").with_style(style().font_size(px(18)).font_weight(700))]).with_style(style().gap(px(12)).items_center()),
        text("AI configuration").with_style(style().font_size(px(16)).font_weight(700)),
        small("选择 ACP 代理或直连模型，用于生成并提交 Commit message。"),
        if agents.len()==0 && ctx.get_state("projects_loading") {small("Loading saved ACP agents…")} else {small("已注册的 ACP 代理和直连模型")},
        column(rows).with_style(style().gap(px(4))),
        small("手动注册"),
        row([button(ctx,"ACP 代理",Fn("registration_type_change"),"acp",ctx.get_state("registration_type")!="acp"),button(ctx,"直连模型",Fn("registration_type_change"),"model",ctx.get_state("registration_type")!="model")]).with_style(style().gap(px(8))),
        input::Input(#{key:"acp-agent-name",label:"名称",value:ctx.get_state("acp_new_name"),placeholder:"e.g. Xiaoli work",on_change:Fn("acp_new_name_change"),disabled:ctx.get_state("busy")}),
        column(fields).with_style(style().gap(px(12))),
        row([button(ctx,if ctx.get_state("busy") {"保存中…"} else {"注册 / 更新"},if ctx.get_state("registration_type")=="model" {Fn("model_register")} else {Fn("acp_add_agent")},(),!ctx.get_state("busy") && !ctx.get_state("projects_loading"))]).with_style(style().gap(px(8))),
        text(ctx.get_state("acp_message")).with_key("acp-settings-status").with_style(style().font_size(px(13))),
        pre_commit_settings_section(ctx),
        small("配置自动保存，无需手动编辑配置文件。")
    ]).with_style(style().flex_grow().overflow_y_scroll().padding(px(28)).gap(px(12)).background(theme_color("surface")))
}
fn pre_commit_check_option(ctx, key, field, label, enabled) {
    let checked=ctx.get_state(`pre_commit_${field}`);
    let can_click=enabled && !ctx.get_state("busy") && !ctx.get_state("projects_loading");
    let box=check_box(ctx,label,checked,false,Fn("pre_commit_toggle"),field,can_click).with_key(key);
    row([box,text(label).with_style(style().font_size(px(13)))]).with_style(style().gap(px(6)).items_center())
}
fn pre_commit_settings_section(ctx) {
    let enabled=ctx.get_state("pre_commit_enabled");
    let s=ctx.get_state("snapshot");
    let busy=ctx.get_state("busy") || ctx.get_state("projects_loading");
    let nodes=[
        text("提交前检查 (Pre-Commit)").with_style(style().font_size(px(16)).font_weight(700)),
        small("提交前按暂存文件自动检测并执行格式检查，未通过时阻止提交并展示详情（仅检查，不修改文件）。"),
        pre_commit_check_option(ctx,"pre-commit-enabled","enabled","启用提交前检查",true),
        row([
            pre_commit_check_option(ctx,"pre-commit-rust","rust","Rust (cargo fmt --check)",enabled),
            pre_commit_check_option(ctx,"pre-commit-go","go","Go (gofmt -l)",enabled),
            pre_commit_check_option(ctx,"pre-commit-js","js","JS/TS (biome / prettier / eslint)",enabled)
        ]).with_style(style().gap(px(16)).items_center())
    ];
    if s != () {
        nodes.push(small(`当前仓库：${s.root}`));
        nodes.push(input::Input(#{key:"pre-commit-repo-command",label:"当前仓库自定义命令（可选，填写后覆盖自动检测）",value:ctx.get_state("pre_commit_repo_cmd_input"),placeholder:"例如：cargo fmt --manifest-path shared/core/Cargo.toml -- --check",on_change:Fn("pre_commit_repo_cmd_change"),on_submit:Fn("pre_commit_save_repo_cmd"),disabled:busy || !enabled}));
        nodes.push(row([
            button(ctx,"保存仓库命令",Fn("pre_commit_save_repo_cmd"),(),!busy && enabled).with_key("pre-commit-save-repo-cmd"),
            button(ctx,"恢复自动检测",Fn("pre_commit_clear_repo_cmd"),(),!busy && enabled).with_key("pre-commit-clear-repo-cmd")
        ]).with_style(style().gap(px(8))));
    }
    column(nodes).with_key("pre-commit-settings").with_style(style().padding_top(px(12)).gap(px(10)).border_top(px(1)).border_color(theme_color("border")))
}
fn history_request(ctx,op,extra) {
    audio_stop(ctx);
    if ctx.get_state("busy") || ctx.get_state("selecting") {return;}
    let s=ctx.get_state("snapshot");if s==() {return;}
    watch_invalidate(ctx);
    let data=#{op:op,root:s.root};for key in extra.keys() {data[key]=extra[key];}
    ctx.set_state("busy",true);sync_update_guard(ctx);status(ctx,"Loading Git history…");
    ctx.start_task("alloy.git","execute",data,Fn("history_loaded"),Fn("history_failed"));
}
fn history_failed(ctx,error) {ctx.set_state("busy",false);status(ctx,`${error}`);}
fn history_commits(ctx) {let value=ctx.get_state("history_commits");if value==() {[]} else {value}}
fn history_toggle(ctx,payload) {
    if !guard(ctx) || ctx.get_state("snapshot")==() {return;}
    if ctx.get_state("tree_mode") {tree_close(ctx);}
    watch_invalidate(ctx);audio_stop(ctx);ctx.set_state("log_mode",!ctx.get_state("log_mode"));
    if ctx.get_state("log_mode") {history_request(ctx,"history",#{skip:0});}
}
fn history_more(ctx,payload) {history_request(ctx,"history",#{skip:history_commits(ctx).len()});}
fn history_select(ctx,id) {
    if ctx.get_state("busy") {return;}
    ctx.set_state("history_selected",id);ctx.set_state("history_details",());ctx.set_state("history_doc",());ctx.set_state("history_file","");
    history_request(ctx,"history_commit",#{commit_id:id});
}
fn history_loaded(ctx,result) {
    ctx.set_state("busy",false);
    if !result.ok {status(ctx,result.message);return;}
    let s=ctx.get_state("snapshot");if s==() || !ctx.get_state("log_mode") || result.history_root!=s.root {return;}
    if result.history_op=="history" {
        let commits=if result.history_skip==0 {[]} else {history_commits(ctx)};
        for commit in result.history.commits {commits.push(commit);}
        ctx.set_state("history_commits",commits);ctx.set_state("history_more",result.history.has_more);
        status(ctx,`${commits.len()} local commits loaded`);
        if result.history_skip==0 {
            ctx.set_state("history_details",());ctx.set_state("history_doc",());ctx.set_state("history_file","");ctx.set_state("history_selected","");
            if commits.len()>0 {history_select(ctx,commits[0].id);}
        }
    } else if result.history_id==ctx.get_state("history_selected") {
        if result.history_op=="history_commit" {ctx.set_state("history_details",result.details);status(ctx,`Commit ${result.details.commit.id.sub_string(0,8)} · ${result.details.files.len()} changed files`);}
        else {ctx.set_state("history_doc",prepare_images(ctx,result.document));status(ctx,`Historical diff: ${result.document.path}`);}
    }
}
fn history_file_select(ctx,path) {if !ctx.get_state("busy") {ctx.set_state("history_file",path);}}
fn history_file_pointer(path,ctx,event) {
    if event.button!="left" {return;}
    history_file_select(ctx,path);
    if event.click_count>=2 {history_show_diff(ctx,path);}
}
fn history_show_diff(ctx,path) {
    if path=="" || ctx.get_state("history_details")==() {return;}
    history_request(ctx,"history_diff",#{commit_id:ctx.get_state("history_selected"),path:path});
}
fn history_diff_selected(ctx,payload) {history_show_diff(ctx,ctx.get_state("history_file"));}
fn history_close_diff(ctx,payload) {if !ctx.get_state("busy") {audio_stop(ctx);ctx.set_state("history_doc",());}}
fn history_panel(ctx,s) {
    let rows=[];
    for commit in history_commits(ctx) {
        let commit_color=if ctx.get_state("history_selected")==commit.id {theme_color("selection")} else {theme_color("surface")};
        let commit_style=style().padding_x(px(10)).padding_y(px(5)).gap(px(2)).flex_shrink(false).background(commit_color).hover(style().background(theme_color("surface_hover")));
        let commit_row=column([
            text(commit.subject).with_style(style().font_weight(500).max_height(px(38)).overflow_hidden()),
            small(`${commit.id.sub_string(0,8)}  ·  ${commit.author}  ·  ${commit.date}`)
        ]).with_key(`history-${commit.id}`).accessibility_label(`Commit ${commit.id}: ${commit.subject}`).tab_index(0).on_click_value(Fn("history_select"),commit.id).on_key_value("enter",Fn("history_select"),commit.id).disabled(ctx.get_state("busy"));
        rows.push(commit_row.with_style(commit_style));
    }
    if rows.len()==0 {rows.push(small(if ctx.get_state("busy") {"Loading commits…"} else {"No local commits yet"}));}
    let list=[row([text(`Log · ${s.branch}`).with_style(style().font_weight(600)),button(ctx,"Local Changes",Fn("history_toggle"),(),true)]).with_style(style().padding(px(6)).gap(px(8)).items_center().justify_between()),column(rows).with_key("history-list").with_style(style().flex_grow().min_height(px(0)).overflow_y_scroll())];
    if ctx.get_state("history_more") {list.push(button(ctx,"Load more commits",Fn("history_more"),(),true));}
    let details=ctx.get_state("history_details");let info=[];
    if details==() {info.push(small("Select a commit to view its message and changed files."));}
    else {
        info.push(small(`${details.commit.id} · ${details.commit.author}`));
        info.push(small(details.commit.date));
        info.push(textarea::Textarea(#{key:`history-message-${details.commit.id}`,label:"Commit message",value:details.message,read_only:true,min_rows:2,max_rows:5}));
        info.push(row([small(`${details.files.len()} changed files`),button(ctx,"Show Diff",Fn("history_diff_selected"),(),ctx.get_state("history_file")!="")]).with_style(style().gap(px(8)).items_center().justify_between()));
        if details.commit.parents.len()>1 {info.push(small("Merge commit · compared with first parent"));}
        let files=[];
        for file in details.files {
            let color=if file.status=="A" {theme_color("success")} else if file.status=="D" {theme_color("danger")} else {theme_color("accent")};
            let name=if file.old_path=="" {file.path} else {`${file.old_path} → ${file.path}`};
            let file_style=style().height(px(26)).min_height(px(26)).flex_shrink(false).gap(px(6)).padding_x(px(6)).items_center();
            file_style=file_style.background(if ctx.get_state("history_file")==file.path {theme_color("selection")} else {theme_color("surface")}).hover(style().background(theme_color("surface_hover")));
            let file_row=row([text(file.status).with_style(style().width(px(16)).text_color(color)),text(name).with_style(style().min_width(px(0)).text_ellipsis().overflow_hidden())]);
            file_row=file_row.with_key(`history-file-${file.path}`).accessibility_label(`Show historical diff for ${file.path}`).tab_index(0).on("pointer_up",Fn("history_file_pointer").curry(file.path)).on_key_value("enter",Fn("history_show_diff"),file.path).disabled(ctx.get_state("busy"));
            files.push(file_row.with_style(file_style));
        }
        info.push(column(files).with_key("history-files").with_style(style().flex_grow().min_height(px(0)).overflow_y_scroll()));
    }
    row([
        column(list).with_style(style().flex_grow().min_width(px(0)).min_height(px(0)).border_right(px(1)).border_color(theme_color("border"))),
        column(info).with_key("history-details").with_style(style().width(relative(0.45)).min_width(px(0)).min_height(px(0)).padding(px(8)).gap(px(4)))
    ]).with_key("history-panel").with_style(if ctx.get_state("history_doc")==() {style().flex_grow().min_height(px(0))} else {style().height(px(320)).min_height(px(220)).flex_shrink(false).border_top(px(1)).border_color(theme_color("border"))})
}
fn history_diff_view(ctx) {
    let d=ctx.get_state("history_doc");if d==() {return row([]);}
    let details=ctx.get_state("history_details");
    let left_label=if details.commit.parents.len()==0 {"Empty tree"} else {details.commit.parents[0].sub_string(0,8)};
    let right_label=details.commit.id.sub_string(0,8);
    let old_path="";for file in details.files {if file.path==d.path {old_path=file.old_path;}}
    let source_key=`history:${details.commit.id}:${d.path}`;
    let show_image=show_image_preview(ctx,d,source_key);
    let toolbar=[text(`Diff · ${file_name(d.path)}`).with_style(style().flex_grow().min_width(px(0)).text_ellipsis().overflow_hidden())];
    if !show_image {toolbar.push(select::Select(#{key:"history-diff-mode",label:"Diff layout",options:[#{value:"split",label:"Side-by-side viewer"},#{value:"unified",label:"Unified viewer"}],value:ctx.get_state("mode"),open:ctx.get_state("mode_open"),query:"",empty_text:"No diff layouts",size:"xs",width:px(176),on_change:Fn("set_mode"),on_open_change:Fn("mode_open")}));}
    if image_source_available(d) {toolbar.push(image_source_button(ctx,d,source_key));}
    toolbar.push(button(ctx,"Close Diff",Fn("history_close_diff"),(),true));
    let nodes=[row(toolbar).with_style(style().height(px(34)).flex_shrink(false).padding_x(px(8)).gap(px(8)).items_center().background(theme_color("surface_raised"))),diff_path_bar(ctx,d.path,old_path,"history-diff-path")];
    if show_image {nodes.push(row([image_pane(ctx,`history-left-${right_label}-${d.path}`,d.images.left,left_label,false),image_pane(ctx,`history-right-${right_label}-${d.path}`,d.images.right,right_label,false)]).with_style(style().flex_grow().min_height(px(0)).min_width(px(0))));}
    else if "audio" in d && d.audio!=() {nodes.push(row([audio_pane(ctx,d.audio.left,left_label),audio_pane(ctx,d.audio.right,right_label)]).with_style(style().flex_grow().min_width(px(0))));}
    else if d.note!="" {nodes.push(text(d.note).with_style(style().padding(px(12))));}
    else {nodes.push(diff::DiffViewer(#{key:`history-diff-${right_label}-${d.path}`,left:#{source:d.left,label:left_label,file_name:d.path},right:#{source:d.right,label:right_label,file_name:d.path},mode:ctx.get_state("mode"),context_lines:3,whitespace:"exact",show_hunk_controls:false}).with_style(style().flex_grow().min_height(px(0)).min_width(px(0))));}
    column(nodes).with_key("history-diff").with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))
}
fn history_view(ctx,s) {column([history_diff_view(ctx),history_panel(ctx,s)]).with_key("history-view").with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))}

fn tree_reset(ctx) {
    ctx.set_state("tree_epoch",ctx.get_state("tree_epoch")+1);
    ctx.set_state("tree_folders",#{});
    ctx.set_state("tree_preview_id",ctx.get_state("tree_preview_id")+1);
    ctx.set_state("tree_file","");
    ctx.set_state("tree_document",());
    ctx.set_state("tree_preview_error","");
}
fn tree_close(ctx) {
    if ctx.get_state("tree_mode") {audio_stop(ctx);}
    ctx.set_state("tree_mode",false);
    tree_reset(ctx);
}
fn tree_reload(ctx) {
    let path=ctx.get_state("tree_file");
    tree_reset(ctx);
    tree_request(ctx,"");
    if path!="" {tree_open_file(ctx,path);}
}
fn tree_toggle(ctx,payload) {
    if ctx.get_state("tree_mode") {tree_close(ctx);return;}
    if ctx.get_state("busy") || ctx.get_state("selecting") || ctx.get_state("snapshot")==() {return;}
    audio_stop(ctx);
    ctx.set_state("log_mode",false);
    ctx.set_state("tree_mode",true);
    tree_reload(ctx);
}
fn tree_request(ctx,path) {
    let folders=ctx.get_state("tree_folders");
    folders[path]=#{open:true,loading:true,entries:[],error:""};
    ctx.set_state("tree_folders",folders);
    let epoch=ctx.get_state("tree_epoch");
    ctx.start_task("alloy.git","execute",#{op:"tree",root:ctx.get_state("snapshot").root,path:path},
        Fn("tree_loaded").curry(epoch,path),Fn("tree_failed").curry(epoch,path));
}
fn tree_finish(epoch,path,ctx,entries,error) {
    if !ctx.get_state("tree_mode") || epoch!=ctx.get_state("tree_epoch") {return;}
    let folders=ctx.get_state("tree_folders");
    let folder=folders[path];
    folders[path]=#{open:folder.open,loading:false,entries:entries,error:error};
    ctx.set_state("tree_folders",folders);
}
fn tree_loaded(epoch,path,ctx,result) {tree_finish(epoch,path,ctx,result.entries,"");}
fn tree_failed(epoch,path,ctx,error) {tree_finish(epoch,path,ctx,[],`${error}`);}
fn tree_expand(ctx,path) {
    if !ctx.get_state("tree_mode") || path=="" {return;}
    let folders=ctx.get_state("tree_folders");
    if !(path in folders) || (!folders[path].open && folders[path].error!="") {tree_request(ctx,path);return;}
    folders[path].open=!folders[path].open;
    ctx.set_state("tree_folders",folders);
}
fn tree_open_file(ctx,path) {
    if !ctx.get_state("tree_mode") || path=="" {return;}
    let id=ctx.get_state("tree_preview_id")+1;
    audio_stop(ctx);
    ctx.set_state("tree_preview_id",id);
    ctx.set_state("tree_file",path);
    ctx.set_state("tree_document",());
    ctx.set_state("tree_preview_error","");
    ctx.start_task("alloy.git","execute",#{op:"tree_preview",root:ctx.get_state("snapshot").root,path:path},
        Fn("tree_preview_loaded").curry(id),Fn("tree_preview_failed").curry(id));
}
fn tree_preview_loaded(id,ctx,result) {
    if id==ctx.get_state("tree_preview_id") {
        ctx.set_state("tree_document",prepare_images(ctx,result.document));
    }
}
fn tree_preview_failed(id,ctx,error) {
    if id==ctx.get_state("tree_preview_id") {
        ctx.set_state("tree_preview_error",`${error}`);
    }
}
fn tree_open_external(ctx,path) {file_action(path,ctx,"open-file");}
fn tree_children(folder,path,depth) {
    if folder.loading || folder.error!="" || folder.entries.len()==0 {
        let label=if folder.loading {"Loading…"} else if folder.error!="" {folder.error} else {"Empty folder"};
        return [#{key:`tree-message-${path}`,kind:"message",name:label,depth:depth}];
    }
    let children=[];
    let index=folder.entries.len();
    while index>0 {
        index-=1;
        let entry=folder.entries[index];
        entry.key=if entry.path!="" {`tree-entry-${entry.path}`} else {`tree-unavailable-${path}/${index}`};
        entry.depth=depth;
        children.push(entry);
    }
    children
}
fn tree_rows(folders) {
    let items=[];let stack=tree_children(folders[""],"",0);
    while stack.len()>0 {
        let entry=stack.pop();
        entry.open=entry.kind=="folder" && entry.path!="" && entry.path in folders && folders[entry.path].open;
        items.push(entry);
        if entry.open {
            for child in tree_children(folders[entry.path],entry.path,entry.depth+1) {stack.push(child);}
        }
    }
    items
}
fn tree_row(ctx,payload) {
    let item=payload.item;
    let indent=px(8+16*min(item.depth,40));
    let row_style=style().height(px(26)).padding_left(indent).padding_right(px(8)).gap(px(6)).items_center();
    if item.kind=="message" {return row([small(item.name)]).with_style(row_style);}
    let folder=item.kind=="folder";
    let symbol=if folder {if item.open {"▾"} else {"▸"}} else if item.kind=="link" {"↗"} else {"·"};
    let node=row([
        small(symbol).with_style(style().width(px(12)).flex_shrink(false)),
        text(item.name).with_style(style().min_width(px(0)).text_ellipsis().overflow_hidden().font_weight(if folder {600} else {400}))
    ]).with_style(row_style);
    if folder && item.path!="" {
        node=node.with_style(style().hover(style().background(theme_color("surface_hover"))))
            .accessibility_role("button").accessibility_label(if item.open {`Collapse ${item.path}`} else {`Expand ${item.path}`})
            .tab_index(0).on_click_value(Fn("tree_expand"),item.path).on_key_value("enter",Fn("tree_expand"),item.path);
    } else if item.kind=="file" && item.path!="" {
        let background=if item.path==ctx.get_state("tree_file") {theme_color("selection")} else {theme_color("surface")};
        node=node.with_style(style().background(background).hover(style().background(theme_color("surface_hover"))))
            .accessibility_role("button").accessibility_label(`Open ${item.path}`)
            .tab_index(0).on_click_value(Fn("tree_open_file"),item.path).on_key_value("enter",Fn("tree_open_file"),item.path);
    }
    node
}
fn tree_file_view(ctx) {
    let path=ctx.get_state("tree_file");
    let d=ctx.get_state("tree_document");
    let error=ctx.get_state("tree_preview_error");
    let source_key=`tree:${path}`;
    let preview=if path=="" {small("Select a file to view its contents.").with_style(style().padding(px(12)))}
        else if error!="" {text(error).with_style(style().padding(px(12)).text_color(theme_color("danger")))}
        else if d==() {small("Loading file…").with_style(style().padding(px(12)))}
        else if d.note!="" {small(d.note).with_style(style().padding(px(12)))}
        else if show_image_preview(ctx,d,source_key) {image_pane(ctx,`tree-image-${path}`,d.images.right,file_name(path),true)}
        else if d.audio!=() {audio_pane(ctx,d.audio.right,file_name(path))}
        else if d.right=="" {small("Empty file").with_style(style().padding(px(12)))}
        else {code::CodeViewer(#{key:`tree-code-${ctx.get_state("tree_preview_id")}`,source:d.right,file_name:path,label:path})
            .tab_index(0).with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))};
    let nodes=[];
    if path!="" {
        let toolbar=[text(path).with_style(style().flex_grow().min_width(px(0)).text_ellipsis().overflow_hidden())];
        if d!=() && image_source_available(d) {toolbar.push(image_source_button(ctx,d,source_key));}
        toolbar.push(button(ctx,"Open Externally",Fn("tree_open_external"),path,true).with_style(style().flex_shrink(false)));
        nodes.push(row(toolbar).with_style(style().padding(px(6)).gap(px(8)).items_center().border_bottom(px(1)).border_color(theme_color("border"))));
    }
    nodes.push(preview);
    column(nodes).with_key("tree-file-preview").with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))
}
fn tree_view(ctx,s) {
    let folders=ctx.get_state("tree_folders");
    let items=if "" in folders {tree_rows(folders)} else {[]};
    column([
        row([text(`Tree · ${file_name(s.root)}`).with_style(style().font_weight(600)),button(ctx,"Local Changes",Fn("tree_toggle"),(),true)])
            .with_style(style().padding(px(6)).gap(px(8)).items_center().justify_between().border_bottom(px(1)).border_color(theme_color("border"))),
        row([
            column([
                virtual_collection(#{key:`tree-list-${s.root}`,label:"Repository directory tree",data:items,estimated_height:26,fill_height:true,overdraw_pixels:104},Fn("tree_row"))
                    .with_key("tree-list").with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))
            ]).with_style(style().width(px(330)).flex_shrink(false).min_height(px(0)).border_right(px(1)).border_color(theme_color("border"))),
            tree_file_view(ctx)
        ]).with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))
    ]).with_key("tree-view").with_style(style().flex_grow().min_height(px(0)).min_width(px(0)))
}

fn status_metric(key,symbol,count,label,color,with_tooltip) {
    let description=`${label}: ${count}`;
    let metric_style=style().font_family("Menlo").whitespace_nowrap().font_weight(if count>0 {700} else {400}).padding_x(px(4)).padding_y(px(1)).radius(px(3)).border(px(1));
    metric_style=metric_style.text_color(if count>0 {color} else {theme_color("text_muted")}).border_color(if count>0 {color} else {rgba(0x00000000)}).background(if count>0 {theme_color("surface")} else {rgba(0x00000000)});
    let trigger=text(`${symbol}${count}`).accessibility_label(description).with_style(metric_style);
    if !with_tooltip {return trigger.with_key(key).with_style(style().flex_shrink(false));}
    tooltip::Tooltip(#{key:key,label:description,trigger:trigger,content:text(description),placement:"top"}).with_style(style().flex_shrink(false))
}
fn git_metrics(key,p,with_tooltip) {
    let metrics=[
        status_metric(`${key}-changes`,"Δ",p.files,"未提交文件",theme_color("warning"),with_tooltip),
        status_metric(`${key}-added`,"+",p.added,"新增文件",theme_color("success"),with_tooltip),
        status_metric(`${key}-modified`,"~",p.modified,"修改文件",theme_color("accent"),with_tooltip),
        status_metric(`${key}-deleted`,"−",p.deleted,"删除文件",theme_color("danger"),with_tooltip),
        status_metric(`${key}-staged`,"✓",p.staged,"已暂存文件",theme_color("success"),with_tooltip)
    ];
    if p.conflicts>0 {metrics.push(status_metric(`${key}-conflicts`,"!",p.conflicts,"冲突文件",theme_color("danger"),with_tooltip));}
    metrics.push(small("│"));
    if p.upstream=="" {
        let trigger=text("⇅ —").accessibility_label("未设置上游分支").with_style(style().font_family("Menlo").text_color(theme_color("text_muted")));
        metrics.push(if with_tooltip {tooltip::Tooltip(#{key:`${key}-sync-unconfigured`,label:"未设置上游分支",trigger:trigger,content:text("未设置上游分支"),placement:"top"})} else {trigger.with_key(`${key}-sync-unconfigured`)});
    } else {
        metrics.push(status_metric(`${key}-push`,"↑",p.ahead,`待推送提交 · ${p.upstream} · 最近 Fetch 的远程状态`,theme_color("accent"),with_tooltip));
        metrics.push(status_metric(`${key}-pull`,"↓",p.behind,`待拉取提交 · ${p.upstream} · 最近 Fetch 的远程状态`,theme_color("warning"),with_tooltip));
    }
    row(metrics).with_key(key).accessibility_label("项目变更和同步状态").with_style(style().font_size(px(11)).line_height(px(16)).flex_shrink(false).items_center().whitespace_nowrap().gap(px(6)))
}

fn repository_status(ctx, s) {
    if s == () { return row([]); }
    let added=0;let modified=0;let deleted=0;let staged=0;let conflicts=0;
    for file in s.files {
        if (file.index=="?" || file.index=="A") && file.work!="D" {added+=1;}
        if file.index=="D" || file.work=="D" {deleted+=1;}
        if file.index!="?" && file.index!="A" && file.index!="D" && file.work!="D" {modified+=1;}
        if file.index!=" " && file.index!="?" && !file.conflict {staged+=1;}
        if file.conflict {conflicts+=1;}
    }
    git_metrics("repository-status",#{files:s.files.len(),added:added,modified:modified,deleted:deleted,staged:staged,conflicts:conflicts,upstream:s.upstream,ahead:s.ahead,behind:s.behind},true)
}
fn status_bar(ctx,s) {
    row([
        text(if ctx.get_state("selecting") {`Loading ${ctx.get_state("pending_path")}…`} else {ctx.get_state("message")}).with_key("status").with_style(style().font_size(px(11)).flex_grow().min_width(px(0)).max_height(px(60)).overflow_y_scroll().text_color(theme_color("text_muted"))),
        repository_status(ctx,s),
        small(`v${ctx.get_state("app_version")}`).with_key("app-version").with_style(style().flex_shrink(false))
    ]).with_key("status-bar").with_style(style().padding_x(px(10)).padding_y(px(4)).min_height(px(24)).flex_shrink(false).gap(px(12)).items_center().justify_between().background(theme_color("surface_raised")))
}
fn error_banner(ctx) {
    let message=ctx.get_state("operation_error");
    if message=="" {return row([]);}
    let actions = row([
        button(ctx, if ctx.get_state("operation_error_copied") {"已复制"} else {"复制"}, Fn("copy_error"), (), true).with_key("copy-error").disabled(false),
        button(ctx, "关闭提示", Fn("dismiss_error"), (), true).with_key("dismiss-error").disabled(false)
    ]).with_style(style().gap(px(8)).flex_shrink(false).items_start().whitespace_nowrap());
    row([
        text(`操作失败：${message}`).with_style(style().flex_grow().min_width(px(0)).max_height(px(140)).overflow_y_scroll().font_weight(600).text_color(theme_color("danger"))),
        actions
    ])
        .with_key("operation-error").with_style(style().padding(px(12)).gap(px(12)).flex_shrink(false).border(px(1)).border_color(theme_color("danger")).background(theme_color("surface_raised")))
}
fn view(ctx) {
    if ctx.get_state("acp_page_open") {return acp_config_page(ctx);}
    let s = ctx.get_state("snapshot");
    let header = row([
        text("Alloy").with_style(style().font_size(px(14)).font_weight(700)),
        small(if s == () {"A home for your changes"} else {`${s.branch}  ·  ${s.upstream}`}),
        row([
            awake_checkbox(ctx),
            button(ctx,"Log",Fn("history_toggle"),(),s != ()).with_style(style().background(if ctx.get_state("log_mode") {theme_color("selection")} else {theme_color("surface_raised")})),
            button(ctx,"Tree",Fn("tree_toggle"),(),s != ()).with_key("repository-tree").with_style(style().background(if ctx.get_state("tree_mode") {theme_color("selection")} else {theme_color("surface_raised")})),
            button(ctx,shortcut_label(ctx,"Refresh","alloy.refresh"),Fn("refresh"),(),s != ()),button(ctx,shortcut_label(ctx,"Fetch","alloy.fetch"),Fn("fetch"),(),s != ()),button(ctx,shortcut_label(ctx,"Pull","alloy.pull_prompt"),Fn("pull_prompt"),(),s != ()),button(ctx,shortcut_label(ctx,"Push","alloy.push_prompt"),Fn("push_prompt"),(),s != ()),button(ctx,shortcut_label(ctx,"Tag…","alloy.tag"),Fn("tag_prompt"),(),s != ())
        ]).with_style(style().gap(px(8)).items_center())
    ]).with_style(style().padding_x(px(10)).padding_y(px(4)).gap(px(16)).items_center().justify_between());
    let pathbar = row([
        overlay(text(if s == () {"Projects ▾"} else {`${file_name(s.root)}  ·  ${s.branch}  ▾`}).with_style(style().min_width(px(280)).padding_x(px(10)).padding_y(px(5)).background(theme_color("surface_raised")).hover(style().background(theme_color("surface_hover")))),project_menu(ctx),#{id:"projects-dropdown",kind:"popover",placement:"bottom",open:ctx.get_state("projects_open"),gap:4,modal:false,dismiss_on_escape:true,dismiss_on_outside:true,match_trigger_width:false,initial_focus:"first"}).on_open_change(Fn("projects_toggle")).disabled(ctx.get_state("busy")),
        small(if s == () {"Choose or add a repository"} else {s.root}).with_style(style().flex_grow()),
        button(ctx,"Add project…",Fn("project_add"),(),true).disabled(ctx.get_state("busy"))
    ]).with_style(style().padding_x(px(10)).padding_y(px(3)).gap(px(6)).items_center());
    let body = if s == () {
        column([
            text("Make every change intentional.").with_style(style().typography("display_large").font_weight(700)),
            text("Open a repository above, or clone one below.").with_style(style().text_color(theme_color("text_muted"))),
            input::Input(#{key:"clone-url",label:"Clone URL",value:ctx.get_state("url"),placeholder:"https://github.com/owner/repository.git",on_change:Fn("url_change")}),
            input::Input(#{key:"clone-destination",label:"Clone destination",value:ctx.get_state("root"),placeholder:"/absolute/path/to/new-project",on_change:Fn("root_change")}),
            button(ctx,"Clone repository",Fn("clone_repo"),(),true),
            small("Full-context diffs  /  Editable results  /  Three-way conflict resolution")
        ]).with_style(style().flex_grow().justify_center().padding(px(90)).gap(px(20)))
    } else if ctx.get_state("tree_mode") {tree_view(ctx,s)} else if ctx.get_state("log_mode") {history_view(ctx,s)} else { row(if ctx.get_state("sidebar_visible") {[sidebar(ctx,s),content(ctx)]} else {[content(ctx)]}).with_style(style().flex_grow().min_height(px(0)).min_width(px(0))) };
    let active_root = if s == () {""} else {s.root};
    column([watch_timer::WatchTimer(#{key:"watch-timer",root:active_root,on_watch:Fn("watch_event"),on_awake:Fn("awake_update"),on_audio:Fn("audio_pushed"),on_summaries:Fn("project_summaries_loaded")}),header,pathbar,project_form(ctx),palette_view(ctx),error_banner(ctx),confirmation(ctx),body,
        status_bar(ctx,s)
    ]).with_style(style().font_size(px(13)).line_height(px(18)).width(relative(1)).height(relative(1)).min_width(px(0)).min_height(px(0)).background(theme_color("surface")).text_color(theme_color("text_primary")))
}
