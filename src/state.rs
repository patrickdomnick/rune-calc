//! Application UI state and named deterministic scenes for visual testing.

use rune::Tx;

use crate::engine::{AngleUnit, BinOp, CalcAction, CalcEngine, CalcMode, Func};
use crate::theme::ThemeId;

/// Duration (in seconds) that the `"Copied"` feedback badge remains visible.
pub const COPIED_FLASH_SECS: f64 = 1.5;

/// Top-level Rune application state.
#[derive(Debug, Clone, Default)]
pub struct AppState {
    pub engine: CalcEngine,
    pub theme: ThemeId,
    pub history_open: bool,
    pub copied_flash: bool,
    pub copied_until: Option<f64>,
    pub last_clock: f64,
}

impl AppState {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn apply(&mut self, action: CalcAction) {
        self.engine.apply(action);
    }

    pub fn toggle_history(&mut self) {
        self.history_open = !self.history_open;
    }

    pub fn cycle_theme(&mut self) {
        self.theme = self.theme.next();
    }

    pub fn copy_result(&mut self, tx: &mut Tx) {
        let value = self.engine.copyable_value();
        tx.copy(value);
        self.copied_flash = true;
        self.copied_until = Some(self.last_clock + COPIED_FLASH_SECS);
    }

    pub fn tick_copied_flash(&mut self, now: f64) -> bool {
        self.last_clock = now;
        if let Some(until) = self.copied_until
            && now >= until
        {
            self.copied_flash = false;
            self.copied_until = None;
            return true;
        }
        false
    }
}

/// Scene setup entry used by `--scene <name>` and visual regression tests.
pub type SceneEntry = (&'static str, fn(&mut AppState));

/// Named deterministic scenes used by `--scene <name>` and visual regression tests.
pub const SCENES: &[SceneEntry] = &[
    ("default", |_| {}),
    ("expression", scene_expression),
    ("scientific", scene_scientific),
    ("history", scene_history),
    ("light", scene_light),
    ("braun", scene_braun),
];

fn push_digits(s: &mut AppState, text: &str) {
    for ch in text.chars() {
        if let Some(d) = ch.to_digit(10) {
            s.apply(CalcAction::Digit(d as u8));
        } else if ch == '.' {
            s.apply(CalcAction::Decimal);
        }
    }
}

fn scene_expression(s: &mut AppState) {
    push_digits(s, "1248");
    s.apply(CalcAction::Op(BinOp::Mul));
    push_digits(s, "3.5");
}

fn scene_scientific(s: &mut AppState) {
    s.apply(CalcAction::SetMode(CalcMode::Scientific));
    if s.engine.angle_unit() != AngleUnit::Deg {
        s.apply(CalcAction::ToggleAngleUnit);
    }
    push_digits(s, "42");
    s.apply(CalcAction::MemoryAdd);
    s.apply(CalcAction::Clear);
    s.apply(CalcAction::Func(Func::Sin));
    push_digits(s, "30");
    s.apply(CalcAction::RParen);
    s.apply(CalcAction::Op(BinOp::Add));
    s.apply(CalcAction::ConstantPi);
    s.apply(CalcAction::Evaluate);
}

fn scene_history(s: &mut AppState) {
    s.engine.seed_history("(45 + 15) \u{00F7} 4", 15.0);
    s.engine.seed_history("2^10", 1024.0);
    s.engine.seed_history("\u{221A}(144) + 8", 20.0);
    s.engine.seed_history("128 \u{00D7} 64", 8192.0);
    s.history_open = true;
}

fn scene_light(s: &mut AppState) {
    s.theme = ThemeId::Porcelain;
    push_digits(s, "100000");
    s.apply(CalcAction::Op(BinOp::Sub));
    push_digits(s, "1234.57");
    s.apply(CalcAction::Evaluate);
}

fn scene_braun(s: &mut AppState) {
    s.theme = ThemeId::Braun;
    s.apply(CalcAction::SetMode(CalcMode::Scientific));
    s.apply(CalcAction::Func(Func::Cos));
    push_digits(s, "60");
    s.apply(CalcAction::RParen);
    s.apply(CalcAction::Op(BinOp::Mul));
    push_digits(s, "100");
    s.apply(CalcAction::Evaluate);
}
