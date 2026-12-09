//! Application color themes, aligned with the 21-skin catalog from CNote.
use serde::Serialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeSpec {
    pub id: &'static str,
    pub label: &'static str,
    pub family: &'static str,
    pub variant: &'static str,
    pub dark: bool,
    pub bg: u32,
    pub sidebar: u32,
    pub ink: u32,
    pub muted: u32,
    pub line: u32,
    pub active: u32,
    pub accent: u32,
    pub soft: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemeMenuItem {
    pub id: &'static str,
    pub label: &'static str,
    pub action: &'static str,
}

pub const DEFAULT_THEME_ID: &str = "dark";
pub const SYSTEM_THEME_ID: &str = "system";

pub const MENU_ITEMS: &[ThemeMenuItem] = &[
    ThemeMenuItem {
        id: "system",
        label: "跟随系统",
        action: "alloy.theme_system",
    },
    ThemeMenuItem {
        id: "light",
        label: "浅色",
        action: "alloy.theme_light",
    },
    ThemeMenuItem {
        id: "dark",
        label: "深色",
        action: "alloy.theme_dark",
    },
    ThemeMenuItem {
        id: "sepia",
        label: "暖纸",
        action: "alloy.theme_sepia",
    },
    ThemeMenuItem {
        id: "sakura",
        label: "樱花",
        action: "alloy.theme_sakura",
    },
    ThemeMenuItem {
        id: "mint",
        label: "薄荷",
        action: "alloy.theme_mint",
    },
    ThemeMenuItem {
        id: "lavender",
        label: "薰衣草",
        action: "alloy.theme_lavender",
    },
    ThemeMenuItem {
        id: "sand",
        label: "沙丘",
        action: "alloy.theme_sand",
    },
    ThemeMenuItem {
        id: "arctic",
        label: "冰川",
        action: "alloy.theme_arctic",
    },
    ThemeMenuItem {
        id: "solarized_light",
        label: "日光",
        action: "alloy.theme_solarized_light",
    },
    ThemeMenuItem {
        id: "ivory",
        label: "象牙",
        action: "alloy.theme_ivory",
    },
    ThemeMenuItem {
        id: "sky",
        label: "晴空",
        action: "alloy.theme_sky",
    },
    ThemeMenuItem {
        id: "nord",
        label: "极夜",
        action: "alloy.theme_nord",
    },
    ThemeMenuItem {
        id: "forest",
        label: "森林",
        action: "alloy.theme_forest",
    },
    ThemeMenuItem {
        id: "dracula",
        label: "德古拉",
        action: "alloy.theme_dracula",
    },
    ThemeMenuItem {
        id: "monokai",
        label: "莫诺凯",
        action: "alloy.theme_monokai",
    },
    ThemeMenuItem {
        id: "midnight",
        label: "午夜",
        action: "alloy.theme_midnight",
    },
    ThemeMenuItem {
        id: "ocean",
        label: "深海",
        action: "alloy.theme_ocean",
    },
    ThemeMenuItem {
        id: "gruvbox",
        label: "复古",
        action: "alloy.theme_gruvbox",
    },
    ThemeMenuItem {
        id: "solarized_dark",
        label: "暮光",
        action: "alloy.theme_solarized_dark",
    },
    ThemeMenuItem {
        id: "charcoal",
        label: "石墨",
        action: "alloy.theme_charcoal",
    },
];

/// Concrete color palettes. `light` and `dark` live in the `Default` family so
/// `set_theme_system("Default")` deterministically switches between them.
pub const THEMES: &[ThemeSpec] = &[
    ThemeSpec {
        id: "light",
        label: "浅色",
        family: "Default",
        variant: "Light",
        dark: false,
        bg: 0xffffff,
        sidebar: 0xf6f8fb,
        ink: 0x253047,
        muted: 0x657186,
        line: 0xe7ecf3,
        active: 0xe7f0ff,
        accent: 0x0d6efd,
        soft: 0xf5f8fc,
    },
    ThemeSpec {
        id: "dark",
        label: "深色",
        family: "Default",
        variant: "Dark",
        dark: true,
        bg: 0x191e29,
        sidebar: 0x151a24,
        ink: 0xdfe7f3,
        muted: 0xa4afc0,
        line: 0x2b3240,
        active: 0x233c63,
        accent: 0x82b1ff,
        soft: 0x242c3a,
    },
    ThemeSpec {
        id: "sepia",
        label: "暖纸",
        family: "Alloy",
        variant: "sepia",
        dark: false,
        bg: 0xf7efdf,
        sidebar: 0xefe5d2,
        ink: 0x4d4033,
        muted: 0x796953,
        line: 0xded1bc,
        active: 0xe9d8b9,
        accent: 0x936027,
        soft: 0xf0e5d1,
    },
    ThemeSpec {
        id: "sakura",
        label: "樱花",
        family: "Alloy",
        variant: "sakura",
        dark: false,
        bg: 0xfff5f7,
        sidebar: 0xf8e9ef,
        ink: 0x513b49,
        muted: 0x816675,
        line: 0xebd3de,
        active: 0xf2d9e5,
        accent: 0xa83e70,
        soft: 0xfae8f0,
    },
    ThemeSpec {
        id: "mint",
        label: "薄荷",
        family: "Alloy",
        variant: "mint",
        dark: false,
        bg: 0xf1faf5,
        sidebar: 0xe5f2eb,
        ink: 0x29483c,
        muted: 0x5b7b6a,
        line: 0xcfe3d7,
        active: 0xd7ecdf,
        accent: 0x247454,
        soft: 0xe6f3eb,
    },
    ThemeSpec {
        id: "lavender",
        label: "薰衣草",
        family: "Alloy",
        variant: "lavender",
        dark: false,
        bg: 0xf8f5ff,
        sidebar: 0xeee9f8,
        ink: 0x443a5b,
        muted: 0x75678e,
        line: 0xddd4ed,
        active: 0xe5dcf5,
        accent: 0x7952ad,
        soft: 0xefe9f8,
    },
    ThemeSpec {
        id: "sand",
        label: "沙丘",
        family: "Alloy",
        variant: "sand",
        dark: false,
        bg: 0xfaf5e9,
        sidebar: 0xf0e8d6,
        ink: 0x51472f,
        muted: 0x7d7154,
        line: 0xe3d9c1,
        active: 0xece0ba,
        accent: 0x8a681c,
        soft: 0xf2ead5,
    },
    ThemeSpec {
        id: "arctic",
        label: "冰川",
        family: "Alloy",
        variant: "arctic",
        dark: false,
        bg: 0xf2f8fc,
        sidebar: 0xe5eff6,
        ink: 0x304b60,
        muted: 0x617d91,
        line: 0xd1e0eb,
        active: 0xd8eaf6,
        accent: 0x256e9c,
        soft: 0xe7f1f8,
    },
    ThemeSpec {
        id: "solarized_light",
        label: "日光",
        family: "Alloy",
        variant: "solarized_light",
        dark: false,
        bg: 0xfdf6e3,
        sidebar: 0xeee8d5,
        ink: 0x53666b,
        muted: 0x667b80,
        line: 0xded8c5,
        active: 0xe5e3c8,
        accent: 0x147d9a,
        soft: 0xeee8d5,
    },
    ThemeSpec {
        id: "ivory",
        label: "象牙",
        family: "Alloy",
        variant: "ivory",
        dark: false,
        bg: 0xfffff5,
        sidebar: 0xf2f2e6,
        ink: 0x424439,
        muted: 0x727565,
        line: 0xe0e2d2,
        active: 0xe4e9d0,
        accent: 0x627332,
        soft: 0xf1f3e5,
    },
    ThemeSpec {
        id: "sky",
        label: "晴空",
        family: "Alloy",
        variant: "sky",
        dark: false,
        bg: 0xf5f7ff,
        sidebar: 0xe9edfa,
        ink: 0x354365,
        muted: 0x687696,
        line: 0xd7def0,
        active: 0xdce6fc,
        accent: 0x4569b4,
        soft: 0xeaf0fc,
    },
    ThemeSpec {
        id: "nord",
        label: "极夜",
        family: "Alloy",
        variant: "nord",
        dark: true,
        bg: 0x2e3440,
        sidebar: 0x272d38,
        ink: 0xe5e9f0,
        muted: 0xacb9cc,
        line: 0x434c5e,
        active: 0x434f65,
        accent: 0x88c0d0,
        soft: 0x3b4252,
    },
    ThemeSpec {
        id: "forest",
        label: "森林",
        family: "Alloy",
        variant: "forest",
        dark: true,
        bg: 0x1d2b24,
        sidebar: 0x17231d,
        ink: 0xdceadf,
        muted: 0xa2baa9,
        line: 0x344c3d,
        active: 0x31583e,
        accent: 0x90c695,
        soft: 0x293d30,
    },
    ThemeSpec {
        id: "dracula",
        label: "德古拉",
        family: "Alloy",
        variant: "dracula",
        dark: true,
        bg: 0x282a36,
        sidebar: 0x21222c,
        ink: 0xf8f8f2,
        muted: 0xb5b4cf,
        line: 0x44475a,
        active: 0x494262,
        accent: 0xbd93f9,
        soft: 0x343746,
    },
    ThemeSpec {
        id: "monokai",
        label: "莫诺凯",
        family: "Alloy",
        variant: "monokai",
        dark: true,
        bg: 0x272822,
        sidebar: 0x20211c,
        ink: 0xf8f8f2,
        muted: 0xb4b3a4,
        line: 0x45463c,
        active: 0x494b35,
        accent: 0xa6e22e,
        soft: 0x34352d,
    },
    ThemeSpec {
        id: "midnight",
        label: "午夜",
        family: "Alloy",
        variant: "midnight",
        dark: true,
        bg: 0x141b2d,
        sidebar: 0x101625,
        ink: 0xdce5ff,
        muted: 0x9eaccb,
        line: 0x2b3650,
        active: 0x293c65,
        accent: 0x91b4ff,
        soft: 0x202b43,
    },
    ThemeSpec {
        id: "ocean",
        label: "深海",
        family: "Alloy",
        variant: "ocean",
        dark: true,
        bg: 0x102b36,
        sidebar: 0x0c222c,
        ink: 0xd7edf4,
        muted: 0x91b5c2,
        line: 0x284854,
        active: 0x205565,
        accent: 0x6bd1d4,
        soft: 0x1b3b48,
    },
    ThemeSpec {
        id: "gruvbox",
        label: "复古",
        family: "Alloy",
        variant: "gruvbox",
        dark: true,
        bg: 0x282828,
        sidebar: 0x202020,
        ink: 0xebdbb2,
        muted: 0xbdae93,
        line: 0x504945,
        active: 0x504b32,
        accent: 0xfabd2f,
        soft: 0x3c3836,
    },
    ThemeSpec {
        id: "solarized_dark",
        label: "暮光",
        family: "Alloy",
        variant: "solarized_dark",
        dark: true,
        bg: 0x002b36,
        sidebar: 0x00212b,
        ink: 0xb3c6c7,
        muted: 0x93aaad,
        line: 0x28505a,
        active: 0x15505b,
        accent: 0x65c5cf,
        soft: 0x073642,
    },
    ThemeSpec {
        id: "charcoal",
        label: "石墨",
        family: "Alloy",
        variant: "charcoal",
        dark: true,
        bg: 0x242424,
        sidebar: 0x1c1c1c,
        ink: 0xe8e8e8,
        muted: 0xadadad,
        line: 0x414141,
        active: 0x424242,
        accent: 0xc4c4c4,
        soft: 0x303030,
    },
];

pub fn is_valid_id(id: &str) -> bool {
    MENU_ITEMS.iter().any(|item| item.id == id)
}

pub fn normalize_id(id: &str) -> &'static str {
    MENU_ITEMS
        .iter()
        .find(|item| item.id == id)
        .map_or(DEFAULT_THEME_ID, |item| item.id)
}

