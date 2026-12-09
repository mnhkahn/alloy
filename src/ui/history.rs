//! The commit log: a paged list of commits, the selected commit's message and files, and the
//! diff of a file in that commit.
use rune::{El, ScrollSpec, col, el, row, text};
use rune_kit::diff::{DiffMode, DiffOptions, DiffState, FileDiff};
use rune_kit::{Kit, SelectOption};

use super::Ui;
use super::content;
use super::model::{self, Layout, short_id};
use super::widgets::*;

/// What the historical diff is built from.
#[derive(Clone, PartialEq, Eq)]
pub struct HistoryDiffKey {
    commit: String,
    path: String,
    mode: Layout,
}

pub fn diff_key(ui: &Ui) -> Option<HistoryDiffKey> {
    let d = ui.history_doc.as_ref()?;
    let details = ui.history_details.as_ref()?;
    if !d.note.is_empty() || d.images.is_some() || d.audio.is_some() {
        return None;
    }
    Some(HistoryDiffKey {
        commit: details.commit.id.clone(),
        path: d.path.clone(),
        mode: ui.mode,
    })
}

pub fn build_diff(ui: &Ui) -> DiffState {
    let (Some(d), Some(_)) = (ui.history_doc.as_ref(), ui.history_details.as_ref()) else {
        return DiffState::default();
    };
    if diff_key(ui).is_none() {
        return DiffState::default();
    }
    let file = FileDiff::from_texts_with(
        d.path.clone(),
        &d.left,
        &d.right,
        DiffOptions::new().context(3),
    );
    let mut state = DiffState::new(vec![file]);
    state.set_mode(if ui.mode == Layout::Split {
        DiffMode::Split
    } else {
        DiffMode::Unified
    });
    state
}

pub fn view(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let Some(s) = ui.snapshot().cloned() else {
        return col();
    };
    let open = ui.history_doc.is_some();
    let mut column = col()
        .key("history-view")
        .w_full()
        .h_full()
        .min_h(0.0)
        .min_w(0.0);
    if open {
        column = column
            .child(diff_view(ui, k, layer))
            .child(rule(k))
            .child(panel(ui, k, &s).h(320.0).min_h(220.0));
    } else {
        column = column.child(panel(ui, k, &s).grow(1.0).min_h(0.0));
    }
    column
}

