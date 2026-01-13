use il2cpp_resolver::StaticCell;
use unity_libs::core_module::Color;

#[derive(Clone, Copy)]
pub struct Theme {
    pub background: Color,
    pub toolbar: Color,
    pub panel: Color,
    pub panel_alt: Color,
    pub border: Color,
    pub tab_active: Color,
    pub tab_inactive: Color,
    pub tab_hover: Color,
    pub text: Color,
    pub text_dim: Color,
    pub accent: Color,
    pub drop_highlight: Color,
    pub font_size: i32
}

impl Default for Theme {
    fn default() -> Self {
        Self {
            background: Color {
                r: 0.22,
                g: 0.22,
                b: 0.22,
                a: 1.0
            },
            toolbar: Color {
                r: 0.16,
                g: 0.16,
                b: 0.16,
                a: 1.0
            },
            panel: Color {
                r: 0.25,
                g: 0.25,
                b: 0.25,
                a: 1.0
            },
            panel_alt: Color {
                r: 0.20,
                g: 0.20,
                b: 0.20,
                a: 1.0
            },
            border: Color {
                r: 0.14,
                g: 0.14,
                b: 0.14,
                a: 1.0
            },
            tab_active: Color {
                r: 0.25,
                g: 0.25,
                b: 0.25,
                a: 1.0
            },
            tab_inactive: Color {
                r: 0.18,
                g: 0.18,
                b: 0.18,
                a: 1.0
            },
            tab_hover: Color {
                r: 0.28,
                g: 0.28,
                b: 0.28,
                a: 1.0
            },
            text: Color {
                r: 0.90,
                g: 0.90,
                b: 0.90,
                a: 1.0
            },
            text_dim: Color {
                r: 0.60,
                g: 0.60,
                b: 0.60,
                a: 1.0
            },
            accent: Color {
                r: 0.24,
                g: 0.49,
                b: 0.91,
                a: 1.0
            },
            drop_highlight: Color {
                r: 0.24,
                g: 0.49,
                b: 0.91,
                a: 0.3
            },
            font_size: 13
        }
    }
}

static THEME: StaticCell<Theme> = StaticCell::new();

pub fn theme() -> Theme { THEME.with(|t| t.copied().unwrap_or_default()) }

pub fn set_theme(theme: Theme) { THEME.set(theme); }
