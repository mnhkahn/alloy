//! Small shared pieces of chrome: compact buttons, the staging checkbox, dropdowns and tooltips.
use rune::{Color, El, el, row, text};
use rune_kit::{Button, ButtonVariant, ControlSize, Kit, Placement, Select, SelectOption, Tooltip};

pub fn label(k: &Kit, value: impl Into<String>) -> El {
    text(value.into()).font(k.ty.ui).color(k.c.text_base)
}

pub fn small(k: &Kit, value: impl Into<String>) -> El {
    text(value.into()).font(k.ty.small).color(k.c.text_muted)
}

pub fn strong(k: &Kit, value: impl Into<String>) -> El {
    text(value.into()).font(k.ty.ui_medium).color(k.c.text_base)
}

pub fn mono(k: &Kit, value: impl Into<String>) -> El {
    text(value.into()).font(k.ty.mono).color(k.c.text_base)
}

/// A compact neutral button that drops its handler while disabled.
pub fn button<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    value: impl Into<String>,
    enabled: bool,
    f: impl Fn(&mut S) + 'static,
) -> El {
    Button::new(value)
        .variant(ButtonVariant::Neutral)
        .control_size(ControlSize::Regular)
        .disabled(!enabled)
        .on_press(f)
        .build(k)
        .key(key.into())
}

pub fn primary_button<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    value: impl Into<String>,
    enabled: bool,
    f: impl Fn(&mut S) + 'static,
) -> El {
    Button::new(value)
        .variant(ButtonVariant::Contrast)
        .control_size(ControlSize::Regular)
        .disabled(!enabled)
        .on_press(f)
        .build(k)
        .key(key.into())
}

/// A flat text actuator for toolbars and bars: the old UI's `text(..).on_click(..)` look.
pub fn flat_button<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    value: impl Into<String>,
    enabled: bool,
    f: impl Fn(&mut S) + 'static,
) -> El {
    let mut node = text(value.into())
        .key(key)
        .font(k.ty.ui)
        .color(if enabled {
            k.c.text_base
        } else {
            k.c.text_faint
        })
        .px(7.0)
        .py(3.0)
        .radius(k.radius.sm)
        .fill(k.c.surface_raised)
        .hover(k.c.surface_hover)
        .role("button")
        .disabled(!enabled)
        .on_press(f);
    if !enabled {
        node = node.opacity(0.4);
    }
    node
}

pub fn selected_flat_button<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    value: impl Into<String>,
    selected: bool,
    enabled: bool,
    f: impl Fn(&mut S) + 'static,
) -> El {
    flat_button(k, key, value, enabled, f).fill(if selected {
        k.c.surface_hover
    } else {
        k.c.surface_raised
    })
}

/// The 16 px staging box: empty, ticked, or a dash for partly staged files and groups.
#[allow(clippy::too_many_arguments)]
pub fn check_box<S: 'static>(
    k: &Kit,
    key: impl Into<String>,
    name: impl Into<String>,
    checked: bool,
    mixed: bool,
    enabled: bool,
    f: impl Fn(&mut S) + 'static,
) -> El {
    let glyph = if mixed {
        "−"
    } else if checked {
        "✓"
    } else {
        ""
    };
    let mut node = text(glyph)
        .key(key)
        .font(k.ty.small)
        .color(if checked {
            k.c.text_inverse
        } else {
            k.c.text_base
        })
        .w(16.0)
        .h(16.0)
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
            Color::TRANSPARENT
        })
        .role("checkbox")
        .label(name)
        .checked(checked)
        .focusable(true)
        .disabled(!enabled)
        .on_press(f);
    if mixed {
        node = node.checked_mixed();
    }
    node
}

/// A kit dropdown keyed by option id, with its open state owned by the app.
#[allow(clippy::too_many_arguments)]
pub fn select<S: 'static>(
    k: &Kit,
    layer: &mut Vec<El>,
    key: &str,
    name: &str,
    options: Vec<SelectOption>,
    current: Option<&str>,
    open: bool,
    width: f32,
    enabled: bool,
    on_toggle: impl Fn(&mut S) + 'static,
    on_close: impl Fn(&mut S) + 'static,
    on_choose: impl Fn(&mut S, &str, &mut rune::Tx) + Clone + 'static,
) -> El {
    Select::options(key, options)
        .current(current)
        .open(open)
        .width(width)
        .label(name.to_owned())
        .disabled(!enabled)
        .on_toggle(on_toggle)
        .on_close(on_close)
        .on_choose(on_choose)
        .build(k, layer)
}

pub fn tooltip(
    k: &Kit,
    layer: &mut Vec<El>,
    key: impl Into<String>,
    value: impl Into<String>,
    trigger: El,
    placement: Placement,
) -> El {
    let value = value.into();
    Tooltip::new(key)
        .trigger(trigger)
        .label(value)
        .placement(placement)
        .build(k, layer)
}

/// A one-line strip of help text, the old `small(..)` in a row of its own.
pub fn note(k: &Kit, value: impl Into<String>) -> El {
    row().child(small(k, value))
}

pub fn spacer() -> El {
    row().grow(1.0)
}

/// The handful of semantic colours the views use, mapped onto the kit's neutral palette.
#[derive(Clone, Copy)]
pub struct Tones {
    pub bg: Color,
    pub panel: Color,
    pub raised: Color,
    pub hover: Color,
    pub selection: Color,
    pub text: Color,
    pub muted: Color,
    pub faint: Color,
    pub border: Color,
    pub border_strong: Color,
    pub accent: Color,
    pub accent_text: Color,
    pub on_accent: Color,
    pub success: Color,
    pub warning: Color,
    pub danger: Color,
}

impl Tones {
    pub fn new(k: &Kit) -> Self {
        Self {
            bg: k.c.bg_base,
            panel: k.c.layer_01,
            raised: k.c.surface_raised,
            hover: k.c.surface_hover,
            selection: k.c.layer_02,
            text: k.c.text_base,
            muted: k.c.text_muted,
            faint: k.c.text_faint,
            border: k.c.border_base,
            border_strong: k.c.border_strong,
            accent: k.c.bg_accent,
            accent_text: k.c.text_accent,
            on_accent: k.c.text_inverse,
            success: k.c.success.fg,
            warning: k.c.warning.fg,
            danger: k.c.danger.fg,
        }
    }
}

/// A one-pixel rule.
pub fn rule(k: &Kit) -> El {
    el().w_full().h(1.0).fill(k.c.border_weak)
}

/// A count chip: the symbol and number, coloured only when there is something to show.
pub fn metric_chip(
    k: &Kit,
    key: impl Into<String>,
    symbol: &str,
    count: usize,
    color: Color,
) -> El {
    text(format!("{symbol}{count}"))
        .key(key)
        .font(k.ty.mono)
        .color(if count > 0 { color } else { k.c.text_muted })
        .px(4.0)
        .py(1.0)
        .radius(3.0)
        .border(1.0, if count > 0 { color } else { Color::TRANSPARENT })
        .fill(if count > 0 {
            k.c.bg_base
        } else {
            Color::TRANSPARENT
        })
}

/// A count chip with a tooltip naming what it counts.
#[allow(clippy::too_many_arguments)]
pub fn status_metric(
    k: &Kit,
    layer: &mut Vec<El>,
    key: &str,
    symbol: &str,
    count: usize,
    name: &str,
    color: Color,
) -> El {
    let description = format!("{name}: {count}");
    tooltip(
        k,
        layer,
        format!("{key}-tip"),
        description.clone(),
        metric_chip(k, key, symbol, count, color)
            .role("img")
            .label(description),
        Placement::Top,
    )
}