fn rgba(rgb: u32) -> u32 {
    (rgb << 8) | 0xff
}

fn blend(a: u32, b: u32, ratio: f32) -> u32 {
    let mix = |shift: u32| -> u32 {
        let ca = ((a >> shift) & 0xff) as f32;
        let cb = ((b >> shift) & 0xff) as f32;
        (ca + (cb - ca) * ratio).round().clamp(0.0, 255.0) as u32
    };
    (mix(16) << 16) | (mix(8) << 8) | mix(0)
}

fn is_light_color(rgb: u32) -> bool {
    let r = ((rgb >> 16) & 0xff) as f32;
    let g = ((rgb >> 8) & 0xff) as f32;
    let b = (rgb & 0xff) as f32;
    (0.299 * r + 0.587 * g + 0.114 * b) > 160.0
}

impl ThemeSpec {
    pub fn to_rhai_source(self) -> String {
        let mode = if self.dark { "dark" } else { "light" };
        let accent_hover = if self.dark {
            blend(self.accent, 0xffffff, 0.14)
        } else {
            blend(self.accent, 0x000000, 0.14)
        };
        let on_accent = if is_light_color(self.accent) {
            0x111318
        } else {
            0xffffff
        };
        let (danger, on_danger, warning, on_warning, success, on_success) = if self.dark {
            (0xf7768e, 0x111318, 0xe0af68, 0x111318, 0x9ece6a, 0x111318)
        } else {
            (0xdc3545, 0xffffff, 0xb76e00, 0xffffff, 0x1e7e34, 0xffffff)
        };
        let disabled = blend(self.muted, self.bg, 0.35);

        format!(
            r#"fn theme() {{
    #{{
        family: "{family}",
        name: "{variant}",
        mode: "{mode}",
        tokens: #{{
            colors: #{{
                surface: 0x{surface:08x},
                surface_raised: 0x{surface_raised:08x},
                surface_hover: 0x{surface_hover:08x},
                text_primary: 0x{text_primary:08x},
                text_muted: 0x{text_muted:08x},
                accent: 0x{accent:08x},
                accent_hover: 0x{accent_hover:08x},
                on_accent: 0x{on_accent:08x},
                danger: 0x{danger:08x},
                on_danger: 0x{on_danger:08x},
                warning: 0x{warning:08x},
                on_warning: 0x{on_warning:08x},
                success: 0x{success:08x},
                on_success: 0x{on_success:08x},
                border: 0x{border:08x},
                focus_ring: 0x{focus_ring:08x},
                selection: 0x{selection:08x},
                disabled: 0x{disabled:08x},
            }},
            spacing: #{{
                xxs: #{{ unit: "pixels", value: 2.0 }},
                xs: #{{ unit: "pixels", value: 4.0 }},
                sm: #{{ unit: "pixels", value: 8.0 }},
                md: #{{ unit: "pixels", value: 12.0 }},
                lg: #{{ unit: "pixels", value: 16.0 }},
            }},
            radii: #{{
                sm: #{{ unit: "pixels", value: 0.0 }},
                md: #{{ unit: "pixels", value: 0.0 }},
                lg: #{{ unit: "pixels", value: 0.0 }},
            }},
            typography: #{{
                roles: #{{
                    caption: #{{ size: #{{ unit: "pixels", value: 11.0 }}, line_height: #{{ unit: "pixels", value: 16.0 }}, weight: 400 }},
                    body_small: #{{ size: #{{ unit: "pixels", value: 12.0 }}, line_height: #{{ unit: "pixels", value: 16.0 }}, weight: 400 }},
                    body: #{{ size: #{{ unit: "pixels", value: 13.0 }}, line_height: #{{ unit: "pixels", value: 18.0 }}, weight: 400 }},
                    subtitle: #{{ size: #{{ unit: "pixels", value: 14.0 }}, line_height: #{{ unit: "pixels", value: 20.0 }}, weight: 400 }},
                    title: #{{ size: #{{ unit: "pixels", value: 16.0 }}, line_height: #{{ unit: "pixels", value: 22.0 }}, weight: 700 }},
                    heading: #{{ size: #{{ unit: "pixels", value: 18.0 }}, line_height: #{{ unit: "pixels", value: 24.0 }}, weight: 700 }},
                    display: #{{ size: #{{ unit: "pixels", value: 24.0 }}, line_height: #{{ unit: "pixels", value: 32.0 }}, weight: 700 }},
                    display_large: #{{ size: #{{ unit: "pixels", value: 28.0 }}, line_height: #{{ unit: "pixels", value: 36.0 }}, weight: 700 }},
                }},
            }},
        }},
    }}
}}"#,
            family = self.family,
            variant = self.variant,
            mode = mode,
            surface = rgba(self.bg),
            surface_raised = rgba(self.sidebar),
            surface_hover = rgba(self.soft),
            text_primary = rgba(self.ink),
            text_muted = rgba(self.muted),
            accent = rgba(self.accent),
            accent_hover = rgba(accent_hover),
            on_accent = rgba(on_accent),
            danger = rgba(danger),
            on_danger = rgba(on_danger),
            warning = rgba(warning),
            on_warning = rgba(on_warning),
            success = rgba(success),
            on_success = rgba(on_success),
            border = rgba(self.line),
            focus_ring = rgba(self.accent),
            selection = rgba(self.active),
            disabled = rgba(disabled),
        )
    }
}

