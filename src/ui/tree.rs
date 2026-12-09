//! The repository tree: a lazily loaded directory listing beside a preview of the selected file.
use std::borrow::Cow;

use rune::{El, GrowthSpec, ScrollSpec, col, el, row, text};
use rune_kit::{CodeView, Kit};

use super::Ui;
use super::content;
use super::model::{self, TreeRow};
use super::widgets::*;

pub fn view(ui: &Ui, k: &Kit) -> El {
    let Some(s) = ui.snapshot().cloned() else {
        return col();
    };
    let rows = ui.tree_rows();
    let keys: Vec<String> = rows.iter().map(|r| r.key.clone()).collect();
    let row_kit = k.clone();
    let listing = col()
        .key("tree-list")
        .w(330.0)
        .h_full()
        .min_h(0.0)
        .scroll(ScrollSpec::default())
        .child(
            col()
                .key("tree-rows")
                .w_full()
                .growth(GrowthSpec::default())
                .virtual_rows(
                    rows.len(),
                    26.0,
                    move |_: &Ui, i| Cow::Owned(keys[i].clone()),
                    move |ui: &Ui, i| row_view(ui, &row_kit, &rows[i]),
                ),
        );
    col()
        .key("tree-view")
        .w_full()
        .h_full()
        .min_h(0.0)
        .min_w(0.0)
        .child(
            row()
                .key("tree-head")
                .w_full()
                .padding(6.0)
                .gap(8.0)
                .items_center()
                .justify_between()
                .child(strong(k, format!("Tree · {}", model::file_name(&s.root))))
                .child(flat_button(
                    k,
                    "tree-toggle",
                    "Local Changes",
                    true,
                    |ui: &mut Ui| ui.tree_toggle(),
                )),
        )
        .child(rule(k))
        .child(
            row()
                .key("tree-body")
                .w_full()
                .grow(1.0)
                .min_h(0.0)
                .min_w(0.0)
                .child(listing)
                .child(el().w(1.0).h_full().fill(k.c.border_base))
                .child(file_view(ui, k)),
        )
}

fn row_view(ui: &Ui, k: &Kit, item: &TreeRow) -> El {
    let t = Tones::new(k);
    let indent = 8.0 + 16.0 * item.depth.min(40) as f32;
    let node = row()
        .w_full()
        .h(26.0)
        .pl(indent)
        .pr(8.0)
        .gap(6.0)
        .items_center();
    if item.kind == "message" {
        return node
            .key(item.key.clone())
            .child(small(k, item.name.clone()));
    }
    let folder = item.kind == "folder";
    let symbol = if folder {
        if item.open { "▾" } else { "▸" }
    } else if item.kind == "link" {
        "↗"
    } else {
        "·"
    };
    let mut node = node.child(small(k, symbol).w(12.0)).child(
        text(item.name.clone())
            .min_w(0.0)
            .truncate()
            .color(t.text)
            .font(if folder { k.ty.ui_medium } else { k.ty.ui }),
    );
    let path = item.path.clone();
    if folder && !item.path.is_empty() {
        node = node
            .hover(t.hover)
            .role("button")
            .label(if item.open {
                format!("Collapse {}", item.path)
            } else {
                format!("Expand {}", item.path)
            })
            .on_press(move |ui: &mut Ui| ui.tree_expand(&path));
    } else if item.kind == "file" && !item.path.is_empty() {
        let selected = ui.tree_file == item.path;
        node = node
            .radius(k.radius.sm)
            .fill(if selected { t.selection } else { t.bg })
            .hover(t.hover)
            .role("button")
            .label(format!("Open {}", item.path))
            .on_press(move |ui: &mut Ui| ui.tree_open_file(&path));
    }
    node
}

fn file_view(ui: &Ui, k: &Kit) -> El {
    let t = Tones::new(k);
    let path = ui.tree_file.clone();
    let document = ui.tree_document.clone();
    let error = ui.tree_preview_error.clone();
    let source_key = format!("tree:{path}");
    let preview: El = if path.is_empty() {
        small(k, "Select a file to view its contents.").padding(12.0)
    } else if !error.is_empty() {
        text(error).padding(12.0).color(t.danger)
    } else if document.is_none() {
        small(k, "Loading file…").padding(12.0)
    } else {
        let d = document.as_ref().unwrap();
        if !d.note.is_empty() {
            small(k, d.note.clone()).padding(12.0)
        } else if ui.show_image_preview(d, &source_key) {
            content::image_pane(
                ui,
                k,
                &format!("tree-image-{path}"),
                d.images.as_ref().and_then(|i| i.right.as_ref()),
                model::file_name(&path),
                true,
            )
        } else if let Some(audio) = &d.audio {
            content::audio_pane(ui, k, audio.right.as_ref(), model::file_name(&path))
        } else if d.right.is_empty() {
            small(k, "Empty file").padding(12.0)
        } else {
            CodeView::new(&d.right)
                .label(&path)
                .line_numbers(true)
                .scroll_bar(true)
                .width(None)
                .build(k)
                .key(format!("tree-code-{}", ui.tree_preview_id))
                .grow(1.0)
                .min_h(0.0)
                .min_w(0.0)
        }
    };
    let mut nodes: Vec<El> = Vec::new();
    if !path.is_empty() {
        let mut toolbar: Vec<El> = vec![
            text(path.clone())
                .grow(1.0)
                .min_w(0.0)
                .truncate()
                .color(t.text),
        ];
        if let Some(d) = &document
            && model::AppState::image_source_available(d)
        {
            let key = source_key.clone();
            toolbar.push(flat_button(
                k,
                "tree-toggle-source",
                if ui.show_image_preview(d, &source_key) {
                    "Show Source"
                } else {
                    "Show Preview"
                },
                true,
                move |ui: &mut Ui| ui.toggle_image_source(&key),
            ));
        }
        let open_path = path.clone();
        toolbar.push(flat_button(
            k,
            "tree-open-external",
            "Open Externally",
            true,
            move |ui: &mut Ui| ui.tree_open_external(&open_path),
        ));
        nodes.push(
            row()
                .key("tree-file-toolbar")
                .w_full()
                .padding(6.0)
                .gap(8.0)
                .items_center()
                .children(toolbar),
        );
        nodes.push(rule(k));
    }
    nodes.push(preview.grow(1.0).min_h(0.0));
    col()
        .key("tree-file-preview")
        .grow(1.0)
        .min_h(0.0)
        .min_w(0.0)
        .children(nodes)
}
