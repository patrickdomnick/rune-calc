//! Tactile, GPU-rendered Rune view for `rune-calc`.

use std::f32::consts::PI;

use rune::{Color, Cx, El, ScrollSpec, Spring, TextStyle, Tx, col, el, row, spacer, text};

use crate::engine::{BinOp, CalcAction, CalcMode, Func};
use crate::state::AppState;
use crate::theme::ThemePalette;

const KEY_SPRING: Spring = Spring::new(0.20, 0.10);
const PANEL_SPRING: Spring = Spring::new(0.28, 0.06);

#[derive(Clone, Copy)]
enum KeyTone {
    Digit,
    Fn,
    Sci,
    Op { active: bool },
    Equals,
}

/// Renders the entire calculator interface.
pub fn view(s: &AppState, _: &mut Cx<AppState>) -> El {
    let p = ThemePalette::for_theme(s.theme);
    let sci = s.engine.is_scientific();

    col()
        .key("calc-root")
        .w_full()
        .h_full()
        .min_h(0.0)
        .padding(16.0)
        .gap(12.0)
        .linear_gradient(PI, [(0.0, p.bg_top), (1.0, p.bg_bottom)])
        .child(header_bar(s, &p))
        .child(display_bezel(s, &p))
        .children(s.history_open.then(|| history_panel(s, &p)))
        .child(memory_strip(s, &p))
        .children(sci.then(|| sci_utility_strip(&p)))
        .child(keypad(s, &p))
}

fn header_bar(s: &AppState, p: &ThemePalette) -> El {
    let mode = s.engine.mode();
    let hist_count = s.engine.history().len();
    let hist_label = if hist_count > 0 {
        format!("History ({hist_count})")
    } else {
        "History".to_owned()
    };

    let mode_switch = row()
        .key("mode-switch")
        .padding(3.0)
        .gap(2.0)
        .radius(10.0)
        .continuous_corners()
        .fill(p.pill_bg)
        .border(1.0, p.panel_border)
        .child(mode_pill(
            "mode-standard",
            "Standard",
            mode == CalcMode::Standard,
            CalcMode::Standard,
            p,
        ))
        .child(mode_pill(
            "mode-scientific",
            "Scientific",
            mode == CalcMode::Scientific,
            CalcMode::Scientific,
            p,
        ));

    let theme_btn = row()
        .key("btn-theme")
        .role("button")
        .label(format!("Theme: {}", s.theme.label()))
        .focusable(true)
        .hit()
        .h(30.0)
        .px(10.0)
        .center()
        .gap(6.0)
        .radius(9.0)
        .continuous_corners()
        .fill(p.pill_bg)
        .border(1.0, p.panel_border)
        .hover_brightness(1.10)
        .press_scale(0.96)
        .focus_ring(2.0, 2.0, p.accent)
        .motion(KEY_SPRING)
        .on_press(AppState::cycle_theme)
        .child(el().size(8.0, 8.0).radius(4.0).fill(p.accent))
        .child(
            text(s.theme.label())
                .font(TextStyle::new(12.0, 580.0))
                .color(p.pill_active_fg),
        );

    let history_btn = row()
        .key("btn-history")
        .role("button")
        .label(if s.history_open {
            "Hide history"
        } else {
            "Show history"
        })
        .focusable(true)
        .hit()
        .h(30.0)
        .px(10.0)
        .center()
        .radius(9.0)
        .continuous_corners()
        .fill(if s.history_open {
            p.accent_soft
        } else {
            p.pill_bg
        })
        .border(
            1.0,
            if s.history_open {
                p.accent
            } else {
                p.panel_border
            },
        )
        .hover_brightness(1.10)
        .press_scale(0.96)
        .focus_ring(2.0, 2.0, p.accent)
        .motion(KEY_SPRING)
        .on_press(AppState::toggle_history)
        .child(
            text(hist_label)
                .font(TextStyle::new(12.0, 580.0))
                .color(if s.history_open {
                    p.accent
                } else {
                    p.pill_active_fg
                }),
        );

    row()
        .key("header-bar")
        .w_full()
        .h(34.0)
        .center_y()
        .gap(8.0)
        .child(mode_switch)
        .child(spacer())
        .child(theme_btn)
        .child(history_btn)
}

