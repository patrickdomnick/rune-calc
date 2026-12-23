//! Keyboard shortcut mapping and frame polling hooks.

use rune::{Key, KeyEvent, Tx};

use crate::engine::{BinOp, CalcAction};
use crate::state::AppState;

/// Handles global keyboard input for calculator operations and UI shortcuts.
pub fn handle_key(s: &mut AppState, event: &KeyEvent, tx: &mut Tx) -> bool {
    match &event.key {
        Key::Command('c') => {
            s.copy_result(tx);
            true
        }
        Key::Command('z') => {
            if event.mods.shift {
                s.apply(CalcAction::Redo);
            } else {
                s.apply(CalcAction::Undo);
            }
            true
        }
        Key::Enter => {
            s.apply(CalcAction::Evaluate);
            true
        }
        Key::Backspace => {
            s.apply(CalcAction::Backspace);
            true
        }
        Key::Escape | Key::Delete => {
            s.apply(CalcAction::Clear);
            true
        }
        Key::Text(t) => handle_text_key(s, t),
        _ => false,
    }
}

fn handle_text_key(s: &mut AppState, t: &str) -> bool {
    if t.len() != 1 {
        return false;
    }
    let Some(ch) = t.chars().next() else {
        return false;
    };
    match ch {
        '0'..='9' => ch.to_digit(10).is_some_and(|d| {
            s.apply(CalcAction::Digit(d as u8));
            true
        }),
        '.' | ',' => {
            s.apply(CalcAction::Decimal);
            true
        }
        '+' => {
            s.apply(CalcAction::Op(BinOp::Add));
            true
        }
        '-' => {
            s.apply(CalcAction::Op(BinOp::Sub));
            true
        }
        '*' | 'x' | 'X' => {
            s.apply(CalcAction::Op(BinOp::Mul));
            true
        }
        '/' => {
            s.apply(CalcAction::Op(BinOp::Div));
            true
        }
        '^' => {
            s.apply(CalcAction::Op(BinOp::Pow));
            true
        }
        '(' => {
            s.apply(CalcAction::LParen);
            true
        }
        ')' => {
            s.apply(CalcAction::RParen);
            true
        }
        '%' => {
            s.apply(CalcAction::Percent);
            true
        }
        '!' => {
            s.apply(CalcAction::Factorial);
            true
        }
        '=' => {
            s.apply(CalcAction::Evaluate);
            true
        }
        's' | 'S' => {
            s.apply(CalcAction::ToggleMode);
            true
        }
        'h' | 'H' => {
            s.toggle_history();
            true
        }
        't' | 'T' => {
            s.cycle_theme();
            true
        }
        'd' | 'D' => {
            s.apply(CalcAction::ToggleAngleUnit);
            true
        }
        'p' | 'P' => {
            s.apply(CalcAction::ConstantPi);
            true
        }
        _ => false,
    }
}

/// Clears transient clipboard feedback once its timer expires.
/// Returns `true` only when visible state changes (zero work at rest).
pub fn handle_poll(s: &mut AppState, now: f64, _tx: &mut Tx) -> bool {
    s.tick_copied_flash(now)
}