fn diff_view(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tones::new(k);
    let Some(d) = ui.history_doc.clone() else {
        return row();
    };
    let Some(details) = ui.history_details.clone() else {
        return row();
    };
    let left_label = details
        .commit
        .parents
        .first()
        .map(|p| short_id(p).to_owned())
        .unwrap_or_else(|| "Empty tree".to_owned());
    let right_label = short_id(&details.commit.id).to_owned();
    let old_path = details
        .files
        .iter()
        .find(|f| f.path == d.path)
        .map(|f| f.old_path.clone())
        .unwrap_or_default();
    let source_key = format!("history:{}:{}", details.commit.id, d.path);
    let show_image = ui.show_image_preview(&d, &source_key);
    let mut toolbar = vec![
        text(format!("Diff · {}", model::file_name(&d.path)))
            .grow(1.0)
            .min_w(0.0)
            .truncate()
            .color(t.text),
    ];
    if !show_image {
        toolbar.push(select(
            k,
            layer,
            "history-diff-mode",
            "Diff layout",
            vec![
                SelectOption::new("split", "Side-by-side viewer"),
                SelectOption::new("unified", "Unified viewer"),
            ],
            Some(if ui.mode == Layout::Split {
                "split"
            } else {
                "unified"
            }),
            ui.mode_open,
            176.0,
            true,
            |ui: &mut Ui| {
                let open = !ui.mode_open;
                ui.mode_open_changed(open);
            },
            |ui: &mut Ui| ui.mode_open_changed(false),
            |ui: &mut Ui, value: &str, _| {
                ui.set_mode(match value {
                    "split" => Some(Layout::Split),
                    "unified" => Some(Layout::Unified),
                    _ => None,
                })
            },
        ));
    }
    if model::AppState::image_source_available(&d) {
        toolbar.push(flat_button(
            k,
            "history-toggle-source",
            if show_image {
                "Show Source"
            } else {
                "Show Preview"
            },
            true,
            move |ui: &mut Ui| ui.toggle_image_source(&source_key),
        ));
    }
    toolbar.push(flat_button(
        k,
        "history-close-diff",
        "Close Diff",
        true,
        |ui: &mut Ui| ui.history_close_diff(),
    ));
    let mut nodes: Vec<El> = vec![
        row()
            .key("history-diff-toolbar")
            .w_full()
            .h(34.0)
            .px(8.0)
            .gap(8.0)
            .items_center()
            .fill(t.raised)
            .children(toolbar),
        content::path_bar(ui, k, layer, &d.path, &old_path, "history-diff-path"),
    ];
    if show_image {
        nodes.push(
            row()
                .key("history-image-panes")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .min_w(0.0)
                .gap(1.0)
                .child(content::image_pane(
                    ui,
                    k,
                    &format!("history-left-{right_label}-{}", d.path),
                    d.images.as_ref().and_then(|i| i.left.as_ref()),
                    &left_label,
                    false,
                ))
                .child(content::image_pane(
                    ui,
                    k,
                    &format!("history-right-{right_label}-{}", d.path),
                    d.images.as_ref().and_then(|i| i.right.as_ref()),
                    &right_label,
                    false,
                )),
        );
    } else if let Some(audio) = &d.audio {
        nodes.push(
            row()
                .key("history-audio-panes")
                .w_full()
                .grow(1.0)
                .min_w(0.0)
                .gap(1.0)
                .child(content::audio_pane(ui, k, audio.left.as_ref(), &left_label))
                .child(content::audio_pane(
                    ui,
                    k,
                    audio.right.as_ref(),
                    &right_label,
                )),
        );
    } else if !d.note.is_empty() {
        nodes.push(text(d.note.clone()).padding(12.0).color(t.text));
    } else {
        nodes.push(
            rune_kit::diff::DiffView::new(
                |ui: &Ui| &ui.history_diff,
                |ui: &mut Ui| &mut ui.history_diff,
            )
            .scroll_bar(true)
            .build(ui, k)
            .key("history-diff")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0),
        );
    }
    col()
        .key("history-diff-view")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .children(nodes)
}

