//! The document viewer: tabs, the toolbar, split and unified diffs with per-block staging,
//! the editor, image and audio previews and the three-way merge view.
use alloy::preview::ImagePreview;
use rune::tok::TextStyle;
use rune::{El, SurfaceFit, col, el, row, text};
use rune_kit::diff::{Annotation, DiffMode, DiffOptions, DiffState, FileDiff, LineRef, Side};
use rune_kit::{CodeView, Kit, Placement, SelectOption, TextArea};

use super::Ui;
use super::model::{self, HunkAction, HunkEvent, Layout, Whitespace};
use super::widgets::*;

/// Everything the open diff is built from; a change to any part rebuilds it.
#[derive(Clone, PartialEq, Eq)]
pub struct DiffKey {
    revision: u64,
    hide_unchanged: bool,
    whitespace: Whitespace,
    mode: Layout,
    staged: bool,
}

pub fn diff_key(ui: &Ui) -> Option<DiffKey> {
    let d = ui.doc()?;
    if d.conflict || d.added || !d.note.is_empty() || d.images.is_some() || d.audio.is_some() {
        return None;
    }
    Some(DiffKey {
        revision: ui.doc_revision(),
        hide_unchanged: ui.hide_unchanged,
        whitespace: ui.whitespace,
        mode: ui.mode,
        staged: d.staged,
    })
}

pub fn build_diff(ui: &Ui) -> DiffState {
    let Some(d) = ui.doc() else {
        return DiffState::default();
    };
    if diff_key(ui).is_none() {
        return DiffState::default();
    }
    let options = DiffOptions::new()
        .context(if ui.hide_unchanged {
            3
        } else {
            d.left.lines().count() as u32 + 1
        })
        .ignore_edge_whitespace(ui.whitespace != Whitespace::Exact);
    let file = FileDiff::from_texts_with(d.path.clone(), &d.left, ui.draft(), options);
    let mut state = DiffState::new(vec![file]);
    state.set_mode(if ui.mode == Layout::Split {
        DiffMode::Split
    } else {
        DiffMode::Unified
    });
    if d.staged_hunks.is_some() {
        let annotations: Vec<Annotation> = d
            .hunks
            .iter()
            .enumerate()
            .filter(|(_, h)| h.end > h.start)
            .map(|(index, h)| {
                Annotation::new(
                    0,
                    LineRef::new(Side::New, h.start as u32 + 1),
                    index.to_string(),
                )
            })
            .collect();
        state.set_annotations(annotations);
    }
    state
}

