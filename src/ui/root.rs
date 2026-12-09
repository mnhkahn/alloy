//! The window's frame: header, project bar, popovers and banners, and the body switch between
//! the welcome screen, the file tree, the history and the changes workspace.
use rune::tok::TextStyle;
use rune::{El, ScrollSpec, col, row, text};
use rune_kit::{Kit, Placement, Popover, TextInput};

use super::model::{self, Confirm, TagInfo};
use super::{Ui, content, history, projects, settings, sidebar, tree, widgets::*};

pub fn view(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    if ui.acp_page_open {
        return settings::view(ui, k, layer);
    }
    let snapshot = ui.snapshot();
    let mut body = col().key("body").grow(1.0).min_h(0.0).min_w(0.0);
    if snapshot.is_none() {
        body = body.child(welcome(ui, k));
    } else if ui.tree_mode {
        body = body.child(tree::view(ui, k));
    } else if ui.log_mode {
        body = body.child(history::view(ui, k, layer));
    } else {
        let mut work = row().key("work").grow(1.0).min_h(0.0).min_w(0.0);
        if ui.sidebar_visible {
            work = work.child(sidebar::view(ui, k, layer));
        }
        body = body.child(work.child(content::view(ui, k, layer)));
    }
    col()
        .key("root")
        .w_full()
        .h_full()
        .fill(k.c.bg_base)
        .child(header(ui, k, layer))
        .child(path_bar(ui, k, layer))
        .child(projects::form(ui, k))
        .child(palette(ui, k))
        .child(error_banner(ui, k))
        .child(confirmation(ui, k))
        .child(body)
        .child(status_bar(ui, k, layer))
}

fn header(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let subtitle = match ui.snapshot() {
        None => "A home for your changes".to_owned(),
        Some(s) => format!("{}  ·  {}", s.branch, s.upstream),
    };
    let has_repo = ui.snapshot().is_some();
    row()
        .key("header")
        .w_full()
        .px(10.0)
        .py(4.0)
        .gap(16.0)
        .items_center()
        .justify_between()
        .child(
            text("Alloy")
                .font(TextStyle::new(14.0, 700.0))
                .color(k.c.text_base),
        )
        .child(spacer())
        .child(small(k, subtitle))
        .child(spacer())
        .child(
            row()
                .key("header-actions")
                .gap(8.0)
                .items_center()
                .child(awake::checkbox(ui, k, layer))
                .child(button(
                    k,
                    "open-settings",
                    "Settings",
                    true,
                    |ui: &mut Ui| ui.acp_page_open(),
                ))
                .child(selected(
                    k,
                    "toggle-log",
                    "Log",
                    ui.log_mode,
                    has_repo,
                    |ui: &mut Ui| ui.history_toggle(),
                ))
                .child(selected(
                    k,
                    "repository-tree",
                    "Tree",
                    ui.tree_mode,
                    has_repo,
                    |ui: &mut Ui| ui.tree_toggle(),
                ))
                .child(flat_button(
                    k,
                    "refresh",
                    ui.shortcut_label("Refresh", "alloy.refresh"),
                    has_repo,
                    |ui: &mut Ui| ui.refresh(),
                ))
                .child(flat_button(
                    k,
                    "fetch",
                    ui.shortcut_label("Fetch", "alloy.fetch"),
                    has_repo,
                    |ui: &mut Ui| ui.fetch(),
                ))
                .child(flat_button(
                    k,
                    "pull",
                    ui.shortcut_label("Pull", "alloy.pull_prompt"),
                    has_repo,
                    |ui: &mut Ui| ui.pull_prompt(),
                ))
                .child(flat_button(
                    k,
                    "push",
                    ui.shortcut_label("Push", "alloy.push_prompt"),
                    has_repo,
                    |ui: &mut Ui| ui.push_prompt(),
                ))
                .child(flat_button(
                    k,
                    "tag",
                    ui.shortcut_label("Tag…", "alloy.tag"),
                    has_repo,
                    |ui: &mut Ui| ui.tag_prompt(),
                )),
        )
}