pub fn primary_theme_source() -> String {
    THEMES
        .iter()
        .find(|t| t.id == DEFAULT_THEME_ID)
        .expect("default theme exists")
        .to_rhai_source()
}

pub fn extra_theme_sources() -> Vec<(String, String)> {
    THEMES
        .iter()
        .filter(|t| t.id != DEFAULT_THEME_ID)
        .map(|t| (format!("themes/{}.rhai", t.id), t.to_rhai_source()))
        .collect()
}

pub fn all_theme_sources() -> Vec<(String, String)> {
    THEMES
        .iter()
        .map(|t| (format!("themes/{}.rhai", t.id), t.to_rhai_source()))
        .collect()
}

#[derive(Serialize)]
struct CatalogEntry<'a> {
    id: &'a str,
    label: &'a str,
    family: &'a str,
    variant: &'a str,
    action: &'a str,
    dark: bool,
    system: bool,
    bg_rgba: u32,
    sidebar_rgba: u32,
    accent_rgba: u32,
    ink_rgba: u32,
}

pub fn catalog() -> serde_json::Value {
    let entries: Vec<CatalogEntry<'_>> = MENU_ITEMS
        .iter()
        .map(|item| {
            if item.id == SYSTEM_THEME_ID {
                let dark = THEMES.iter().find(|t| t.id == "dark").unwrap();
                let light = THEMES.iter().find(|t| t.id == "light").unwrap();
                CatalogEntry {
                    id: item.id,
                    label: item.label,
                    family: "Default",
                    variant: "",
                    action: item.action,
                    dark: false,
                    system: true,
                    bg_rgba: rgba(light.bg),
                    sidebar_rgba: rgba(dark.bg),
                    accent_rgba: rgba(light.accent),
                    ink_rgba: rgba(light.ink),
                }
            } else {
                let spec = THEMES.iter().find(|t| t.id == item.id).unwrap();
                CatalogEntry {
                    id: spec.id,
                    label: spec.label,
                    family: spec.family,
                    variant: spec.variant,
                    action: item.action,
                    dark: spec.dark,
                    system: false,
                    bg_rgba: rgba(spec.bg),
                    sidebar_rgba: rgba(spec.sidebar),
                    accent_rgba: rgba(spec.accent),
                    ink_rgba: rgba(spec.ink),
                }
            }
        })
        .collect();
    serde_json::to_value(entries).expect("serializable theme catalog")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn menu_items_match_catalog_and_have_unique_ids() {
        assert_eq!(MENU_ITEMS.len(), 21);
        assert_eq!(THEMES.len(), 20);
        let mut ids = std::collections::BTreeSet::new();
        let mut actions = std::collections::BTreeSet::new();
        for item in MENU_ITEMS {
            assert!(ids.insert(item.id));
            assert!(actions.insert(item.action));
            assert!(is_valid_id(item.id));
            assert_eq!(normalize_id(item.id), item.id);
            if item.id != SYSTEM_THEME_ID {
                assert!(
                    THEMES
                        .iter()
                        .any(|t| t.id == item.id && t.label == item.label)
                );
            }
        }
        assert_eq!(normalize_id("nonexistent"), DEFAULT_THEME_ID);
        assert_eq!(catalog().as_array().unwrap().len(), 21);
        assert_eq!(extra_theme_sources().len(), 19);
    }
}
