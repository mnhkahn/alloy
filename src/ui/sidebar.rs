//! The changes sidebar: grouped file list with staging checkboxes, the commit message and the
//! commit actions.
use rune::{El, GrowthSpec, ScrollSpec, col, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, SelectOption, TextArea, TextInput};
use std::borrow::Cow;

use super::Ui;
use super::host::{self, FileRow};
use super::model::file_name;
use super::widgets::*;

pub fn view(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let Some(s) = ui.snapshot().cloned() else {
        return col();
    };
    let t = Tones::new(k);
    let checked = ui.included.clone();
    let partial: std::collections::BTreeSet<String> = ui.partial.keys().cloned().collect();
    let collapsed = ui.collapsed.clone();
    let rows = host::file_rows(&s.files, &checked, &partial, &collapsed, &ui.filter.text);
    let can_commit = ui.selected_count() > 0 && !ui.selecting && !ui.dirty();
    let unresolved = s.files.iter().filter(|f| f.conflict).count();

    let mut footer = vec![
        row()
            .key("provider-row")
            .w_full()
            .items_center()
            .justify_between()
            .child(small(k, "AI provider"))
            .child(provider_selector(ui, k, layer)),
        TextArea::new(&ui.commit)
            .label("Commit message")
            .placeholder("生成的提交信息会显示在这里")
            .width(None)
            .auto_grow(4, 10)
            .read_only(s.merging)
            .on_edit(|ui: &mut Ui| &mut ui.commit)
            .on_submit(|ui: &mut Ui, _| ui.commit_shortcut())
            .build(k)
            .key("commit-message"),
    ];
    if s.merging {
        footer.push(small(
            k,
            if unresolved > 0 {
                format!("{unresolved} conflict files remaining")
            } else {
                "All conflicts resolved · commit to finish the merge".to_owned()
            },
        ));
        footer.push(button(
            k,
            "commit-merge",
            "Commit merge",
            unresolved == 0 && ui.has_message(),
            |ui: &mut Ui| ui.commit_index(),
        ));
        footer.push(button(
            k,
            "abort-merge",
            "Abort merge…",
            true,
            |ui: &mut Ui| ui.abort_merge_prompt(),
        ));
    }
    if ui.advanced && !s.merging {
        footer.push(button(
            k,
            "commit-index",
            "Commit staged index",
            ui.has_message(),
            |ui: &mut Ui| ui.commit_index(),
        ));
    }
    footer.push(commit_actions(k, can_commit));

    let title = if s.merging { "Merge" } else { "Commit" };
    let header = row()
        .key("sidebar-header")
        .px(4.0)
        .gap(4.0)
        .items_center()
        .scroll_x()
        .child(
            text(title)
                .font(rune::tok::TextStyle::new(14.0, 600.0))
                .color(k.c.text_base),
        )
        .child(spacer())
        .child(flat_button(k, "refresh", "Refresh", true, |ui: &mut Ui| {
            ui.refresh()
        }))
        .child(flat_button(
            k,
            "format",
            "Format",
            !s.merging && !s.files.is_empty(),
            |ui: &mut Ui| ui.format_files(),
        ))
        .child(flat_button(
            k,
            "rollback-all",
            "Rollback all",
            !s.merging && !s.files.is_empty(),
            |ui: &mut Ui| ui.rollback_all(),
        ))
        .child(flat_button(
            k,
            "staging-toggle",
            if ui.advanced {
                "Hide staging"
            } else {
                "Staging…"
            },
            true,
            |ui: &mut Ui| ui.staging_toggle(),
        ));

    col()
        .key("sidebar")
        .w(350.0)
        .h_full()
        .min_h(0.0)
        .padding(6.0)
        .gap(4.0)
        .fill(t.panel)
        .child(header)
        .child(
            TextInput::new(&ui.filter)
                .label("Filter changed files")
                .placeholder("Filter files…")
                .width(None)
                .height(26.0)
                .on_edit(|ui: &mut Ui| &mut ui.filter)
                .on_change(|ui: &mut Ui, _| ui.filter_changed())
                .build(k)
                .key("filter-files"),
        )
        .child(file_list(ui, k, rows, s.merging))
        .child(
            col()
                .key("commit-footer")
                .w_full()
                .gap(5.0)
                .pt(6.0)
                .child(rule(k))
                .children(footer),
        )
}