fn selected<S: 'static>(
    k: &Kit,
    key: &str,
    value: &str,
    selected: bool,
    enabled: bool,
    f: impl Fn(&mut S) + 'static,
) -> El {
    flat_button(k, key, value, enabled, f).fill(if selected {
        k.c.layer_02
    } else {
        k.c.surface_raised
    })
}

mod awake {
    use super::*;

    pub fn checkbox(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
        let checked = ui.awake_enabled;
        let agents = ui.awake_agents.len();
        let box_ = text(if checked { "✓" } else { "" })
            .key("keep-awake-checkbox")
            .font(k.ty.small)
            .color(if checked {
                k.c.text_inverse
            } else {
                k.c.text_base
            })
            .w(14.0)
            .h(14.0)
            .center()
            .radius(3.0)
            .border(
                1.0,
                if checked {
                    k.c.text_base
                } else {
                    k.c.border_strong
                },
            )
            .fill(if checked {
                k.c.text_base
            } else {
                rune::Color::TRANSPARENT
            })
            .role("checkbox")
            .label("Agent 工作时保持唤醒")
            .checked(checked)
            .focusable(true)
            .on_press(|ui: &mut Ui| ui.awake_toggle());
        let trigger = row()
            .key("awake-trigger")
            .role("button")
            .label(format!("查看 {agents} 个工作中的 Agent"))
            .h(24.0)
            .gap(5.0)
            .items_center()
            .hover(k.c.surface_hover)
            .on_press(|ui: &mut Ui| {
                let open = !ui.awake_open;
                ui.awake_open_changed(open);
            })
            .child(text("保持唤醒").font(k.ty.ui).color(k.c.text_base))
            .child(
                text(agents.to_string())
                    .key("working-agent-count")
                    .font(k.ty.small)
                    .color(if ui.awake_active {
                        k.c.success.fg
                    } else {
                        k.c.text_muted
                    })
                    .px(4.0)
                    .radius(8.0)
                    .fill(k.c.bg_base),
            )
            .child(text("▾").font(k.ty.small).color(k.c.text_muted));
        Popover::new("awake-agents")
            .trigger(trigger)
            .child(menu(ui, k))
            .open(ui.awake_open)
            .placement(Placement::Bottom)
            .on_close(|ui: &mut Ui| ui.awake_open_changed(false))
            .build(k, layer)
            .key("keep-awake")
            .h(24.0)
            .gap(6.0)
            .items_center()
            .radius(3.0)
            .fill(k.c.surface_raised)
            .child(box_)
    }

    /// The working-agent list under the keep-awake control.
    fn menu(ui: &Ui, k: &Kit) -> El {
        let agents = &ui.awake_agents;
        let mut nodes = vec![
            row()
                .key("awake-heading")
                .gap(6.0)
                .items_center()
                .child(text("工作中的 Agent").font(k.ty.small).color(k.c.text_base))
                .child(
                    text(agents.len().to_string())
                        .font(k.ty.small)
                        .color(k.c.text_muted),
                ),
            text(ui.awake_detail.clone())
                .key("awake-detail")
                .font(k.ty.small)
                .color(k.c.text_muted),
        ];
        if agents.is_empty() {
            nodes.push(
                text("暂无正在工作的 Agent")
                    .font(k.ty.ui)
                    .color(k.c.text_muted)
                    .py(12.0),
            );
        }
        for agent in agents {
            let field = |name: &str, value: String, strong: bool| {
                row()
                    .min_h(18.0)
                    .gap(6.0)
                    .items_center()
                    .child(text(name).font(k.ty.small).color(k.c.text_muted).w(36.0))
                    .child(
                        text(value)
                            .font(if strong { k.ty.ui_medium } else { k.ty.small })
                            .color(if strong {
                                k.c.text_base
                            } else {
                                k.c.text_muted
                            }),
                    )
            };
            let mut rows = vec![field("Agent", agent.name.clone(), true)];
            let title = agent.title.trim();
            if !title.is_empty() {
                rows.push(field("标题", title.to_owned(), false));
            }
            rows.push(field("路径", agent.project.clone(), false));
            nodes.push(
                col()
                    .key(format!("working-agent-{}", agent.id))
                    .py(8.0)
                    .gap(3.0)
                    .min_w(0.0)
                    .child(rule(k))
                    .children(rows),
            );
        }
        col()
            .key("awake-agent-list")
            .role("dialog")
            .label("工作中的 Agent 列表")
            .w(420.0)
            .max_h(360.0)
            .scroll(ScrollSpec::default())
            .px(12.0)
            .py(10.0)
            .gap(8.0)
            .radius(5.0)
            .border(1.0, k.c.border_base)
            .fill(k.c.surface_raised)
            .children(nodes)
    }
}

