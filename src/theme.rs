//! Curated perceptual OKLCH color themes for `rune-calc`.

use rune::{Color, oklch, oklcha};

/// Available visual themes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ThemeId {
    #[default]
    Obsidian,
    Porcelain,
    Braun,
}

impl ThemeId {
    pub fn label(self) -> &'static str {
        match self {
            Self::Obsidian => "Obsidian",
            Self::Porcelain => "Porcelain",
            Self::Braun => "Braun",
        }
    }

    #[must_use]
    pub fn next(self) -> Self {
        match self {
            Self::Obsidian => Self::Porcelain,
            Self::Porcelain => Self::Braun,
            Self::Braun => Self::Obsidian,
        }
    }
}

/// Complete color token set for a single theme.
#[derive(Debug, Clone, Copy)]
pub struct ThemePalette {
    pub bg_top: Color,
    pub bg_bottom: Color,
    pub bezel_top: Color,
    pub bezel_bottom: Color,
    pub bezel_border_top: Color,
    pub bezel_border_bottom: Color,
    pub bezel_shadow: Color,
    pub text_primary: Color,
    pub text_secondary: Color,
    pub text_muted: Color,
    pub text_preview: Color,
    pub key_digit_top: Color,
    pub key_digit_bottom: Color,
    pub key_digit_fg: Color,
    pub key_fn_top: Color,
    pub key_fn_bottom: Color,
    pub key_fn_fg: Color,
    pub key_sci_top: Color,
    pub key_sci_bottom: Color,
    pub key_sci_fg: Color,
    pub key_op_top: Color,
    pub key_op_bottom: Color,
    pub key_op_fg: Color,
    pub key_eq_top: Color,
    pub key_eq_bottom: Color,
    pub key_eq_fg: Color,
    pub key_border_top: Color,
    pub key_border_bottom: Color,
    pub key_shadow: Color,
    pub pill_bg: Color,
    pub pill_active_bg: Color,
    pub pill_fg: Color,
    pub pill_active_fg: Color,
    pub accent: Color,
    pub accent_soft: Color,
    pub error_fg: Color,
    pub panel_bg: Color,
    pub panel_border: Color,
    pub divider: Color,
}

impl ThemePalette {
    pub fn for_theme(theme: ThemeId) -> Self {
        match theme {
            ThemeId::Obsidian => Self::obsidian(),
            ThemeId::Porcelain => Self::porcelain(),
            ThemeId::Braun => Self::braun(),
        }
    }

    fn obsidian() -> Self {
        Self {
            bg_top: oklch(0.16, 0.012, 260.0),
            bg_bottom: oklch(0.12, 0.010, 260.0),
            bezel_top: oklch(0.20, 0.014, 260.0),
            bezel_bottom: oklch(0.15, 0.012, 260.0),
            bezel_border_top: oklcha(0.45, 0.015, 260.0, 0.35),
            bezel_border_bottom: oklcha(0.10, 0.01, 260.0, 0.65),
            bezel_shadow: oklcha(0.0, 0.0, 0.0, 0.45),
            text_primary: oklch(0.97, 0.005, 250.0),
            text_secondary: oklch(0.72, 0.012, 255.0),
            text_muted: oklch(0.56, 0.012, 255.0),
            text_preview: oklch(0.76, 0.12, 58.0),
            key_digit_top: oklch(0.27, 0.012, 260.0),
            key_digit_bottom: oklch(0.22, 0.012, 260.0),
            key_digit_fg: oklch(0.96, 0.004, 250.0),
            key_fn_top: oklch(0.36, 0.014, 260.0),
            key_fn_bottom: oklch(0.30, 0.014, 260.0),
            key_fn_fg: oklch(0.94, 0.008, 255.0),
            key_sci_top: oklch(0.23, 0.016, 262.0),
            key_sci_bottom: oklch(0.18, 0.015, 262.0),
            key_sci_fg: oklch(0.84, 0.025, 255.0),
            key_op_top: oklch(0.72, 0.16, 56.0),
            key_op_bottom: oklch(0.62, 0.16, 48.0),
            key_op_fg: oklch(0.99, 0.005, 70.0),
            key_eq_top: oklch(0.70, 0.19, 44.0),
            key_eq_bottom: oklch(0.58, 0.20, 34.0),
            key_eq_fg: oklch(0.99, 0.004, 70.0),
            key_border_top: oklcha(1.0, 0.0, 0.0, 0.14),
            key_border_bottom: oklcha(0.0, 0.0, 0.0, 0.35),
            key_shadow: oklcha(0.0, 0.0, 0.0, 0.36),
            pill_bg: oklch(0.21, 0.012, 260.0),
            pill_active_bg: oklch(0.33, 0.018, 260.0),
            pill_fg: oklch(0.72, 0.012, 255.0),
            pill_active_fg: oklch(0.97, 0.005, 250.0),
            accent: oklch(0.74, 0.16, 58.0),
            accent_soft: oklcha(0.74, 0.16, 58.0, 0.22),
            error_fg: oklch(0.72, 0.18, 25.0),
            panel_bg: oklch(0.18, 0.012, 260.0),
            panel_border: oklcha(1.0, 0.0, 0.0, 0.12),
            divider: oklcha(1.0, 0.0, 0.0, 0.08),
        }
    }