pub fn view(ui: &Ui, k: &Kit, layer: &mut Vec<El>) -> El {
    let t = Tones::new(k);
    let Some(d) = ui.doc().cloned() else {
        return col()
            .key("empty-viewer")
            .grow(1.0)
            .min_w(0.0)
            .items_center()
            .justify_center()
            .gap(12.0)
            .child(
                text("Select a file to review")
                    .font(TextStyle::new(22.0, 600.0))
                    .color(t.text),
            )
            .child(small(
                k,
                "Choose a changed file on the left. File changes refresh automatically.",
            ));
    };
    let source_key = format!("work:{}", d.path);
    let show_image = ui.show_image_preview(&d, &source_key);
    let busy = ui.busy && !ui.ai_running;
    let dirty = ui.dirty();

    let mut toolbar = vec![
        flat_button(k, "previous-file", "←", true, |ui: &mut Ui| {
            ui.previous_file()
        })
        .disabled(busy),
        flat_button(k, "next-file", "→", true, |ui: &mut Ui| ui.next_file()).disabled(busy),
        flat_button(
            k,
            "toggle-editor",
            if ui.editor { "Hide editor" } else { "Edit" },
            d.editable,
            |ui: &mut Ui| ui.edit(),
        ),
    ];
    if model::AppState::image_source_available(&d) {
        toolbar.push(flat_button(
            k,
            "toggle-source",
            if show_image {
                "Show Source"
            } else {
                "Show Preview"
            },
            true,
            move |ui: &mut Ui| ui.toggle_image_source(&source_key),
        ));
    }
    let mut after = vec![
        select(
            k,
            layer,
            "viewer-mode",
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
            !show_image,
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
        ),
        select(
            k,
            layer,
            "whitespace",
            "Whitespace comparison",
            vec![
                SelectOption::new("exact", "Do not ignore"),
                SelectOption::new("ignore_changes", "Ignore changes"),
                SelectOption::new("ignore_all", "Ignore all spaces"),
            ],
            Some(match ui.whitespace {
                Whitespace::Exact => "exact",
                Whitespace::IgnoreChanges => "ignore_changes",
                Whitespace::IgnoreAll => "ignore_all",
            }),
            ui.whitespace_open,
            156.0,
            !show_image,
            |ui: &mut Ui| {
                let open = !ui.whitespace_open;
                ui.whitespace_open_changed(open);
            },
            |ui: &mut Ui| ui.whitespace_open_changed(false),
            |ui: &mut Ui, value: &str, _| {
                ui.whitespace_change(match value {
                    "exact" => Some(Whitespace::Exact),
                    "ignore_changes" => Some(Whitespace::IgnoreChanges),
                    "ignore_all" => Some(Whitespace::IgnoreAll),
                    _ => None,
                })
            },
        ),
        flat_button(
            k,
            "toggle-unchanged",
            if ui.hide_unchanged {
                "Hide unchanged"
            } else {
                "Show all lines"
            },
            true,
            |ui: &mut Ui| ui.toggle_unchanged(),
        ),
    ];
    if d.audio.is_some() {
        after = vec![small(k, "Audio preview")];
    } else if show_image {
        after = vec![
            small(k, "Image preview"),
            flat_button(
                k,
                "image-zoom",
                if ui.image_actual {
                    "Reduced size"
                } else {
                    "Actual size (100%)"
                },
                true,
                |ui: &mut Ui| ui.image_zoom(),
            ),
        ];
    } else if d.conflict {
        after = vec![small(k, "Merge conflict · edit the center result")];
    }
    toolbar.extend(after);
    if dirty {
        toolbar.push(flat_button(
            k,
            "save-draft",
            "Save",
            d.editable,
            |ui: &mut Ui| ui.save(),
        ));
        toolbar.push(flat_button(
            k,
            "discard-draft",
            "Discard",
            true,
            |ui: &mut Ui| ui.discard(),
        ));
    }
    if ui.advanced && !d.conflict {
        toolbar.push(selected_flat_button(
            k,
            "tab-local",
            "Local",
            ui.tab == model::Tab::Work,
            true,
            |ui: &mut Ui| ui.set_tab(model::Tab::Work),
        ));
        toolbar.push(selected_flat_button(
            k,
            "tab-staged",
            "Staged",
            ui.tab == model::Tab::Staged,
            true,
            |ui: &mut Ui| ui.set_tab(model::Tab::Staged),
        ));
        toolbar.push(flat_button(
            k,
            "stage-file",
            "Stage",
            !d.conflict,
            |ui: &mut Ui| ui.stage(),
        ));
        toolbar.push(flat_button(
            k,
            "unstage-file",
            "Unstage",
            !d.conflict,
            |ui: &mut Ui| ui.unstage(),
        ));
    }
    let old_path = ui
        .snapshot()
        .and_then(|s| s.files.iter().find(|f| f.path == d.path))
        .map(|f| f.old_path.clone())
        .unwrap_or_default();

    let mut children = vec![
        tabs(ui, k, &d.path),
        path_bar(ui, k, layer, &d.path, &old_path, "work-diff-path"),
        row()
            .key("viewer-toolbar")
            .w_full()
            .h(34.0)
            .px(6.0)
            .gap(4.0)
            .items_center()
            .scroll_x()
            .fill(t.raised)
            .children(toolbar),
    ];
    if show_image {
        let mut panes = Vec::new();
        if !d.added {
            panes.push(image_pane(
                ui,
                k,
                &format!("image-left-{}", d.path),
                d.images.as_ref().and_then(|i| i.left.as_ref()),
                "HEAD",
                false,
            ));
        }
        panes.push(image_pane(
            ui,
            k,
            &format!("image-right-{}", d.path),
            d.images.as_ref().and_then(|i| i.right.as_ref()),
            if d.staged {
                "Staged version"
            } else {
                "Current version"
            },
            d.added,
        ));
        children.push(
            row()
                .key("image-panes")
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0)
                .gap(1.0)
                .children(panes),
        );
    } else if let Some(audio) = &d.audio {
        let mut panes = Vec::new();
        if !d.added {
            panes.push(audio_pane(ui, k, audio.left.as_ref(), "HEAD"));
        }
        panes.push(audio_pane(
            ui,
            k,
            audio.right.as_ref(),
            if d.staged {
                "Staged version"
            } else {
                "Current version"
            },
        ));
        children.push(
            row()
                .key("audio-panes")
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0)
                .children(panes),
        );
    } else if !d.note.is_empty() {
        children.push(text(d.note.clone()).padding(24.0).color(t.warning));
    } else if d.conflict {
        children.extend(merge_view(ui, k, &d));
    } else {
        if d.added {
            children.push(
                row()
                    .key("added-header")
                    .w_full()
                    .h(26.0)
                    .px(8.0)
                    .gap(8.0)
                    .items_center()
                    .fill(t.raised)
                    .child(
                        text(if d.staged {
                            "Staged version"
                        } else {
                            "Current version"
                        })
                        .color(t.text),
                    )
                    .child(small(k, d.path.clone())),
            );
            children.push(
                CodeView::new(ui.draft())
                    .label("Current version")
                    .line_numbers(true)
                    .scroll_bar(true)
                    .width(None)
                    .build(k)
                    .key(format!("added-{}", d.path))
                    .w_full()
                    .grow(1.0)
                    .min_h(0.0)
                    .min_w(0.0),
            );
        } else {
            children.push(diff_view(ui, k, &d));
        }
        if ui.whitespace != Whitespace::Exact {
            children.push(small(
                k,
                "Choose Do not ignore to select or restore exact change blocks.",
            ));
        }
    }
    if !show_image && ui.editor && d.editable && !d.conflict {
        children.push(editor(ui, k));
    }
    col()
        .key("content")
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .disabled(ui.selecting)
        .children(children)
}