/// Past forty files only the visible rows are built, so a large repository stays responsive.
fn file_list(ui: &Ui, k: &Kit, rows: Vec<FileRow>, merging: bool) -> El {
    let viewport = col()
        .key("file-list")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .scroll(ScrollSpec::default());
    if ui.virtualize_files() {
        let keys: Vec<String> = rows.iter().map(row_key).collect();
        let row_kit = k.clone();
        viewport.child(
            col()
                .key("file-rows")
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows(
                    rows.len(),
                    26.0,
                    move |_: &Ui, i| Cow::Owned(keys[i].clone()),
                    move |ui: &Ui, i| row_view(ui, &row_kit, &rows[i], merging),
                ),
        )
    } else {
        let items: Vec<El> = rows
            .iter()
            .map(|row| row_view(ui, k, row, merging))
            .collect();
        viewport.child(col().key("file-rows-static").w_full().children(items))
    }
}

fn row_key(row: &FileRow) -> String {
    match row {
        FileRow::File { file, .. } => format!("file-{}", file.path),
        FileRow::Group { group, .. } => format!("group-{group}"),
    }
}

fn row_view(ui: &Ui, k: &Kit, row: &FileRow, merging: bool) -> El {
    match row {
        FileRow::Group {
            group,
            count,
            total,
            mixed,
            folded,
            ..
        } => group_row(ui, k, group, *count, *total, *mixed, *folded, merging),
        FileRow::File {
            file,
            included,
            mixed,
        } => file_row(ui, k, file, *included, *mixed, merging),
    }
}

fn group_row(
    _ui: &Ui,
    k: &Kit,
    group: &str,
    count: usize,
    total: usize,
    mixed: bool,
    folded: bool,
    merging: bool,
) -> El {
    let t = Tones::new(k);
    let group = group.to_owned();
    let collapse_group = group.clone();
    let title = row()
        .key(format!("group-title-{group}"))
        .grow(1.0)
        .gap(6.0)
        .items_center()
        .on_press(move |ui: &mut Ui| ui.collapse_group(&collapse_group))
        .child(
            text(if folded { "›" } else { "⌄" })
                .font(k.ty.small)
                .color(k.c.text_muted),
        )
        .child(strong(k, group.clone()))
        .child(small(k, format!("{total} files")));
    let toggle_group = group.clone();
    row()
        .key(format!("group-{group}"))
        .w_full()
        .h(28.0)
        .px(6.0)
        .gap(6.0)
        .items_center()
        .child(check_box(
            k,
            format!("group-check-{group}"),
            format!("Stage {group}"),
            count == total && !mixed,
            mixed || (count > 0 && count < total),
            group != "Merge Conflicts" && !merging,
            move |ui: &mut Ui| ui.toggle_visible_group(&toggle_group),
        ))
        .child(title)
        .fill(t.panel)
}