    fn porcelain() -> Self {
        Self {
            bg_top: oklch(0.97, 0.005, 250.0),
            bg_bottom: oklch(0.93, 0.008, 250.0),
            bezel_top: oklch(0.995, 0.002, 250.0),
            bezel_bottom: oklch(0.955, 0.006, 250.0),
            bezel_border_top: oklcha(1.0, 0.0, 0.0, 0.90),
            bezel_border_bottom: oklcha(0.55, 0.02, 250.0, 0.22),
            bezel_shadow: oklcha(0.20, 0.03, 255.0, 0.10),
            text_primary: oklch(0.18, 0.015, 260.0),
            text_secondary: oklch(0.45, 0.015, 260.0),
            text_muted: oklch(0.58, 0.014, 260.0),
            text_preview: oklch(0.50, 0.16, 258.0),
            key_digit_top: oklch(0.995, 0.002, 250.0),
            key_digit_bottom: oklch(0.96, 0.005, 250.0),
            key_digit_fg: oklch(0.19, 0.015, 260.0),
            key_fn_top: oklch(0.91, 0.010, 255.0),
            key_fn_bottom: oklch(0.86, 0.012, 255.0),
            key_fn_fg: oklch(0.24, 0.02, 260.0),
            key_sci_top: oklch(0.94, 0.010, 255.0),
            key_sci_bottom: oklch(0.895, 0.012, 255.0),
            key_sci_fg: oklch(0.32, 0.03, 260.0),
            key_op_top: oklch(0.57, 0.19, 258.0),
            key_op_bottom: oklch(0.49, 0.19, 258.0),
            key_op_fg: oklch(0.99, 0.002, 250.0),
            key_eq_top: oklch(0.53, 0.21, 264.0),
            key_eq_bottom: oklch(0.44, 0.21, 264.0),
            key_eq_fg: oklch(0.99, 0.002, 250.0),
            key_border_top: oklcha(1.0, 0.0, 0.0, 0.90),
            key_border_bottom: oklcha(0.20, 0.02, 255.0, 0.12),
            key_shadow: oklcha(0.20, 0.03, 255.0, 0.12),
            pill_bg: oklch(0.90, 0.010, 255.0),
            pill_active_bg: oklch(0.995, 0.002, 250.0),
            pill_fg: oklch(0.44, 0.016, 260.0),
            pill_active_fg: oklch(0.18, 0.02, 260.0),
            accent: oklch(0.53, 0.20, 260.0),
            accent_soft: oklcha(0.53, 0.20, 260.0, 0.16),
            error_fg: oklch(0.55, 0.20, 25.0),
            panel_bg: oklch(0.985, 0.004, 250.0),
            panel_border: oklcha(0.20, 0.02, 255.0, 0.12),
            divider: oklcha(0.20, 0.02, 255.0, 0.08),
        }
    }

    /// Industrial Dieter Rams Braun ET66 homage.
    fn braun() -> Self {
        Self {
            bg_top: oklch(0.23, 0.006, 95.0),
            bg_bottom: oklch(0.18, 0.005, 95.0),
            bezel_top: oklch(0.29, 0.038, 128.0),
            bezel_bottom: oklch(0.24, 0.034, 128.0),
            bezel_border_top: oklcha(0.10, 0.01, 100.0, 0.80),
            bezel_border_bottom: oklcha(0.50, 0.02, 120.0, 0.28),
            bezel_shadow: oklcha(0.0, 0.0, 0.0, 0.42),
            text_primary: oklch(0.91, 0.055, 118.0),
            text_secondary: oklch(0.76, 0.045, 118.0),
            text_muted: oklch(0.62, 0.035, 118.0),
            text_preview: oklch(0.78, 0.14, 52.0),
            key_digit_top: oklch(0.32, 0.006, 95.0),
            key_digit_bottom: oklch(0.26, 0.006, 95.0),
            key_digit_fg: oklch(0.94, 0.008, 95.0),
            key_fn_top: oklch(0.46, 0.008, 95.0),
            key_fn_bottom: oklch(0.39, 0.008, 95.0),
            key_fn_fg: oklch(0.96, 0.005, 95.0),
            key_sci_top: oklch(0.28, 0.008, 95.0),
            key_sci_bottom: oklch(0.23, 0.008, 95.0),
            key_sci_fg: oklch(0.84, 0.015, 95.0),
            key_op_top: oklch(0.60, 0.075, 82.0),
            key_op_bottom: oklch(0.52, 0.072, 78.0),
            key_op_fg: oklch(0.98, 0.005, 95.0),
            key_eq_top: oklch(0.65, 0.20, 38.0),
            key_eq_bottom: oklch(0.55, 0.20, 34.0),
            key_eq_fg: oklch(0.99, 0.005, 70.0),
            key_border_top: oklcha(1.0, 0.0, 0.0, 0.15),
            key_border_bottom: oklcha(0.0, 0.0, 0.0, 0.40),
            key_shadow: oklcha(0.0, 0.0, 0.0, 0.38),
            pill_bg: oklch(0.27, 0.006, 95.0),
            pill_active_bg: oklch(0.38, 0.010, 95.0),
            pill_fg: oklch(0.76, 0.010, 95.0),
            pill_active_fg: oklch(0.96, 0.008, 95.0),
            accent: oklch(0.66, 0.19, 40.0),
            accent_soft: oklcha(0.66, 0.19, 40.0, 0.22),
            error_fg: oklch(0.76, 0.18, 28.0),
            panel_bg: oklch(0.21, 0.006, 95.0),
            panel_border: oklcha(1.0, 0.0, 0.0, 0.12),
            divider: oklcha(1.0, 0.0, 0.0, 0.08),
        }
    }
}