fn panel(ui: &Ui, k: &Kit, s: &alloy::git::Snapshot) -> El {
    let t = Tones::new(k);
    let details = ui.history_details.clone();
    let mut list = vec![
        row()
            .key("history-head")
            .w_full()
            .padding(6.0)
            .gap(8.0)
            .items_center()
            .justify_between()
            .child(strong(k, format!("Log · {}", s.branch)))
            .child(flat_button(
                k,
                "history-toggle",
                "Local Changes",
                true,
                |ui: &mut Ui| ui.history_toggle(),
            )),
    ];
    let mut rows: Vec<El> = Vec::new();
    for commit in &ui.history_commits {
        let selected = ui.history_selected == commit.id;
        let id = commit.id.clone();
        rows.push(
            col()
                .key(format!("history-{}", commit.id))
                .role("button")
                .label(format!("Commit {}: {}", commit.id, commit.subject))
                .w_full()
                .px(10.0)
                .py(5.0)
                .gap(2.0)
                .radius(k.radius.sm)
                .fill(if selected { t.selection } else { t.bg })
                .hover(t.hover)
                .disabled(ui.busy)
                .on_press(move |ui: &mut Ui| ui.history_select(&id))
                .child(
                    text(commit.subject.clone())
                        .min_w(0.0)
                        .truncate()
                        .color(t.text),
                )
                .child(small(
                    k,
                    format!(
                        "{}  ·  {}  ·  {}",
                        short_id(&commit.id),
                        commit.author,
                        commit.date
                    ),
                )),
        );
    }
    if rows.is_empty() {
        rows.push(small(
            k,
            if ui.busy {
                "Loading commits…"
            } else {
                "No local commits yet"
            },
        ));
    }
    list.push(
        col()
            .key("history-list")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .scroll(ScrollSpec::default())
            .gap(1.0)
            .children(rows),
    );
    if ui.history_more {
        list.push(button(
            k,
            "history-more",
            "Load more commits",
            true,
            |ui: &mut Ui| ui.history_more(),
        ));
    }
    let left = col()
        .key("history-list-pane")
        .w_full()
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .pr(6.0)
        .children(list);

    let mut info: Vec<El> = Vec::new();
    match &details {
        None => info.push(small(
            k,
            "Select a commit to view its message and changed files.",
        )),
        Some(details) => {
            info.push(small(
                k,
                format!("{} · {}", details.commit.id, details.commit.author),
            ));
            info.push(small(k, details.commit.date.clone()));
            info.push(
                text(details.message.clone())
                    .key(format!("history-message-{}", details.commit.id))
                    .w_full()
                    .padding(6.0)
                    .radius(k.radius.sm)
                    .fill(t.raised)
                    .wrap()
                    .max_h(120.0)
                    .scroll(ScrollSpec::default())
                    .color(t.text),
            );
            info.push(
                row()
                    .key("history-files-head")
                    .w_full()
                    .gap(8.0)
                    .items_center()
                    .justify_between()
                    .child(small(k, format!("{} changed files", details.files.len())))
                    .child(flat_button(
                        k,
                        "history-show-diff",
                        "Show Diff",
                        !ui.history_file.is_empty(),
                        |ui: &mut Ui| ui.history_diff_selected(),
                    )),
            );
            if details.commit.parents.len() > 1 {
                info.push(small(k, "Merge commit · compared with first parent"));
            }
            let mut files: Vec<El> = Vec::new();
            for file in &details.files {
                let color = match file.status.as_str() {
                    "A" => t.success,
                    "D" => t.danger,
                    _ => t.accent_text,
                };
                let name = if file.old_path.is_empty() {
                    file.path.clone()
                } else {
                    format!("{} → {}", file.old_path, file.path)
                };
                let selected = ui.history_file == file.path;
                let path = file.path.clone();
                files.push(
                    row()
                        .key(format!("history-file-{}", file.path))
                        .role("button")
                        .label(format!("Show historical diff for {}", file.path))
                        .w_full()
                        .h(26.0)
                        .px(6.0)
                        .gap(6.0)
                        .items_center()
                        .radius(k.radius.sm)
                        .fill(if selected { t.selection } else { t.bg })
                        .hover(t.hover)
                        .disabled(ui.busy)
                        .on_press({
                            let path = path.clone();
                            move |ui: &mut Ui| ui.history_file_select(&path)
                        })
                        .on_double_press(move |ui: &mut Ui| ui.history_show_diff(&path))
                        .child(
                            text(file.status.clone())
                                .font(k.ty.mono)
                                .color(color)
                                .w(16.0),
                        )
                        .child(text(name).min_w(0.0).truncate().color(t.text)),
                );
            }
            info.push(
                col()
                    .key("history-files")
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .scroll(ScrollSpec::default())
                    .gap(1.0)
                    .children(files),
            );
        }
    }
    let right = col()
        .key("history-details")
        .grow(45.0)
        .min_w(0.0)
        .min_h(0.0)
        .padding(8.0)
        .pl(8.0)
        .gap(4.0)
        .children(info);
    row()
        .key("history-panel")
        .w_full()
        .min_h(0.0)
        .child(left.grow(55.0))
        .child(el().w(1.0).h_full().fill(k.c.border_base))
        .child(right)
}