fn path_bar(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let snapshot = ui.snapshot();
    let busy = ui.busy;
    let title = match snapshot {
        None => "Projects ▾".to_owned(),
        Some(s) => format!("{}  ·  {}  ▾", model::file_name(&s.root), s.branch),
    };
    let trigger = text(title)
        .key("projects-trigger")
        .role("button")
        .label("Projects")
        .font(k.ty.ui)
        .color(k.c.text_base)
        .min_w(280.0)
        .px(10.0)
        .py(5.0)
        .radius(k.radius.sm)
        .fill(k.c.surface_raised)
        .hover(k.c.surface_hover)
        .disabled(busy)
        .on_press(|ui: &mut Ui| {
            let open = !ui.projects_open;
            ui.projects_toggle(open);
        });
    let dropdown = Popover::new("projects-dropdown")
        .trigger(trigger)
        .child(projects::menu(ui, k))
        .open(ui.projects_open)
        .placement(Placement::BottomStart)
        .width(960.0)
        .on_close(|ui: &mut Ui| ui.projects_toggle(false))
        .build(k, layer)
        .key("projects");
    let detail = match snapshot {
        None => "Choose or add a repository".to_owned(),
        Some(s) => s.root.clone(),
    };
    row()
        .key("path-bar")
        .w_full()
        .px(10.0)
        .py(3.0)
        .gap(6.0)
        .items_center()
        .child(dropdown)
        .child(small(k, detail).grow(1.0).min_w(0.0).truncate())
        .child(button(
            k,
            "add-project",
            "Add project…",
            true,
            |ui: &mut Ui| ui.project_add(),
        ))
}

fn welcome(ui: &Ui, k: &Kit) -> El {
    col()
        .key("welcome")
        .grow(1.0)
        .justify_center()
        .padding(90.0)
        .gap(20.0)
        .child(
            text("Make every change intentional.")
                .font(TextStyle::new(28.0, 700.0))
                .color(k.c.text_base),
        )
        .child(
            text("Open a repository above, or clone one below.")
                .font(k.ty.ui)
                .color(k.c.text_muted),
        )
        .child(
            TextInput::new(&ui.url)
                .label("Clone URL")
                .placeholder("https://github.com/owner/repository.git")
                .width(None)
                .on_edit(|ui: &mut Ui| &mut ui.url)
                .build(k)
                .key("clone-url"),
        )
        .child(
            TextInput::new(&ui.root)
                .label("Clone destination")
                .placeholder("/absolute/path/to/new-project")
                .width(None)
                .on_edit(|ui: &mut Ui| &mut ui.root)
                .build(k)
                .key("clone-destination"),
        )
        .child(button(
            k,
            "clone",
            "Clone repository",
            true,
            |ui: &mut Ui| ui.clone_repo(),
        ))
        .child(small(
            k,
            "Full-context diffs  /  Editable results  /  Three-way conflict resolution",
        ))
}

fn palette(ui: &Ui, k: &Kit) -> El {
    let mode = ui.palette;
    if mode == model::Palette::None {
        return row();
    }
    let title = match mode {
        model::Palette::Recent => "Recent / open files",
        model::Palette::Files => "Go to changed file",
        _ => "Find action",
    };
    let mut nodes = vec![
        row()
            .key("palette-head")
            .w_full()
            .justify_between()
            .child(strong(k, title))
            .child(flat_button(
                k,
                "palette-close",
                "Close",
                true,
                |ui: &mut Ui| ui.escape_action(),
            )),
        TextInput::new(&ui.palette_query)
            .label("Search")
            .placeholder("Type to filter")
            .width(None)
            .autofocus()
            .on_edit(|ui: &mut Ui| &mut ui.palette_query)
            .on_submit(|ui: &mut Ui, _| ui.palette_submit())
            .build(k)
            .key("palette-search"),
    ];
    for item in ui.palette_items() {
        nodes.push(
            row()
                .key(format!("palette-item-{}", item.value))
                .w_full()
                .px(5.0)
                .py(4.0)
                .gap(8.0)
                .justify_between()
                .items_center()
                .radius(k.radius.sm)
                .hover(k.c.surface_hover)
                .role("option")
                .on_press(move |ui: &mut Ui| ui.palette_choose(&item.value))
                .child(label(k, item.label.clone()))
                .child(small(k, item.hint.clone()).min_w(0.0).truncate()),
        );
    }
    col()
        .key("action-palette")
        .w_full()
        .max_h(300.0)
        .scroll(ScrollSpec::default())
        .padding(10.0)
        .gap(4.0)
        .fill(k.c.surface_raised)
        .children(nodes)
}