fn mode_pill(key: &str, title: &str, active: bool, target: CalcMode, p: &ThemePalette) -> El {
    row()
        .key(key)
        .role("button")
        .label(format!("{title} mode"))
        .a11y_selected(active)
        .focusable(true)
        .hit()
        .h(24.0)
        .px(10.0)
        .center()
        .radius(7.0)
        .continuous_corners()
        .fill(if active {
            p.pill_active_bg
        } else {
            Color::TRANSPARENT
        })
        .hover_brightness(1.08)
        .press_scale(0.96)
        .focus_ring(2.0, 1.0, p.accent)
        .motion(KEY_SPRING)
        .on_press(move |s: &mut AppState| s.apply(CalcAction::SetMode(target)))
        .child(
            text(title)
                .font(TextStyle::new(11.5, if active { 640.0 } else { 520.0 }))
                .color(if active { p.pill_active_fg } else { p.pill_fg }),
        )
}

fn display_bezel(s: &AppState, p: &ThemePalette) -> El {
    let val = s.engine.display_value();
    let expr = s.engine.display_expression();
    let preview = s.engine.live_preview();
    let is_error = s.engine.error().is_some();
    let len = val.chars().count();

    let display_size = if is_error {
        26.0
    } else if len <= 9 {
        48.0
    } else if len <= 13 {
        38.0
    } else if len <= 18 {
        30.0
    } else {
        24.0
    };

    let status_row = row()
        .key("display-status")
        .w_full()
        .h(24.0)
        .center_y()
        .gap(6.0)
        .children(s.engine.is_scientific().then(|| {
            row()
                .key("btn-angle-unit")
                .role("button")
                .label(format!(
                    "Angle unit: {}, click to toggle",
                    s.engine.angle_unit().label()
                ))
                .focusable(true)
                .hit()
                .h(22.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .continuous_corners()
                .fill(p.accent_soft)
                .border(1.0, p.accent)
                .hover_brightness(1.12)
                .press_scale(0.95)
                .focus_ring(2.0, 1.0, p.accent)
                .motion(KEY_SPRING)
                .on_press(|s: &mut AppState| s.apply(CalcAction::ToggleAngleUnit))
                .child(
                    text(s.engine.angle_unit().label())
                        .font(TextStyle::new(10.5, 700.0).mono())
                        .color(p.accent),
                )
        }))
        .children(s.engine.has_memory().then(|| {
            row()
                .key("badge-memory")
                .role("status")
                .label("Memory stored")
                .h(22.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .continuous_corners()
                .fill(p.pill_active_bg)
                .child(
                    text("M")
                        .font(TextStyle::new(10.5, 700.0).mono())
                        .color(p.text_primary),
                )
        }))
        .child(spacer())
        .children(s.copied_flash.then(|| {
            row()
                .key("badge-copied")
                .role("status")
                .label("Copied to clipboard")
                .h(22.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .continuous_corners()
                .fill(p.accent_soft)
                .child(
                    text("Copied")
                        .font(TextStyle::new(10.5, 650.0))
                        .color(p.accent),
                )
        }))
        .child(
            row()
                .key("btn-copy")
                .role("button")
                .label("Copy result")
                .focusable(true)
                .hit()
                .h(22.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .continuous_corners()
                .fill(p.pill_bg)
                .border(1.0, p.panel_border)
                .hover_brightness(1.12)
                .press_scale(0.95)
                .focus_ring(2.0, 1.0, p.accent)
                .motion(KEY_SPRING)
                .on_press(|s: &mut AppState, tx: &mut Tx| s.copy_result(tx))
                .child(
                    text("Copy")
                        .font(TextStyle::new(10.5, 600.0))
                        .color(p.pill_active_fg),
                ),
        );

    let expr_row = row().w_full().h(20.0).center_y().justify_end().child(
        text(if expr.is_empty() { " " } else { expr })
            .key("display-expression")
            .truncate_head()
            .font(TextStyle::new(14.0, 500.0).mono().features("'tnum' 1"))
            .color(p.text_secondary),
    );

    let value_row = row()
        .w_full()
        .h(58.0)
        .center_y()
        .justify_end()
        .instant_changes()
        .child(
            text(val.clone())
                .key("display-value")
                .role("status")
                .label("Result")
                .a11y_value(val)
                .truncate_head()
                .font(
                    TextStyle::new(display_size, 650.0)
                        .mono()
                        .features("'tnum' 1"),
                )
                .color(if is_error { p.error_fg } else { p.text_primary }),
        );

    let preview_row = row().w_full().h(22.0).center_y().justify_end().child(
        text(preview.unwrap_or_else(|| " ".to_owned()))
            .key("display-preview")
            .truncate_head()
            .font(TextStyle::new(15.0, 580.0).mono().features("'tnum' 1"))
            .color(p.text_preview),
    );

    col()
        .key("display-bezel")
        .w_full()
        .h(152.0)
        .px(16.0)
        .py(12.0)
        .gap(2.0)
        .radius(18.0)
        .continuous_corners()
        .linear_gradient(PI, [(0.0, p.bezel_top), (1.0, p.bezel_bottom)])
        .border_gradient(1.0, p.bezel_border_top, p.bezel_border_bottom)
        .shadow(6.0, 18.0, p.bezel_shadow)
        .child(status_row)
        .child(expr_row)
        .child(value_row)
        .child(preview_row)
}

fn history_panel(s: &AppState, p: &ThemePalette) -> El {
    let entries = s.engine.history();

    let header = row()
        .w_full()
        .h(20.0)
        .center_y()
        .child(
            text("History Tape")
                .font(TextStyle::new(11.5, 650.0))
                .color(p.text_secondary),
        )
        .child(spacer())
        .children((!entries.is_empty()).then(|| {
            row()
                .key("btn-history-clear")
                .role("button")
                .label("Clear history")
                .focusable(true)
                .hit()
                .h(20.0)
                .px(8.0)
                .center()
                .radius(6.0)
                .fill(p.pill_bg)
                .hover_brightness(1.12)
                .press_scale(0.95)
                .on_press(|s: &mut AppState| s.apply(CalcAction::ClearHistory))
                .child(
                    text("Clear")
                        .font(TextStyle::new(10.5, 600.0))
                        .color(p.text_secondary),
                )
        }));

    let body = if entries.is_empty() {
        row().w_full().h(52.0).center().child(
            text("No calculations yet")
                .font(TextStyle::new(12.0, 480.0))
                .color(p.text_muted),
        )
    } else {
        col()
            .w_full()
            .h(124.0)
            .min_h(0.0)
            .gap(4.0)
            .scroll(ScrollSpec {
                stick_bottom: false,
            })
            .children(entries.iter().enumerate().map(|(i, entry)| {
                row()
                    .key(format!("history-row-{i}"))
                    .role("button")
                    .label(format!(
                        "Recall {} equals {}",
                        entry.expression, entry.result_display
                    ))
                    .focusable(true)
                    .hit()
                    .w_full()
                    .h(28.0)
                    .px(10.0)
                    .center_y()
                    .gap(8.0)
                    .radius(7.0)
                    .fill(p.pill_bg)
                    .hover_brightness(1.10)
                    .press_scale(0.98)
                    .on_press(move |s: &mut AppState| s.apply(CalcAction::RecallHistory(i)))
                    .child(
                        text(entry.expression.clone())
                            .shrink()
                            .truncate_head()
                            .font(TextStyle::new(11.5, 480.0).mono())
                            .color(p.text_secondary),
                    )
                    .child(spacer())
                    .child(
                        text(format!("= {}", entry.result_display))
                            .font(TextStyle::new(12.0, 650.0).mono().features("'tnum' 1"))
                            .color(p.text_primary),
                    )
            }))
    };

    col()
        .key("history-panel")
        .w_full()
        .min_h(0.0)
        .padding(8.0)
        .gap(4.0)
        .radius(14.0)
        .continuous_corners()
        .fill(p.panel_bg)
        .border(1.0, p.panel_border)
        .clip_rounded(14.0)
        .motion(PANEL_SPRING)
        .child(header)
        .child(body)
}

fn memory_strip(s: &AppState, p: &ThemePalette) -> El {
    let has_mem = s.engine.has_memory();
    row()
        .key("memory-strip")
        .w_full()
        .h(30.0)
        .gap(8.0)
        .child(mini_pill(
            "btn-mc",
            "MC",
            "Memory clear",
            has_mem,
            CalcAction::MemoryClear,
            p,
        ))
        .child(mini_pill(
            "btn-mr",
            "MR",
            "Memory recall",
            has_mem,
            CalcAction::MemoryRecall,
            p,
        ))
        .child(mini_pill(
            "btn-mplus",
            "M+",
            "Memory add",
            true,
            CalcAction::MemoryAdd,
            p,
        ))
        .child(mini_pill(
            "btn-mminus",
            "M\u{2212}",
            "Memory subtract",
            true,
            CalcAction::MemorySub,
            p,
        ))
        .child(mini_pill(
            "btn-undo",
            "Undo",
            "Undo last action",
            s.engine.can_undo(),
            CalcAction::Undo,
            p,
        ))
}

fn sci_utility_strip(p: &ThemePalette) -> El {
    row()
        .key("sci-strip")
        .w_full()
        .h(32.0)
        .gap(8.0)
        .child(mini_pill(
            "btn-sq",
            "x\u{00B2}",
            "Square",
            true,
            CalcAction::Square,
            p,
        ))
        .child(mini_pill(
            "btn-inv",
            "1/x",
            "Reciprocal",
            true,
            CalcAction::Reciprocal,
            p,
        ))
        .child(mini_pill(
            "btn-fact",
            "n!",
            "Factorial",
            true,
            CalcAction::Factorial,
            p,
        ))
        .child(mini_pill(
            "btn-e",
            "e",
            "Euler constant",
            true,
            CalcAction::ConstantE,
            p,
        ))
        .child(mini_pill(
            "btn-exp",
            "e\u{02E3}",
            "Exponential",
            true,
            CalcAction::Func(Func::Exp),
            p,
        ))
        .child(mini_pill(
            "btn-abs",
            "|x|",
            "Absolute value",
            true,
            CalcAction::Func(Func::Abs),
            p,
        ))
}

fn mini_pill(
    key: &str,
    label: &str,
    a11y_label: &str,
    enabled: bool,
    action: CalcAction,
    p: &ThemePalette,
) -> El {
    row()
        .key(key)
        .role("button")
        .label(a11y_label)
        .focusable(true)
        .hit()
        .grow(1.0)
        .h_full()
        .center()
        .radius(8.0)
        .continuous_corners()
        .fill(p.pill_bg)
        .border(1.0, p.panel_border)
        .opacity(if enabled { 1.0 } else { 0.45 })
        .hover_brightness(1.10)
        .press_scale(0.95)
        .focus_ring(2.0, 1.0, p.accent)
        .motion(KEY_SPRING)
        .on_press(move |s: &mut AppState| s.apply(action))
        .child(
            text(label)
                .font(TextStyle::new(12.0, 600.0).mono())
                .color(if enabled { p.pill_active_fg } else { p.pill_fg }),
        )
}

fn keypad(s: &AppState, p: &ThemePalette) -> El {
    let sci = s.engine.is_scientific();
    let pending = s.engine.pending_operator();
    let clear_text = s.engine.clear_label();
    let clear_action = if clear_text == "AC" {
        CalcAction::AllClear
    } else {
        CalcAction::Clear
    };

    let row0 = row()
        .w_full()
        .grow(1.0)
        .gap(8.0)
        .children(sci.then(|| {
            calc_key(
                "btn-sin",
                "sin",
                "Sine",
                KeyTone::Sci,
                CalcAction::Func(Func::Sin),
                p,
            )
        }))
        .children(sci.then(|| {
            calc_key(
                "btn-lparen",
                "(",
                "Open parenthesis",
                KeyTone::Sci,
                CalcAction::LParen,
                p,
            )
        }))
        .child(calc_key(
            "btn-clear",
            clear_text,
            if clear_text == "AC" {
                "All clear"
            } else {
                "Clear entry"
            },
            KeyTone::Fn,
            clear_action,
            p,
        ))
        .child(calc_key(
            "btn-negate",
            "\u{00B1}",
            "Toggle sign",
            KeyTone::Fn,
            CalcAction::Negate,
            p,
        ))
        .child(calc_key(
            "btn-percent",
            "%",
            "Percent",
            KeyTone::Fn,
            CalcAction::Percent,
            p,
        ))
        .child(calc_key(
            "btn-div",
            "\u{00F7}",
            "Divide",
            KeyTone::Op {
                active: pending == Some(BinOp::Div),
            },
            CalcAction::Op(BinOp::Div),
            p,
        ));

    let row1 = row()
        .w_full()
        .grow(1.0)
        .gap(8.0)
        .children(sci.then(|| {
            calc_key(
                "btn-cos",
                "cos",
                "Cosine",
                KeyTone::Sci,
                CalcAction::Func(Func::Cos),
                p,
            )
        }))
        .children(sci.then(|| {
            calc_key(
                "btn-rparen",
                ")",
                "Close parenthesis",
                KeyTone::Sci,
                CalcAction::RParen,
                p,
            )
        }))
        .child(digit_key("btn-7", 7, p))
        .child(digit_key("btn-8", 8, p))
        .child(digit_key("btn-9", 9, p))
        .child(calc_key(
            "btn-mul",
            "\u{00D7}",
            "Multiply",
            KeyTone::Op {
                active: pending == Some(BinOp::Mul),
            },
            CalcAction::Op(BinOp::Mul),
            p,
        ));

    let row2 = row()
        .w_full()
        .grow(1.0)
        .gap(8.0)
        .children(sci.then(|| {
            calc_key(
                "btn-tan",
                "tan",
                "Tangent",
                KeyTone::Sci,
                CalcAction::Func(Func::Tan),
                p,
            )
        }))
        .children(sci.then(|| {
            calc_key(
                "btn-pow",
                "x\u{02B8}",
                "Power",
                KeyTone::Sci,
                CalcAction::Op(BinOp::Pow),
                p,
            )
        }))
        .child(digit_key("btn-4", 4, p))
        .child(digit_key("btn-5", 5, p))
        .child(digit_key("btn-6", 6, p))
        .child(calc_key(
            "btn-sub",
            "\u{2212}",
            "Subtract",
            KeyTone::Op {
                active: pending == Some(BinOp::Sub),
            },
            CalcAction::Op(BinOp::Sub),
            p,
        ));

    let row3 = row()
        .w_full()
        .grow(1.0)
        .gap(8.0)
        .children(sci.then(|| {
            calc_key(
                "btn-ln",
                "ln",
                "Natural logarithm",
                KeyTone::Sci,
                CalcAction::Func(Func::Ln),
                p,
            )
        }))
        .children(sci.then(|| {
            calc_key(
                "btn-sqrt",
                "\u{221A}",
                "Square root",
                KeyTone::Sci,
                CalcAction::Func(Func::Sqrt),
                p,
            )
        }))
        .child(digit_key("btn-1", 1, p))
        .child(digit_key("btn-2", 2, p))
        .child(digit_key("btn-3", 3, p))
        .child(calc_key(
            "btn-add",
            "+",
            "Add",
            KeyTone::Op {
                active: pending == Some(BinOp::Add),
            },
            CalcAction::Op(BinOp::Add),
            p,
        ));

    let row4 = row()
        .w_full()
        .grow(1.0)
        .gap(8.0)
        .children(sci.then(|| {
            calc_key(
                "btn-log",
                "log",
                "Logarithm base 10",
                KeyTone::Sci,
                CalcAction::Func(Func::Log10),
                p,
            )
        }))
        .children(sci.then(|| {
            calc_key(
                "btn-pi",
                "\u{03C0}",
                "Pi constant",
                KeyTone::Sci,
                CalcAction::ConstantPi,
                p,
            )
        }))
        .child(digit_key("btn-0", 0, p))
        .child(calc_key(
            "btn-dot",
            ".",
            "Decimal point",
            KeyTone::Digit,
            CalcAction::Decimal,
            p,
        ))
        .child(calc_key(
            "btn-backspace",
            "\u{232B}",
            "Backspace",
            KeyTone::Fn,
            CalcAction::Backspace,
            p,
        ))
        .child(calc_key(
            "btn-eq",
            "=",
            "Equals",
            KeyTone::Equals,
            CalcAction::Evaluate,
            p,
        ));

    col()
        .key("keypad")
        .w_full()
        .grow(1.0)
        .min_h(0.0)
        .gap(8.0)
        .child(row0)
        .child(row1)
        .child(row2)
        .child(row3)
        .child(row4)
}

fn digit_key(key: &str, digit: u8, p: &ThemePalette) -> El {
    let label = digit.to_string();
    calc_key(
        key,
        &label,
        &label,
        KeyTone::Digit,
        CalcAction::Digit(digit),
        p,
    )
}

fn calc_key(
    key: &str,
    caption: &str,
    a11y_label: &str,
    tone: KeyTone,
    action: CalcAction,
    p: &ThemePalette,
) -> El {
    let (top, bottom, fg, font_size, weight, border_top, border_bottom) = match tone {
        KeyTone::Digit => (
            p.key_digit_top,
            p.key_digit_bottom,
            p.key_digit_fg,
            23.0,
            560.0,
            p.key_border_top,
            p.key_border_bottom,
        ),
        KeyTone::Fn => (
            p.key_fn_top,
            p.key_fn_bottom,
            p.key_fn_fg,
            19.0,
            600.0,
            p.key_border_top,
            p.key_border_bottom,
        ),
        KeyTone::Sci => (
            p.key_sci_top,
            p.key_sci_bottom,
            p.key_sci_fg,
            15.5,
            580.0,
            p.key_border_top,
            p.key_border_bottom,
        ),
        KeyTone::Op { active: true } => (
            p.text_primary,
            p.text_primary,
            p.key_op_bottom,
            25.0,
            680.0,
            p.accent,
            p.accent,
        ),
        KeyTone::Op { active: false } => (
            p.key_op_top,
            p.key_op_bottom,
            p.key_op_fg,
            25.0,
            620.0,
            p.key_border_top,
            p.key_border_bottom,
        ),
        KeyTone::Equals => (
            p.key_eq_top,
            p.key_eq_bottom,
            p.key_eq_fg,
            26.0,
            680.0,
            p.key_border_top,
            p.key_border_bottom,
        ),
    };

    let border_width = if matches!(tone, KeyTone::Op { active: true }) {
        2.0
    } else {
        1.0
    };

    row()
        .key(key)
        .role("button")
        .label(a11y_label)
        .focusable(true)
        .hit()
        .grow(1.0)
        .min_w(0.0)
        .h_full()
        .min_h(38.0)
        .center()
        .radius(14.0)
        .continuous_corners()
        .linear_gradient(PI, [(0.0, top), (1.0, bottom)])
        .border_gradient(border_width, border_top, border_bottom)
        .shadow(3.0, 8.0, p.key_shadow)
        .hover_brightness(1.08)
        .press_scale(0.94)
        .press_offset(0.0, 1.0)
        .focus_ring(2.0, 2.0, p.accent)
        .motion(KEY_SPRING)
        .on_press(move |s: &mut AppState| s.apply(action))
        .child(
            text(caption)
                .font(
                    TextStyle::new(font_size, weight)
                        .mono()
                        .features("'tnum' 1"),
                )
                .color(fg),
        )
}