/// Open-file tabs across the top of the viewer.
fn tabs(ui: &Ui, k: &Kit, active: &str) -> El {
    let t = Tones::new(k);
    let tabs: Vec<El> = ui
        .open_tabs()
        .iter()
        .map(|path| {
            let active_tab = path == active;
            let close_path = path.clone();
            col()
                .key(format!("tab-{path}"))
                .h(38.0)
                .fill(t.raised)
                .child(
                    row()
                        .items_center()
                        .child(
                            text(format!("⇄ Commit: {}", model::file_name(path)))
                                .px(10.0)
                                .py(5.0)
                                .color(t.text)
                                .on_press({
                                    let path = path.clone();
                                    move |ui: &mut Ui| ui.select(&path)
                                }),
                        )
                        .child(
                            text("×")
                                .key(format!("close-tab-{path}"))
                                .role("button")
                                .label(format!("Close {path}"))
                                .px(6.0)
                                .py(5.0)
                                .color(t.muted)
                                .on_press(move |ui: &mut Ui| ui.close_tab(&close_path)),
                        ),
                )
                .child(
                    el().w_full()
                        .h(3.0)
                        .fill(if active_tab { t.accent } else { t.raised }),
                )
        })
        .collect();
    row()
        .key("document-tabs")
        .w_full()
        .h(38.0)
        .scroll_x()
        .fill(t.raised)
        .children(tabs)
}

/// The full path of the shown file, with the old path for renames.
pub fn path_bar(
    ui: &Ui,
    k: &Kit,
    layer: &mut Vec<El>,
    path: &str,
    old_path: &str,
    key: &str,
) -> El {
    let t = Tones::new(k);
    let root = ui.snapshot().map(|s| s.root.clone()).unwrap_or_default();
    let full_path = if root.is_empty() {
        path.to_owned()
    } else {
        format!("{root}/{path}")
    };
    let label = if old_path.is_empty() {
        full_path.clone()
    } else {
        format!("{root}/{old_path} → {full_path}")
    };
    let trigger = text(label.clone())
        .font(k.ty.mono)
        .color(t.muted)
        .min_w(0.0)
        .truncate()
        .selectable(true);
    let shown = tooltip(
        k,
        layer,
        format!("{key}-tip"),
        label,
        trigger,
        Placement::Bottom,
    );
    row()
        .key(format!("{key}-bar"))
        .w_full()
        .h(26.0)
        .min_w(0.0)
        .px(10.0)
        .gap(8.0)
        .items_center()
        .fill(t.raised)
        .child(shown.grow(1.0).min_w(0.0))
        .child(flat_button(
            k,
            format!("{key}-copy"),
            "Copy",
            !full_path.is_empty(),
            move |ui: &mut Ui| ui.copy_path(&full_path),
        ))
}