fn error_banner(ui: &Ui, k: &Kit) -> El {
    let message = ui.operation_error.clone();
    if message.is_empty() {
        return row();
    }
    row()
        .key("operation-error")
        .w_full()
        .padding(12.0)
        .gap(12.0)
        .items_start()
        .border(1.0, k.c.danger.border)
        .fill(k.c.surface_raised)
        .child(
            text(format!("操作失败：{message}"))
                .grow(1.0)
                .min_w(0.0)
                .max_h(140.0)
                .scroll(ScrollSpec::default())
                .font(k.ty.ui_medium)
                .color(k.c.danger.fg),
        )
        .child(
            row()
                .key("error-actions")
                .gap(8.0)
                .child(button(
                    k,
                    "copy-error",
                    if ui.operation_error_copied {
                        "已复制"
                    } else {
                        "复制"
                    },
                    true,
                    |ui: &mut Ui| ui.copy_error(),
                ))
                .child(button(
                    k,
                    "dismiss-error",
                    "关闭提示",
                    true,
                    |ui: &mut Ui| ui.dismiss_error(),
                )),
        )
}

fn confirmation(ui: &Ui, k: &Kit) -> El {
    match ui.confirm {
        Confirm::None => row(),
        Confirm::SensitiveCommit => sensitive_commit(ui, k),
        Confirm::Tag => tag_bump_bar(ui, k),
        Confirm::TagGo => tag_go_bar(ui, k),
        Confirm::TagRetry => tag_retry_bar(ui, k),
        other => generic_confirmation(ui, k, other),
    }
}

fn sensitive_commit(ui: &Ui, k: &Kit) -> El {
    let Some(review) = ui.sensitive_review.clone() else {
        return row();
    };
    let scope = match review.after_commit.as_deref() {
        Some("tag") => "本次操作：生成 Message、Commit、Push 分支，再创建并推送 patch Tag。",
        Some("push") => "本次操作：生成 Message、Commit 并 Push 分支。",
        _ => "本次操作：生成 Message 并 Commit。",
    };
    col()
        .key("sensitive-commit")
        .w_full()
        .padding(12.0)
        .gap(8.0)
        .border(1.0, k.c.danger.border)
        .fill(k.c.surface_raised)
        .child(text("AI 提交已拦截：以下文件名命中敏感文件规则").font(k.ty.ui_medium).color(k.c.danger.fg))
        .child(text(review.files.join("\n")).max_h(120.0).scroll(ScrollSpec::default()).color(k.c.text_base))
        .child(text("请人工确认这些文件可以发送给所选 ACP 代理或直连模型并提交到 Git。授权仅对本次暂存内容有效。").color(k.c.text_base))
        .child(text(scope).color(k.c.text_base))
        .child(
            row()
                .key("sensitive-actions")
                .gap(8.0)
                .child(primary_button(k, "sensitive-confirm", "确认并继续 AI 提交", true, |ui: &mut Ui| ui.sensitive_commit_now()))
                .child(button(k, "sensitive-cancel", "取消", true, |ui: &mut Ui| ui.cancel())),
        )
}

fn bar_style(k: &Kit, node: El) -> El {
    node.w_full()
        .px(8.0)
        .py(4.0)
        .gap(6.0)
        .items_center()
        .scroll_x()
        .fill(k.c.layer_02)
}