fn file_row(
    ui: &Ui,
    k: &Kit,
    f: &alloy::git::FileEntry,
    included: bool,
    mixed: bool,
    merging: bool,
) -> El {
    let t = Tones::new(k);
    let path = f.path.clone();
    let selected = if ui.selecting {
        ui.pending_path == f.path
    } else {
        ui.doc().is_some_and(|d| d.path == f.path)
    };
    let danger = f.conflict || f.index == "D" || f.work == "D";
    let color = if danger {
        t.danger
    } else if f.index == "?" || f.index == "A" {
        t.success
    } else {
        t.accent_text
    };
    let status = if f.conflict {
        "!"
    } else if f.index == "?" {
        "?"
    } else if f.index != " " {
        f.index.as_str()
    } else {
        f.work.as_str()
    };
    let name = file_name(&f.path).to_owned();
    let directory = f.path[..f.path.len().saturating_sub(name.len())]
        .trim_end_matches('/')
        .to_owned();
    let label = row()
        .key(format!("file-label-{path}"))
        .grow(1.0)
        .min_w(0.0)
        .gap(5.0)
        .items_center()
        .role("button")
        .label(f.path.clone())
        .on_press({
            let path = path.clone();
            move |ui: &mut Ui| ui.select(&path)
        })
        .child(text(status).font(k.ty.mono).color(color).w(14.0).center())
        .child(text(name).font(k.ty.ui).color(color))
        .child(small(k, directory).min_w(0.0).truncate());
    let row_node = row()
        .key(format!("file-{path}"))
        .w_full()
        .h(26.0)
        .pl(22.0)
        .pr(6.0)
        .gap(6.0)
        .items_center()
        .radius(3.0)
        .fill(if selected { t.selection } else { t.panel })
        .hover(t.hover)
        .disabled(ui.busy && !ui.ai_running)
        .child(check_box(
            k,
            format!("file-check-{path}"),
            format!("Stage {path}"),
            included,
            mixed,
            !f.conflict && !merging,
            {
                let path = path.clone();
                move |ui: &mut Ui| ui.toggle_include(&path)
            },
        ))
        .child(label);
    let entry = f.clone();
    row_node.on_secondary_press(
        move |ui: &mut Ui, press: rune::PointerPress, tx: &mut rune::Tx| {
            let f = &entry;
            let busy = ui.busy || ui.selecting || ui.dirty();
            let merging = ui.snapshot().is_some_and(|s| s.merging);
            let deleted = f.work == "D" || (f.index == "D" && f.work == " ");
            let rollback = !deleted && ui.can_rollback(&f.path) && !merging && !busy;
            let menu = rune::PopupMenu::new()
                .items([
                    rune::PopupItem::new("open-file", "Open").enabled(!deleted),
                    rune::PopupItem::new("open-folder", "Open Folder"),
                ])
                .separator()
                .items([
                    rune::PopupItem::new("add-to-gitignore", "Add to .gitignore")
                        .enabled(f.path != ".gitignore" && !merging && !busy),
                    rune::PopupItem::new("rollback", "Rollback").enabled(rollback),
                    rune::PopupItem::new("delete-file", "Delete")
                        .enabled(!deleted && !merging && !busy),
                ]);
            let action_path = f.path.clone();
            tx.popup_menu(menu, press, move |ui: &mut Ui, picked: Option<&str>, _| {
                if let Some(action) = picked {
                    ui.file_action(&action_path, action);
                }
            });
        },
    )
}

fn provider_selector(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let options: Vec<SelectOption> = ui
        .acp_options()
        .into_iter()
        .map(|item| SelectOption::new(item.value, item.label))
        .collect();
    select(
        k,
        layer,
        "acp-agent-selector",
        "AI provider",
        options,
        Some(ui.acp_selection().as_str()),
        ui.acp_select_open,
        176.0,
        !ui.busy,
        |ui: &mut Ui| {
            let open = !ui.acp_select_open;
            ui.acp_select_open_changed(open);
        },
        |ui: &mut Ui| ui.acp_select_open_changed(false),
        |ui: &mut Ui, value: &str, _| ui.acp_dropdown_change(value),
    )
}

fn commit_actions(k: &Kit, enabled: bool) -> El {
    row()
        .key("commit-actions")
        .w_full()
        .gap(4.0)
        .items_center()
        .child(
            Button::new("Commit")
                .variant(ButtonVariant::Contrast)
                .control_size(ControlSize::Small)
                .disabled(!enabled)
                .on_press(|ui: &mut Ui| ui.ai_commit())
                .build(k)
                .key("ai-commit"),
        )
        .child(
            Button::new("Commit and Push")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .disabled(!enabled)
                .on_press(|ui: &mut Ui| ui.ai_commit_push())
                .build(k)
                .key("ai-commit-push"),
        )
        .child(
            Button::new("Commit, Push & Tag")
                .variant(ButtonVariant::Outline)
                .control_size(ControlSize::Small)
                .disabled(!enabled)
                .on_press(|ui: &mut Ui| ui.ai_commit_tag())
                .build(k)
                .key("ai-commit-tag"),
        )
}