fn diff_view(ui: &Ui, k: &Kit, d: &alloy::git::Document) -> El {
    let t = Tones::new(k);
    let kc = k.clone();
    let revision = ui.doc_revision();
    let mut header = row()
        .key("diff-columns")
        .w_full()
        .h(24.0)
        .px(12.0)
        .gap(8.0)
        .items_center()
        .fill(t.raised);
    if ui.mode == Layout::Split {
        header = header
            .child(text("HEAD").grow(1.0).font(k.ty.small).color(t.muted))
            .child(
                text(if d.staged {
                    "Staged version"
                } else {
                    "Current version"
                })
                .grow(1.0)
                .font(k.ty.small)
                .color(t.muted),
            );
    }
    let diff = rune_kit::diff::DiffView::new(|ui: &Ui| &ui.diff, |ui: &mut Ui| &mut ui.diff)
        .key("active-diff")
        .annotation(move |ui: &Ui, a: &Annotation| hunk_control(ui, &kc, a, revision))
        .scroll_bar(true)
        .build(ui, k)
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0);
    col()
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .child(header)
        .child(diff)
}

/// The per-block staging controls under a change block.
fn hunk_control(ui: &Ui, k: &Kit, annotation: &Annotation, revision: u64) -> El {
    let index: usize = annotation.id.parse().unwrap_or(0);
    let Some(control) = ui.hunk_controls().into_iter().find(|c| c.index == index) else {
        return row();
    };
    let Some(d) = ui.doc() else {
        return row();
    };
    let Some(hunk) = d.hunks.get(index) else {
        return row();
    };
    let label = hunk.label.clone();
    row()
        .key(format!("hunk-control-{index}"))
        .w_full()
        .px(12.0)
        .py(2.0)
        .gap(8.0)
        .items_center()
        .fill(k.c.surface_hover)
        .child(check_box(
            k,
            format!("hunk-check-{index}"),
            format!("Stage block {}", index + 1),
            control.checked,
            false,
            true,
            move |ui: &mut Ui| {
                ui.hunk_action(HunkEvent {
                    index,
                    action: HunkAction::Toggle,
                    revision,
                })
            },
        ))
        .child(small(k, label))
        .child(flat_button(
            k,
            format!("hunk-restore-{index}"),
            "»",
            true,
            move |ui: &mut Ui| {
                ui.hunk_action(HunkEvent {
                    index,
                    action: HunkAction::Restore,
                    revision,
                })
            },
        ))
}

fn editor(ui: &Ui, k: &Kit) -> El {
    let t = Tones::new(k);
    col()
        .key("editor-pane")
        .w_full()
        .h(320.0)
        .padding(6.0)
        .gap(4.0)
        .fill(t.raised)
        .child(
            row()
                .key("editor-header")
                .w_full()
                .justify_between()
                .child(
                    text("WORKING TREE · EDIT")
                        .font(k.ty.ui_medium)
                        .color(t.text),
                )
                .child(small(
                    k,
                    if ui.dirty() {
                        "● Unsaved draft"
                    } else {
                        "Saved"
                    },
                )),
        )
        .child(
            TextArea::new(ui.draft_edit())
                .label("Editable file content")
                .width(None)
                .rows(15)
                .read_only(ui.busy || ui.selecting)
                .on_edit(|ui: &mut Ui| ui.draft_edit_mut())
                .on_change(|ui: &mut Ui, _| ui.draft_changed())
                .build(k)
                .key("editor"),
        )
}