fn tag_bump_bar(ui: &Ui, k: &Kit) -> El {
    let Some(TagInfo::Preview(t)) = ui.tag.clone() else {
        return row();
    };
    bar_style(
        k,
        row()
            .key("tag-bump-bar")
            .child(
                text(format!("Tag {} @ {}", t.branch, t.head_short))
                    .max_w(190.0)
                    .min_w(0.0)
                    .truncate()
                    .color(k.c.text_base),
            )
            .child(
                text(t.summary.clone())
                    .max_w(280.0)
                    .min_w(0.0)
                    .truncate()
                    .color(k.c.text_muted),
            )
            .child(small(k, format!("base {}", t.base)))
            .child(flat_button(
                k,
                "tag-s",
                format!(
                    "patch → {}",
                    t.versions.get("s").cloned().unwrap_or_default()
                ),
                true,
                |ui: &mut Ui| ui.tag_choose("s"),
            ))
            .child(flat_button(
                k,
                "tag-m",
                format!(
                    "minor → {}",
                    t.versions.get("m").cloned().unwrap_or_default()
                ),
                true,
                |ui: &mut Ui| ui.tag_choose("m"),
            ))
            .child(flat_button(
                k,
                "tag-l",
                format!(
                    "major → {}",
                    t.versions.get("l").cloned().unwrap_or_default()
                ),
                true,
                |ui: &mut Ui| ui.tag_choose("l"),
            ))
            .child(button(k, "tag-cancel", "Cancel", true, |ui: &mut Ui| {
                ui.cancel()
            })),
    )
}

fn tag_go_bar(ui: &Ui, k: &Kit) -> El {
    let Some(TagInfo::Preview(t)) = ui.tag.clone() else {
        return row();
    };
    let mut node = row().key("tag-go-bar").child(
        text(format!("Create tag {} at {}?", ui.tag_choice, t.head_short)).color(k.c.text_base),
    );
    if !t.remote.is_empty() {
        node = node.child(flat_button(
            k,
            "tag-push",
            format!("Create and push to {}", t.remote),
            true,
            |ui: &mut Ui| ui.tag_mode("push"),
        ));
    }
    bar_style(
        k,
        node.child(flat_button(
            k,
            "tag-local",
            "Create local tag only",
            true,
            |ui: &mut Ui| ui.tag_mode("local"),
        ))
        .child(button(k, "tag-cancel", "Cancel", true, |ui: &mut Ui| {
            ui.cancel()
        })),
    )
}

fn tag_retry_bar(ui: &Ui, k: &Kit) -> El {
    let Some(TagInfo::Retry(t)) = ui.tag.clone() else {
        return row();
    };
    bar_style(
        k,
        row()
            .key("tag-retry-bar")
            .child(
                text(format!(
                    "Tag {} exists locally; push failed. Retry or cancel (the tag is kept).",
                    t.version
                ))
                .color(k.c.text_base),
            )
            .child(flat_button(
                k,
                "tag-retry",
                format!("Retry push to {}", t.remote),
                true,
                |ui: &mut Ui| ui.tag_retry(),
            ))
            .child(button(k, "tag-cancel", "Cancel", true, |ui: &mut Ui| {
                ui.cancel()
            })),
    )
}

fn generic_confirmation(ui: &Ui, k: &Kit, which: Confirm) -> El {
    let label = match which {
        Confirm::AbortMerge => "Abort this Git merge and restore the pre-merge state?".to_owned(),
        Confirm::RollbackAll => "Roll back all committed files to HEAD? New files will be kept.".to_owned(),
        Confirm::DeleteFile => format!("Delete {} from disk?", ui.delete_path),
        Confirm::Rollback => format!("Roll back {} to HEAD?", ui.rollback_path),
        Confirm::Push => "No upstream is configured. Push this branch and set its upstream on the configured push remote?".to_owned(),
        Confirm::Pull => "Pull and merge changes from the configured upstream?".to_owned(),
        Confirm::Close => "Close Alloy and discard unsaved work? An in-flight Git operation may still finish.".to_owned(),
        Confirm::Delete => "Delete this conflicted file and stage the deletion?".to_owned(),
        _ => "Discard your unsaved draft?".to_owned(),
    };
    let confirm = move |ui: &mut Ui| match which {
        Confirm::AbortMerge => ui.abort_merge_now(),
        Confirm::DeleteFile => ui.delete_file_now(),
        Confirm::Rollback | Confirm::RollbackAll => ui.rollback_now(),
        Confirm::Push | Confirm::Pull => ui.network_confirm(),
        Confirm::Close => ui.close_now(),
        Confirm::Delete => ui.delete_now(),
        _ => ui.discard_now(),
    };
    let busy_locked = which != Confirm::Close && ui.busy;
    row()
        .key("confirmation")
        .w_full()
        .padding(12.0)
        .gap(10.0)
        .items_center()
        .fill(k.c.layer_02)
        .child(text(label).color(k.c.text_base))
        .child(button(
            k,
            "confirmation-confirm",
            "Confirm",
            !busy_locked,
            confirm,
        ))
        .child(button(
            k,
            "confirmation-cancel",
            "Cancel",
            true,
            |ui: &mut Ui| ui.cancel(),
        ))
}

