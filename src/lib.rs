//! Polished native GPU-rendered calculator built with Rust and Rune.

#![forbid(unsafe_code)]

pub mod app;
pub mod engine;
pub mod input;
pub mod state;
pub mod theme;
pub mod view;

pub use app::{WINDOW_SIZE, app_spec};
pub use engine::{
    AngleUnit, BinOp, CalcAction, CalcEngine, CalcError, CalcMode, Func, HistoryEntry,
};
pub use state::{AppState, SCENES};
pub use theme::{ThemeId, ThemePalette};