fn merge_view(ui: &Ui, k: &Kit, d: &alloy::git::Document) -> Vec<El> {
    let t = Tones::new(k);
    let mut children = vec![
        row()
            .key("merge-bar")
            .gap(6.0)
            .items_center()
            .scroll_x()
            .child(small(k, "MERGE · Local → Result ← Incoming"))
            .child(flat_button(
                k,
                "toggle-base",
                "Base",
                true,
                |ui: &mut Ui| ui.base_toggle(),
            ))
            .child(flat_button(
                k,
                "resolve",
                "Mark resolved",
                !ui.merge_markers(),
                |ui: &mut Ui| ui.resolve(),
            ))
            .child(flat_button(
                k,
                "resolve-delete",
                "Resolve as deletion",
                true,
                |ui: &mut Ui| ui.delete_prompt(),
            )),
    ];
    let result_header = row()
        .key("result-header")
        .w_full()
        .h(32.0)
        .px(6.0)
        .gap(6.0)
        .items_center()
        .justify_between()
        .fill(t.selection)
        .child(text("RESULT").font(k.ty.ui_medium).color(t.text))
        .child(small(k, if ui.dirty() { "● Unsaved" } else { "Saved" }));
    let result = col()
        .key("merge-result-pane")
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .child(result_header)
        .child(
            TextArea::new(ui.draft_edit())
                .label("Final merged version")
                .width(None)
                .rows(24)
                .read_only(ui.busy || ui.selecting)
                .on_edit(|ui: &mut Ui| ui.draft_edit_mut())
                .on_change(|ui: &mut Ui, _| ui.draft_changed())
                .build(k)
                .key("merge-result")
                .grow(1.0)
                .min_h(0.0),
        );
    children.push(
        row()
            .key("three-way-merge")
            .w_full()
            .grow(1.0)
            .min_h(0.0)
            .min_w(0.0)
            .gap(1.0)
            .child(merge_source(
                ui,
                k,
                "merge-local",
                "LOCAL",
                &d.ours,
                "ours",
                d,
            ))
            .child(result)
            .child(merge_source(
                ui,
                k,
                "merge-incoming",
                "INCOMING",
                &d.theirs,
                "theirs",
                d,
            )),
    );
    if ui.base_view {
        children.push(
            CodeView::new(&d.base)
                .label("COMMON ANCESTOR")
                .line_numbers(true)
                .scroll_bar(true)
                .width(None)
                .build(k)
                .key(format!("base-{}", d.path))
                .w_full()
                .h(160.0),
        );
    }
    let mut actions: Vec<El> = Vec::new();
    for (number, _) in ui
        .draft()
        .lines()
        .filter(|line| line.starts_with("<<<<<<<"))
        .enumerate()
    {
        actions.push(small(k, format!("Block {}", number + 1)));
        for (choice, label) in [("ours", "Local"), ("theirs", "Incoming"), ("both", "Both")] {
            actions.push(flat_button(
                k,
                format!("choose-{number}-{choice}"),
                label,
                true,
                move |ui: &mut Ui| ui.choose(number, choice),
            ));
        }
    }
    children.push(
        row()
            .key("conflict-actions")
            .w_full()
            .min_h(28.0)
            .gap(6.0)
            .scroll_x()
            .children(actions),
    );
    children
}

fn merge_source(
    ui: &Ui,
    k: &Kit,
    key: &str,
    label: &str,
    source: &str,
    side: &str,
    d: &alloy::git::Document,
) -> El {
    let t = Tones::new(k);
    let button_label = if ui.merge_side_deleted(d, side) {
        "Keep deletion"
    } else if side == "ours" {
        "Use Local"
    } else {
        "Use Incoming"
    };
    let side_owned = side.to_owned();
    col()
        .key(format!("{key}-pane"))
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .child(
            row()
                .key(format!("{key}-header"))
                .w_full()
                .h(32.0)
                .px(6.0)
                .gap(6.0)
                .items_center()
                .fill(t.raised)
                .child(strong(k, label).grow(1.0))
                .child(flat_button(
                    k,
                    format!("{key}-use"),
                    button_label,
                    true,
                    move |ui: &mut Ui| ui.accept_file(&side_owned),
                )),
        )
        .child(
            CodeView::new(source)
                .label(label)
                .line_numbers(true)
                .scroll_bar(true)
                .width(None)
                .build(k)
                .key(key)
                .grow(1.0)
                .min_w(0.0)
                .min_h(0.0),
        )
}