fn status_bar(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let status = if ui.selecting {
        format!("Loading {}…", ui.pending_path)
    } else {
        ui.message.clone()
    };
    row()
        .key("status-bar")
        .w_full()
        .px(10.0)
        .py(4.0)
        .min_h(24.0)
        .gap(12.0)
        .items_center()
        .justify_between()
        .fill(k.c.surface_raised)
        .child(
            text(status)
                .key("status")
                .grow(1.0)
                .min_w(0.0)
                .max_h(60.0)
                .scroll(ScrollSpec::default())
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .child(repository_status(ui, k, layer))
}

/// Change and sync counts for the open repository, as metric chips.
fn repository_status(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let Some(s) = ui.snapshot() else {
        return row();
    };
    let count =
        |pred: &dyn Fn(&alloy::git::FileEntry) -> bool| s.files.iter().filter(|f| pred(f)).count();
    let added = count(&|f| (f.index == "?" || f.index == "A") && f.work != "D");
    let modified = count(&|f| f.index != "?" && f.index != "A" && f.index != "D" && f.work != "D");
    let deleted = count(&|f| f.index == "D" || f.work == "D");
    let staged = count(&|f| f.index != " " && f.index != "?" && !f.conflict);
    let conflicts = count(&|f| f.conflict);
    let mut metrics = vec![
        status_metric(
            k,
            layer,
            "repository-status-changes",
            "Δ",
            s.files.len(),
            "未提交文件",
            k.c.warning.fg,
        ),
        status_metric(
            k,
            layer,
            "repository-status-added",
            "+",
            added,
            "新增文件",
            k.c.success.fg,
        ),
        status_metric(
            k,
            layer,
            "repository-status-modified",
            "~",
            modified,
            "修改文件",
            k.c.text_accent,
        ),
        status_metric(
            k,
            layer,
            "repository-status-deleted",
            "−",
            deleted,
            "删除文件",
            k.c.danger.fg,
        ),
        status_metric(
            k,
            layer,
            "repository-status-staged",
            "✓",
            staged,
            "已暂存文件",
            k.c.success.fg,
        ),
    ];
    if conflicts > 0 {
        metrics.push(status_metric(
            k,
            layer,
            "repository-status-conflicts",
            "!",
            conflicts,
            "冲突文件",
            k.c.danger.fg,
        ));
    }
    metrics.push(small(k, "│"));
    if s.upstream.is_empty() {
        metrics.push(tooltip(
            k,
            layer,
            "repository-status-sync-unconfigured",
            "未设置上游分支",
            mono(k, "⇅ —").color(k.c.text_muted),
            Placement::Top,
        ));
    } else {
        metrics.push(status_metric(
            k,
            layer,
            "repository-status-push",
            "↑",
            s.ahead,
            &format!("待推送提交 · {} · 最近 Fetch 的远程状态", s.upstream),
            k.c.text_accent,
        ));
        metrics.push(status_metric(
            k,
            layer,
            "repository-status-pull",
            "↓",
            s.behind,
            &format!("待拉取提交 · {} · 最近 Fetch 的远程状态", s.upstream),
            k.c.warning.fg,
        ));
    }
    row()
        .key("repository-status")
        .role("group")
        .label("项目变更和同步状态")
        .gap(6.0)
        .items_center()
        .children(metrics)
}
