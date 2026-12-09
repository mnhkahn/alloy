//! The recent-projects dropdown and the add-project form.
use rune::{El, GrowthSpec, ScrollSpec, col, row, text};
use rune_kit::{Kit, TextInput};
use std::borrow::Cow;

use super::Ui;
use super::host::ProjectRow;
use super::widgets::*;

pub fn menu(ui: &Ui, k: &Kit) -> El {
    let t = Tones::new(k);
    let mut nodes = vec![
        small(
            k,
            if !ui.summaries_error.is_empty() {
                ui.summaries_error.clone()
            } else if ui.projects_loading || ui.summaries_pending {
                "Refreshing project summaries…".to_owned()
            } else {
                "Recent projects · refreshed automatically · remote counts reflect the last Fetch"
                    .to_owned()
            },
        )
        .px(10.0),
    ];
    let projects = ui.project_rows.clone();
    if !projects.is_empty() {
        let height = projects.len().min(5) as f32 * 54.0;
        let keys: Vec<String> = projects.iter().map(|p| p.key.clone()).collect();
        let row_kit = k.clone();
        nodes.push(
            col()
                .key("project-list")
                .w_full()
                .h(height)
                .min_h(0.0)
                .scroll(ScrollSpec::default())
                .child(
                    col()
                        .key("project-rows")
                        .w_full()
                        .growth(GrowthSpec::default())
                        .virtual_rows(
                            projects.len(),
                            54.0,
                            move |_: &Ui, i| Cow::Owned(keys[i].clone()),
                            move |ui: &Ui, i| row_view(ui, &row_kit, &projects[i]),
                        ),
                ),
        );
    } else if !ui.projects_loading {
        nodes.push(small(k, "No recent projects. Add a repository to begin."));
    }
    col()
        .key("project-menu")
        .w(960.0)
        .padding(6.0)
        .gap(3.0)
        .fill(t.raised)
        .children(nodes)
}

fn row_view(ui: &Ui, k: &Kit, project: &ProjectRow) -> El {
    let t = Tones::new(k);
    let p = &project.overview;
    let active = ui.snapshot().is_some_and(|s| s.root == p.root);
    let root = p.root.clone();
    let counts: Vec<El> = if !p.error.is_empty() {
        vec![
            text("! Repository unavailable · choose to retry")
                .font(k.ty.ui_medium)
                .color(t.danger),
        ]
    } else {
        metrics(k, &project.key, p)
    };
    col()
        .key(project.key.clone())
        .w_full()
        .h(54.0)
        .px(12.0)
        .py(6.0)
        .gap(2.0)
        .radius(k.radius.sm)
        .fill(if active { t.selection } else { t.raised })
        .hover(t.hover)
        .role("button")
        .label(format!("Open project {}", p.root))
        .disabled(ui.busy || ui.selecting)
        .on_press(move |ui: &mut Ui| ui.project_choose(&root))
        .child(
            row()
                .key("title")
                .w_full()
                .gap(12.0)
                .items_center()
                .child(strong(
                    k,
                    if active {
                        format!("✓ {}", p.name)
                    } else {
                        p.name.clone()
                    },
                ))
                .child(small(k, p.branch.clone()))
                .child(small(k, p.root.clone()).grow(1.0).min_w(0.0).truncate()),
        )
        .child(row().key("counts").w_full().items_center().children(counts))
}

/// A project's change and sync counts, as quiet chips (no tooltips: the list may hold hundreds).
fn metrics(k: &Kit, key: &str, p: &alloy::projects::Overview) -> Vec<El> {
    let mut chips = vec![
        metric_chip(k, format!("{key}-changes"), "Δ", p.files, k.c.warning.fg),
        metric_chip(k, format!("{key}-added"), "+", p.added, k.c.success.fg),
        metric_chip(
            k,
            format!("{key}-modified"),
            "~",
            p.modified,
            k.c.text_accent,
        ),
        metric_chip(k, format!("{key}-deleted"), "−", p.deleted, k.c.danger.fg),
        metric_chip(k, format!("{key}-staged"), "✓", p.staged, k.c.success.fg),
    ];
    if p.conflicts > 0 {
        chips.push(metric_chip(
            k,
            format!("{key}-conflicts"),
            "!",
            p.conflicts,
            k.c.danger.fg,
        ));
    }
    chips.push(small(k, "│"));
    if p.upstream.is_empty() {
        chips.push(mono(k, "⇅ —").color(k.c.text_muted));
    } else {
        chips.push(metric_chip(
            k,
            format!("{key}-push"),
            "↑",
            p.ahead,
            k.c.text_accent,
        ));
        chips.push(metric_chip(
            k,
            format!("{key}-pull"),
            "↓",
            p.behind,
            k.c.warning.fg,
        ));
    }
    chips
}

pub fn form(ui: &Ui, k: &Kit) -> El {
    if !ui.add_project {
        return row();
    }
    let busy = ui.busy;
    row()
        .key("project-form")
        .w_full()
        .px(10.0)
        .py(4.0)
        .gap(6.0)
        .items_center()
        .child(
            TextInput::new(&ui.root)
                .label("Repository path")
                .placeholder("/path/to/repository")
                .width(None)
                .disabled(busy)
                .on_edit(|ui: &mut Ui| &mut ui.root)
                .on_submit(|ui: &mut Ui, _| ui.open_repo())
                .build(k)
                .key("repository")
                .grow(1.0),
        )
        .child(button(k, "open-repo", "Open", true, |ui: &mut Ui| {
            ui.open_repo()
        }))
        .child(button(k, "browse", "Browse…", true, |ui: &mut Ui| {
            ui.browse()
        }))
        .child(button(
            k,
            "project-add-cancel",
            "Cancel",
            true,
            |ui: &mut Ui| ui.project_add(),
        ))
}