pub(super) fn image_pane(
    ui: &Ui,
    k: &Kit,
    key: &str,
    preview: Option<&ImagePreview>,
    label: &str,
    single: bool,
) -> El {
    let t = Tones::new(k);
    let mut nodes = vec![text(label).padding(8.0).color(t.text).fill(t.raised)];
    match preview {
        None => nodes.push(small(k, "No image in this version")),
        Some(p) if !p.error.is_empty() => {
            nodes.push(text(p.error.clone()).padding(16.0).color(t.warning))
        }
        Some(p) => {
            nodes.push(
                small(
                    k,
                    format!(
                        "{} · {} × {} · {} KB",
                        p.format,
                        p.width,
                        p.height,
                        p.bytes / 1024
                    ),
                )
                .px(8.0)
                .py(4.0),
            );
            let (mut w, mut h) = (p.width as f32, p.height as f32);
            if !ui.image_actual {
                let limit = if single { 760.0 } else { 400.0 };
                let scale = (limit / w).min(540.0 / h).min(1.0);
                w *= scale;
                h *= scale;
            }
            let backdrop = if p.format == "SVG" {
                rune::color::hex("#85878a").unwrap_or(t.raised)
            } else {
                rune::color::hex("#303236").unwrap_or(t.raised)
            };
            let image = match ui.image(&p.asset) {
                Some(image) => el().w(w).h(h).pixels_fit(image.pixels(), SurfaceFit::Fit),
                None => el().w(w).h(h),
            };
            nodes.push(
                col()
                    .key(key)
                    .grow(1.0)
                    .min_h(0.0)
                    .min_w(0.0)
                    .padding(12.0)
                    .scroll_xy()
                    .fill(backdrop)
                    .child(image),
            );
        }
    }
    col()
        .key(format!("{key}-pane"))
        .grow(1.0)
        .min_w(0.0)
        .min_h(0.0)
        .children(nodes)
}

fn audio_time(seconds: f64) -> String {
    let n = seconds as u64;
    let rest = n % 60;
    format!("{}:{}{}", n / 60, if rest < 10 { "0" } else { "" }, rest)
}

pub(super) fn audio_pane(
    ui: &Ui,
    k: &Kit,
    preview: Option<&alloy::audio::AudioPreview>,
    label: &str,
) -> El {
    let t = Tones::new(k);
    let mut nodes = vec![text(label).padding(8.0).color(t.text).fill(t.raised)];
    match preview {
        None => nodes.push(small(k, "No audio in this version")),
        Some(p) if !p.error.is_empty() => {
            nodes.push(text(p.error.clone()).padding(16.0).color(t.warning))
        }
        Some(p) => {
            let active = ui.audio_status.asset == p.asset;
            let playing = active && ui.audio_status.playing;
            let asset = p.asset.clone();
            nodes.push(small(k, format!("{} · {} KB", p.format, p.bytes / 1024)));
            nodes.push(
                row()
                    .key(format!("audio-controls-{asset}"))
                    .gap(8.0)
                    .items_center()
                    .child(flat_button(
                        k,
                        format!("audio-toggle-{asset}"),
                        if playing { "Pause" } else { "Play" },
                        true,
                        {
                            let asset = asset.clone();
                            move |ui: &mut Ui| ui.audio_toggle(&asset)
                        },
                    ))
                    .child(flat_button(
                        k,
                        format!("audio-restart-{asset}"),
                        "Restart",
                        true,
                        move |ui: &mut Ui| ui.audio_restart(&asset),
                    ))
                    .child(small(
                        k,
                        if active {
                            format!(
                                "{} / {}",
                                audio_time(ui.audio_status.position),
                                audio_time(ui.audio_status.duration)
                            )
                        } else {
                            "Ready to play".to_owned()
                        },
                    )),
            );
        }
    }
    col()
        .grow(1.0)
        .min_w(0.0)
        .padding(12.0)
        .gap(12.0)
        .children(nodes)
}
