#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use rune_calc::engine::evaluate_expr;
use rune_calc::{AngleUnit, BinOp, CalcAction, CalcEngine, CalcError, CalcMode, Func};

fn type_digits(e: &mut CalcEngine, s: &str) {
    for c in s.chars() {
        match c {
            '0'..='9' => e.apply(CalcAction::Digit(c.to_digit(10).unwrap() as u8)),
            '.' => e.apply(CalcAction::Decimal),
            _ => panic!("unexpected char: {c}"),
        }
    }
}

#[test]
fn basic_addition_and_drift_normalization() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "0.1");
    e.apply(CalcAction::Op(BinOp::Add));
    type_digits(&mut e, "0.2");
    assert_eq!(e.live_preview().as_deref(), Some("= 0.3"));
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "0.3");
    assert_eq!(e.display_expression(), "0.1 + 0.2 =");
}

#[test]
fn operator_precedence_and_parentheses() {
    assert_eq!(evaluate_expr("2 + 3 * 4", AngleUnit::Deg), Ok(14.0));
    assert_eq!(evaluate_expr("(2 + 3) * 4", AngleUnit::Deg), Ok(20.0));
    assert_eq!(evaluate_expr("2 ^ 3 ^ 2", AngleUnit::Deg), Ok(512.0));
    assert_eq!(evaluate_expr("10 - 3 - 2", AngleUnit::Deg), Ok(5.0));
    assert_eq!(evaluate_expr("100 / 5 / 4", AngleUnit::Deg), Ok(5.0));
}

#[test]
fn repeat_equals_applies_last_binary_op() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "5");
    e.apply(CalcAction::Op(BinOp::Add));
    type_digits(&mut e, "3");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "8");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "11");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "14");
    assert_eq!(e.history().len(), 3);
}

#[test]
fn chaining_after_equals_and_fresh_digit() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "10");
    e.apply(CalcAction::Op(BinOp::Mul));
    type_digits(&mut e, "5");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "50");

    e.apply(CalcAction::Op(BinOp::Add));
    type_digits(&mut e, "25");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "75");

    type_digits(&mut e, "9");
    assert_eq!(e.display_value(), "9");
}

#[test]
fn scientific_trig_deg_and_rad() {
    let mut e = CalcEngine::new();
    e.apply(CalcAction::SetMode(CalcMode::Scientific));
    assert_eq!(e.angle_unit(), AngleUnit::Deg);

    e.apply(CalcAction::Func(Func::Sin));
    type_digits(&mut e, "30");
    e.apply(CalcAction::RParen);
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "0.5");

    e.apply(CalcAction::Clear);
    e.apply(CalcAction::Func(Func::Cos));
    type_digits(&mut e, "90");
    e.apply(CalcAction::Evaluate); // auto-closes paren
    assert_eq!(e.display_value(), "0");

    e.apply(CalcAction::ToggleAngleUnit);
    assert_eq!(e.angle_unit(), AngleUnit::Rad);
    assert!((evaluate_expr("sin(pi/2)", AngleUnit::Rad).unwrap() - 1.0).abs() < 1e-12);
    assert!(evaluate_expr("cos(pi)", AngleUnit::Rad).unwrap() + 1.0 < 1e-12);
}

#[test]
fn tan_90_deg_is_domain_error() {
    assert_eq!(
        evaluate_expr("tan(90)", AngleUnit::Deg),
        Err(CalcError::DomainError)
    );
}

#[test]
fn divide_by_zero_and_recovery() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "7");
    e.apply(CalcAction::Op(BinOp::Div));
    type_digits(&mut e, "0");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.error(), Some(CalcError::DivideByZero));
    assert_eq!(e.display_value(), "Cannot divide by 0");

    // Typing a digit clears the error cleanly.
    type_digits(&mut e, "42");
    assert_eq!(e.error(), None);
    assert_eq!(e.display_value(), "42");
}

#[test]
fn implicit_multiplication_and_constants() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "2");
    e.apply(CalcAction::ConstantPi);
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "6.2831853072");

    e.apply(CalcAction::Clear);
    type_digits(&mut e, "3");
    e.apply(CalcAction::LParen);
    type_digits(&mut e, "4");
    e.apply(CalcAction::Op(BinOp::Add));
    type_digits(&mut e, "5");
    e.apply(CalcAction::RParen);
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "27");
}

