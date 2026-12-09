//! Built-in colour skins built on `rune_kit`'s `Kit::neutral` and `Kit::from_palette_focus`.
use rune::Color;
use rune::color::hex;
use rune_kit::{Kit, PaletteFocus, PaletteSeed};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ThemeGroup {
    Auto,
    Light,
    Dark,
}

#[derive(Clone, Copy, Debug)]
pub struct ThemePreset {
    pub id: &'static str,
    pub label: &'static str,
    pub group: ThemeGroup,
    seed: Option<(&'static str, &'static str, &'static str)>,
}

pub const DEFAULT_THEME: &str = "system";

pub const PRESETS: &[ThemePreset] = &[
    ThemePreset {
        id: "system",
        label: "跟随系统 (Auto)",
        group: ThemeGroup::Auto,
        seed: None,
    },
    // Light skins (12)
    ThemePreset {
        id: "light",
        label: "Neutral Light",
        group: ThemeGroup::Light,
        seed: None,
    },
    ThemePreset {
        id: "github-light",
        label: "GitHub Light",
        group: ThemeGroup::Light,
        seed: Some(("#ffffff", "#1f2328", "#0969da")),
    },
    ThemePreset {
        id: "paper",
        label: "Warm Paper",
        group: ThemeGroup::Light,
        seed: Some(("#f7f3eb", "#2b2620", "#b45309")),
    },
    ThemePreset {
        id: "solarized-light",
        label: "Solarized Light",
        group: ThemeGroup::Light,
        seed: Some(("#fdf6e3", "#073642", "#268bd2")),
    },
    ThemePreset {
        id: "catppuccin-latte",
        label: "Catppuccin Latte",
        group: ThemeGroup::Light,
        seed: Some(("#eff1f5", "#4c4f69", "#8839ef")),
    },
    ThemePreset {
        id: "tokyo-night-day",
        label: "Tokyo Night Day",
        group: ThemeGroup::Light,
        seed: Some(("#e1e2e7", "#3760bf", "#2e7de9")),
    },
    ThemePreset {
        id: "rose-pine-dawn",
        label: "Rosé Pine Dawn",
        group: ThemeGroup::Light,
        seed: Some(("#faf4ed", "#575279", "#d7827e")),
    },
    ThemePreset {
        id: "gruvbox-light",
        label: "Gruvbox Light",
        group: ThemeGroup::Light,
        seed: Some(("#fbf1c7", "#3c3836", "#d65d0e")),
    },
    ThemePreset {
        id: "everforest-light",
        label: "Everforest Light",
        group: ThemeGroup::Light,
        seed: Some(("#fdf6e3", "#5c6a72", "#8da101")),
    },
    ThemePreset {
        id: "ayu-light",
        label: "Ayu Light",
        group: ThemeGroup::Light,
        seed: Some(("#fafafa", "#575f66", "#ff9940")),
    },
    ThemePreset {
        id: "one-light",
        label: "One Light",
        group: ThemeGroup::Light,
        seed: Some(("#fafafa", "#383a42", "#4078f2")),
    },
    ThemePreset {
        id: "nord-light",
        label: "Nord Snow",
        group: ThemeGroup::Light,
        seed: Some(("#eceff4", "#2e3440", "#5e81ac")),
    },
    // Dark skins (20)
    ThemePreset {
        id: "dark",
        label: "Neutral Dark",
        group: ThemeGroup::Dark,
        seed: None,
    },
    ThemePreset {
        id: "github-dark",
        label: "GitHub Dark",
        group: ThemeGroup::Dark,
        seed: Some(("#0d1117", "#e6edf3", "#2f81f7")),
    },
    ThemePreset {
        id: "nord",
        label: "Nord",
        group: ThemeGroup::Dark,
        seed: Some(("#2e3440", "#eceff4", "#88c0d0")),
    },
    ThemePreset {
        id: "tokyo-night",
        label: "Tokyo Night",
        group: ThemeGroup::Dark,
        seed: Some(("#1a1b26", "#c0caf5", "#7aa2f7")),
    },
    ThemePreset {
        id: "tokyo-night-storm",
        label: "Tokyo Night Storm",
        group: ThemeGroup::Dark,
        seed: Some(("#24283b", "#c0caf5", "#7aa2f7")),
    },
    ThemePreset {
        id: "catppuccin",
        label: "Catppuccin Mocha",
        group: ThemeGroup::Dark,
        seed: Some(("#1e1e2e", "#cdd6f4", "#cba6f7")),
    },
    ThemePreset {
        id: "catppuccin-macchiato",
        label: "Catppuccin Macchiato",
        group: ThemeGroup::Dark,
        seed: Some(("#24273a", "#cad3f5", "#c6a0f6")),
    },
    ThemePreset {
        id: "catppuccin-frappe",
        label: "Catppuccin Frappé",
        group: ThemeGroup::Dark,
        seed: Some(("#303446", "#c6d0f5", "#ca9ee6")),
    },
    ThemePreset {
        id: "gruvbox",
        label: "Gruvbox Dark",
        group: ThemeGroup::Dark,
        seed: Some(("#282828", "#ebdbb2", "#fe8019")),
    },
    ThemePreset {
        id: "solarized-dark",
        label: "Solarized Dark",
        group: ThemeGroup::Dark,
        seed: Some(("#002b36", "#93a1a1", "#268bd2")),
    },
    ThemePreset {
        id: "dracula",
        label: "Dracula",
        group: ThemeGroup::Dark,
        seed: Some(("#282a36", "#f8f8f2", "#bd93f9")),
    },
    ThemePreset {
        id: "one-dark",
        label: "One Dark Pro",
        group: ThemeGroup::Dark,
        seed: Some(("#282c34", "#abb2bf", "#61afef")),
    },
    ThemePreset {
        id: "rose-pine",
        label: "Rosé Pine",
        group: ThemeGroup::Dark,
        seed: Some(("#191724", "#e0def4", "#ebbcba")),
    },
    ThemePreset {
        id: "rose-pine-moon",
        label: "Rosé Pine Moon",
        group: ThemeGroup::Dark,
        seed: Some(("#232136", "#e0def4", "#ea9a97")),
    },
    ThemePreset {
        id: "everforest-dark",
        label: "Everforest Dark",
        group: ThemeGroup::Dark,
        seed: Some(("#2d353b", "#d3c6aa", "#a7c080")),
    },
    ThemePreset {
        id: "kanagawa",
        label: "Kanagawa",
        group: ThemeGroup::Dark,
        seed: Some(("#1f1f28", "#dcd7ba", "#7e9cd8")),
    },
    ThemePreset {
        id: "monokai-pro",
        label: "Monokai Pro",
        group: ThemeGroup::Dark,
        seed: Some(("#2d2a2e", "#fcfcfa", "#ffd866")),
    },
    ThemePreset {
        id: "ayu-dark",
        label: "Ayu Dark",
        group: ThemeGroup::Dark,
        seed: Some(("#0b0e14", "#bfbdb6", "#e6b450")),
    },
    ThemePreset {
        id: "night-owl",
        label: "Night Owl",
        group: ThemeGroup::Dark,
        seed: Some(("#011627", "#d6deeb", "#82aaff")),
    },
    ThemePreset {
        id: "palenight",
        label: "Palenight",
        group: ThemeGroup::Dark,
        seed: Some(("#292d3e", "#a6accd", "#c792ea")),
    },
];

pub fn normalize(id: &str) -> &'static str {
    PRESETS
        .iter()
        .find(|p| p.id == id)
        .map(|p| p.id)
        .unwrap_or(DEFAULT_THEME)
}

fn c(code: &str) -> Color {
    hex(code).expect("valid hex colour")
}

pub fn kit(theme_id: &str, system_dark: bool) -> Kit {
    let id = normalize(theme_id);
    if id == "light" {
        return Kit::neutral(false);
    }
    if id == "dark" {
        return Kit::neutral(true);
    }
    if let Some((bg, fg, accent)) = PRESETS.iter().find(|p| p.id == id).and_then(|p| p.seed) {
        return Kit::from_palette_focus(
            PaletteSeed {
                bg: c(bg),
                fg: c(fg),
                accent: c(accent),
            },
            PaletteFocus::Accent,
        );
    }
    Kit::neutral(system_dark)
}