#[test]
fn postfix_percent_and_factorial() {
    assert_eq!(evaluate_expr("50%", AngleUnit::Deg), Ok(0.5));
    assert_eq!(evaluate_expr("200 * 15%", AngleUnit::Deg), Ok(30.0));
    assert_eq!(evaluate_expr("5!", AngleUnit::Deg), Ok(120.0));
    assert_eq!(evaluate_expr("0!", AngleUnit::Deg), Ok(1.0));
    assert_eq!(
        evaluate_expr("(-3)!", AngleUnit::Deg),
        Err(CalcError::DomainError)
    );
    assert_eq!(
        evaluate_expr("200!", AngleUnit::Deg),
        Err(CalcError::Overflow)
    );
}

#[test]
fn logarithms_sqrt_square_reciprocal() {
    assert_eq!(evaluate_expr("log(1000)", AngleUnit::Deg), Ok(3.0));
    assert_eq!(evaluate_expr("ln(e)", AngleUnit::Deg), Ok(1.0));
    assert_eq!(evaluate_expr("sqrt(144)", AngleUnit::Deg), Ok(12.0));
    assert_eq!(
        evaluate_expr("sqrt(-1)", AngleUnit::Deg),
        Err(CalcError::DomainError)
    );

    let mut e = CalcEngine::new();
    type_digits(&mut e, "5");
    e.apply(CalcAction::Square);
    assert_eq!(e.live_preview().as_deref(), Some("= 25"));
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "25");

    e.apply(CalcAction::Clear);
    type_digits(&mut e, "4");
    e.apply(CalcAction::Reciprocal);
    assert_eq!(e.display_value(), "0.25");
}

#[test]
fn memory_register_operations() {
    let mut e = CalcEngine::new();
    assert!(!e.has_memory());
    type_digits(&mut e, "15");
    e.apply(CalcAction::MemoryAdd);
    assert!(e.has_memory());
    assert_eq!(e.memory(), 15.0);

    e.apply(CalcAction::Clear);
    type_digits(&mut e, "5");
    e.apply(CalcAction::MemorySub);
    assert_eq!(e.memory(), 10.0);

    e.apply(CalcAction::Clear);
    e.apply(CalcAction::MemoryRecall);
    assert_eq!(e.display_value(), "10");

    e.apply(CalcAction::MemoryClear);
    assert!(!e.has_memory());
}

#[test]
fn undo_redo_and_history_recall() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "12");
    e.apply(CalcAction::Undo);
    assert_eq!(e.display_value(), "1");
    e.apply(CalcAction::Redo);
    assert_eq!(e.display_value(), "12");

    e.apply(CalcAction::Op(BinOp::Mul));
    type_digits(&mut e, "4");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "48");
    assert_eq!(e.history().len(), 1);

    e.apply(CalcAction::Clear);
    e.apply(CalcAction::RecallHistory(0));
    assert_eq!(e.display_value(), "48");
}

#[test]
fn negate_toggle_and_backspace_function_token() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "42");
    e.apply(CalcAction::Negate);
    assert_eq!(e.display_value(), "\u{2212}42");
    e.apply(CalcAction::Negate);
    assert_eq!(e.display_value(), "42");

    e.apply(CalcAction::Clear);
    e.apply(CalcAction::Func(Func::Sin));
    assert_eq!(e.display_value(), "sin(");
    e.apply(CalcAction::Backspace);
    assert_eq!(e.display_value(), "0");
}

#[test]
fn thousand_separators_and_scientific_notation_formatting() {
    let mut e = CalcEngine::new();
    type_digits(&mut e, "1234567");
    assert_eq!(e.display_value(), "1,234,567");

    e.apply(CalcAction::Clear);
    type_digits(&mut e, "10");
    e.apply(CalcAction::Op(BinOp::Pow));
    type_digits(&mut e, "15");
    e.apply(CalcAction::Evaluate);
    assert_eq!(e.display_value(), "1e15");
}
