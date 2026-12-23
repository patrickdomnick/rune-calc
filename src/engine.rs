//! Pure-Rust precision calculator engine with expression parser, scientific functions,
//! floating-point drift normalization, memory register, history tape, and undo/redo.

use std::f64::consts::{E, PI};

/// Maximum number of history entries retained in memory.
pub const MAX_HISTORY: usize = 100;

/// Maximum number of undo/redo snapshots retained in memory.
pub const MAX_UNDO: usize = 50;

/// Calculator layout mode.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum CalcMode {
    #[default]
    Standard,
    Scientific,
}

/// Angle unit used by trigonometric functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum AngleUnit {
    #[default]
    Deg,
    Rad,
}

impl AngleUnit {
    pub fn label(self) -> &'static str {
        match self {
            Self::Deg => "DEG",
            Self::Rad => "RAD",
        }
    }

    #[must_use]
    pub fn toggle(self) -> Self {
        match self {
            Self::Deg => Self::Rad,
            Self::Rad => Self::Deg,
        }
    }

    fn to_radians(self, x: f64) -> f64 {
        match self {
            Self::Deg => x.to_radians(),
            Self::Rad => x,
        }
    }

    fn convert_from_radians(self, x: f64) -> f64 {
        match self {
            Self::Deg => x.to_degrees(),
            Self::Rad => x,
        }
    }
}

/// Supported binary operators.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BinOp {
    Add,
    Sub,
    Mul,
    Div,
    Pow,
}

impl BinOp {
    pub fn symbol(self) -> &'static str {
        match self {
            Self::Add => "+",
            Self::Sub => "\u{2212}",
            Self::Mul => "\u{00D7}",
            Self::Div => "\u{00F7}",
            Self::Pow => "^",
        }
    }

    fn from_char(c: char) -> Option<Self> {
        match c {
            '+' => Some(Self::Add),
            '-' | '\u{2212}' => Some(Self::Sub),
            '*' | '\u{00D7}' => Some(Self::Mul),
            '/' | '\u{00F7}' => Some(Self::Div),
            '^' => Some(Self::Pow),
            _ => None,
        }
    }

    fn apply(self, lhs: f64, rhs: f64) -> Result<f64, CalcError> {
        let out = match self {
            Self::Add => lhs + rhs,
            Self::Sub => lhs - rhs,
            Self::Mul => lhs * rhs,
            Self::Div => {
                if rhs == 0.0 {
                    return Err(CalcError::DivideByZero);
                }
                lhs / rhs
            }
            Self::Pow => {
                let res = lhs.powf(rhs);
                if res.is_nan() {
                    return Err(CalcError::DomainError);
                }
                res
            }
        };
        if !out.is_finite() {
            return Err(CalcError::Overflow);
        }
        Ok(normalize_float(out))
    }
}

/// Supported unary scientific functions.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Func {
    Sin,
    Cos,
    Tan,
    Asin,
    Acos,
    Atan,
    Ln,
    Log10,
    Sqrt,
    Abs,
    Exp,
}

impl Func {
    pub fn expr_name(self) -> &'static str {
        match self {
            Self::Sin => "sin",
            Self::Cos => "cos",
            Self::Tan => "tan",
            Self::Asin => "asin",
            Self::Acos => "acos",
            Self::Atan => "atan",
            Self::Ln => "ln",
            Self::Log10 => "log",
            Self::Sqrt => "\u{221A}",
            Self::Abs => "abs",
            Self::Exp => "exp",
        }
    }

    fn apply(self, x: f64, angle: AngleUnit) -> Result<f64, CalcError> {
        let raw = match self {
            Self::Sin => angle.to_radians(x).sin(),
            Self::Cos => angle.to_radians(x).cos(),
            Self::Tan => {
                if angle == AngleUnit::Deg {
                    let norm = ((x % 180.0) + 180.0) % 180.0;
                    if (norm - 90.0).abs() < 1e-12 {
                        return Err(CalcError::DomainError);
                    }
                }
                angle.to_radians(x).tan()
            }
            Self::Asin => {
                if !(-1.0..=1.0).contains(&x) {
                    return Err(CalcError::DomainError);
                }
                angle.convert_from_radians(x.asin())
            }
            Self::Acos => {
                if !(-1.0..=1.0).contains(&x) {
                    return Err(CalcError::DomainError);
                }
                angle.convert_from_radians(x.acos())
            }
            Self::Atan => angle.convert_from_radians(x.atan()),
            Self::Ln => {
                if x <= 0.0 {
                    return Err(CalcError::DomainError);
                }
                x.ln()
            }
            Self::Log10 => {
                if x <= 0.0 {
                    return Err(CalcError::DomainError);
                }
                x.log10()
            }
            Self::Sqrt => {
                if x < 0.0 {
                    return Err(CalcError::DomainError);
                }
                x.sqrt()
            }
            Self::Abs => x.abs(),
            Self::Exp => x.exp(),
        };
        if !raw.is_finite() {
            return Err(CalcError::Overflow);
        }
        Ok(normalize_float(raw))
    }
}

/// Evaluation errors surfaced cleanly to the display.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcError {
    DivideByZero,
    DomainError,
    Overflow,
    SyntaxError,
}

impl CalcError {
    pub fn message(self) -> &'static str {
        match self {
            Self::DivideByZero => "Cannot divide by 0",
            Self::DomainError => "Invalid input",
            Self::Overflow => "Overflow",
            Self::SyntaxError => "Syntax error",
        }
    }
}

/// A single completed calculation entry in the history tape.
#[derive(Debug, Clone, PartialEq)]
pub struct HistoryEntry {
    pub expression: String,
    pub result_display: String,
    pub value: f64,
}

/// Actions accepted by [`CalcEngine::apply`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CalcAction {
    Digit(u8),
    Decimal,
    Op(BinOp),
    Percent,
    Negate,
    LParen,
    RParen,
    Func(Func),
    ConstantPi,
    ConstantE,
    Square,
    Reciprocal,
    Factorial,
    Evaluate,
    Backspace,
    Clear,
    AllClear,
    MemoryClear,
    MemoryRecall,
    MemoryAdd,
    MemorySub,
    ToggleAngleUnit,
    SetMode(CalcMode),
    ToggleMode,
    Undo,
    Redo,
    RecallHistory(usize),
    ClearHistory,
}

#[derive(Debug, Clone)]
struct Snapshot {
    expr: String,
    last_expr_line: String,
    display_result: String,
    last_value: Option<f64>,
    just_evaluated: bool,
    error: Option<CalcError>,
}

/// Complete calculator state and expression evaluator.
#[derive(Debug, Clone)]
pub struct CalcEngine {
    mode: CalcMode,
    angle_unit: AngleUnit,
    expr: String,
    last_expr_line: String,
    display_result: String,
    last_value: Option<f64>,
    repeat_op: Option<(BinOp, f64)>,
    just_evaluated: bool,
    error: Option<CalcError>,
    memory: f64,
    history: Vec<HistoryEntry>,
    undo_stack: Vec<Snapshot>,
    redo_stack: Vec<Snapshot>,
}

impl Default for CalcEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl CalcEngine {
    pub fn new() -> Self {
        Self {
            mode: CalcMode::Standard,
            angle_unit: AngleUnit::Deg,
            expr: String::new(),
            last_expr_line: String::new(),
            display_result: "0".to_owned(),
            last_value: Some(0.0),
            repeat_op: None,
            just_evaluated: false,
            error: None,
            memory: 0.0,
            history: Vec::new(),
            undo_stack: Vec::new(),
            redo_stack: Vec::new(),
        }
    }

    pub fn mode(&self) -> CalcMode {
        self.mode
    }

    pub fn is_scientific(&self) -> bool {
        self.mode == CalcMode::Scientific
    }

    pub fn angle_unit(&self) -> AngleUnit {
        self.angle_unit
    }

    pub fn history(&self) -> &[HistoryEntry] {
        &self.history
    }

    pub fn memory(&self) -> f64 {
        self.memory
    }

    pub fn has_memory(&self) -> bool {
        self.memory != 0.0
    }

    pub fn error(&self) -> Option<CalcError> {
        self.error
    }

    pub fn just_evaluated(&self) -> bool {
        self.just_evaluated
    }

    pub fn can_undo(&self) -> bool {
        !self.undo_stack.is_empty()
    }

    pub fn can_redo(&self) -> bool {
        !self.redo_stack.is_empty()
    }

    /// Returns `"AC"` when idle or already cleared, `"C"` when editing an active expression.
    pub fn clear_label(&self) -> &'static str {
        if self.expr.is_empty() && self.error.is_none() {
            "AC"
        } else {
            "C"
        }
    }

    /// Primary numeric/expression readout string.
    pub fn display_value(&self) -> String {
        if let Some(err) = self.error {
            return err.message().to_owned();
        }
        if self.just_evaluated || self.expr.is_empty() {
            return self.display_result.clone();
        }
        format_expression(&self.expr)
    }

    /// Secondary upper expression line (shown after evaluation or error).
    pub fn display_expression(&self) -> &str {
        if self.just_evaluated || self.error.is_some() {
            &self.last_expr_line
        } else {
            ""
        }
    }

    /// Plain unformatted result suitable for clipboard copy.
    pub fn copyable_value(&self) -> String {
        if let Some(err) = self.error {
            return err.message().to_owned();
        }
        if self.just_evaluated || self.expr.is_empty() {
            return self.display_result.replace(',', "");
        }
        if let Ok(val) = evaluate_expr(&auto_close_parens(&self.expr), self.angle_unit) {
            return format_number(val).replace(',', "");
        }
        format_expression(&self.expr).replace(',', "")
    }

    /// Running live preview of the current expression before `=` is pressed.
    pub fn live_preview(&self) -> Option<String> {
        if self.just_evaluated || self.error.is_some() || self.expr.is_empty() {
            return None;
        }
        if !has_operator_or_func(&self.expr) {
            return None;
        }
        let closed = auto_close_parens(&self.expr);
        let value = evaluate_expr(&closed, self.angle_unit).ok()?;
        Some(format!("= {}", format_number(value)))
    }

    /// Returns the pending trailing binary operator if the expression ends with one.
    pub fn pending_operator(&self) -> Option<BinOp> {
        if self.just_evaluated || self.error.is_some() {
            return None;
        }
        let last = self.expr.chars().last()?;
        BinOp::from_char(last)
    }

    /// Seeds a history entry directly (used for demo scenes and tests).
    pub fn seed_history(&mut self, expression: &str, value: f64) {
        let normalized = normalize_float(value);
        self.history.push(HistoryEntry {
            expression: expression.to_owned(),
            result_display: format_number(normalized),
            value: normalized,
        });
        if self.history.len() > MAX_HISTORY {
            self.history.remove(0);
        }
    }

    /// Applies an action to the calculator state machine.
    pub fn apply(&mut self, action: CalcAction) {
        match action {
            CalcAction::Digit(d) if d <= 9 => self.push_digit(d),
            CalcAction::Digit(_) => {}
            CalcAction::Decimal => self.push_decimal(),
            CalcAction::Op(op) => self.push_op(op),
            CalcAction::Percent => self.push_postfix('%'),
            CalcAction::Factorial => self.push_postfix('!'),
            CalcAction::Negate => self.negate_current(),
            CalcAction::LParen => self.push_lparen(),
            CalcAction::RParen => self.push_rparen(),
            CalcAction::Func(func) => self.push_func(func),
            CalcAction::ConstantPi => self.push_constant('\u{03C0}'),
            CalcAction::ConstantE => self.push_constant('e'),
            CalcAction::Square => self.push_square(),
            CalcAction::Reciprocal => self.push_reciprocal(),
            CalcAction::Evaluate => self.evaluate(),
            CalcAction::Backspace => self.backspace(),
            CalcAction::Clear => self.clear_entry(),
            CalcAction::AllClear => self.all_clear(),
            CalcAction::MemoryClear => self.memory = 0.0,
            CalcAction::MemoryRecall => self.memory_recall(),
            CalcAction::MemoryAdd => self.memory_adjust(1.0),
            CalcAction::MemorySub => self.memory_adjust(-1.0),
            CalcAction::ToggleAngleUnit => self.angle_unit = self.angle_unit.toggle(),
            CalcAction::SetMode(m) => self.mode = m,
            CalcAction::ToggleMode => {
                self.mode = match self.mode {
                    CalcMode::Standard => CalcMode::Scientific,
                    CalcMode::Scientific => CalcMode::Standard,
                };
            }
            CalcAction::Undo => self.undo(),
            CalcAction::Redo => self.redo(),
            CalcAction::RecallHistory(idx) => self.recall_history(idx),
            CalcAction::ClearHistory => self.history.clear(),
        }
    }

    fn snapshot(&self) -> Snapshot {
        Snapshot {
            expr: self.expr.clone(),
            last_expr_line: self.last_expr_line.clone(),
            display_result: self.display_result.clone(),
            last_value: self.last_value,
            just_evaluated: self.just_evaluated,
            error: self.error,
        }
    }

    fn restore(&mut self, snap: Snapshot) {
        self.expr = snap.expr;
        self.last_expr_line = snap.last_expr_line;
        self.display_result = snap.display_result;
        self.last_value = snap.last_value;
        self.just_evaluated = snap.just_evaluated;
        self.error = snap.error;
    }

    fn record_undo(&mut self) {
        let snap = self.snapshot();
        self.undo_stack.push(snap);
        if self.undo_stack.len() > MAX_UNDO {
            self.undo_stack.remove(0);
        }
        self.redo_stack.clear();
    }

    fn undo(&mut self) {
        if let Some(prev) = self.undo_stack.pop() {
            let current = self.snapshot();
            self.redo_stack.push(current);
            if self.redo_stack.len() > MAX_UNDO {
                self.redo_stack.remove(0);
            }
            self.restore(prev);
        }
    }

    fn redo(&mut self) {
        if let Some(next) = self.redo_stack.pop() {
            let current = self.snapshot();
            self.undo_stack.push(current);
            if self.undo_stack.len() > MAX_UNDO {
                self.undo_stack.remove(0);
            }
            self.restore(next);
        }
    }

    fn reset_if_error_or_evaluated(&mut self) {
        if self.error.is_some() || self.just_evaluated {
            self.expr.clear();
            self.last_expr_line.clear();
            self.error = None;
            self.just_evaluated = false;
            self.repeat_op = None;
        }
    }

    fn push_digit(&mut self, d: u8) {
        self.record_undo();
        self.reset_if_error_or_evaluated();
        if ends_with_implicit_mul_target(&self.expr) {
            self.expr.push('\u{00D7}');
        }
        // Replace a lone leading zero unless followed by a decimal point.
        if current_number_segment(&self.expr) == "0" {
            self.expr.pop();
        }
        let ch = char::from(b'0' + d);
        self.expr.push(ch);
    }

    fn push_decimal(&mut self) {
        self.record_undo();
        self.reset_if_error_or_evaluated();
        if ends_with_implicit_mul_target(&self.expr) {
            self.expr.push('\u{00D7}');
        }
        let seg = current_number_segment(&self.expr);
        if seg.contains('.') {
            return;
        }
        if seg.is_empty() {
            self.expr.push('0');
        }
        self.expr.push('.');
    }

    fn push_op(&mut self, op: BinOp) {
        self.record_undo();
        if self.error.is_some() {
            self.error = None;
            "0".clone_into(&mut self.expr);
        }
        if self.just_evaluated {
            self.expr = self
                .last_value
                .map_or_else(|| "0".to_owned(), |v| format_number(v).replace(',', ""));
            self.just_evaluated = false;
            self.repeat_op = None;
        } else if self.expr.is_empty() {
            "0".clone_into(&mut self.expr);
        }

        if let Some(last) = self.expr.chars().last() {
            if BinOp::from_char(last).is_some() {
                if op == BinOp::Sub && (last == '\u{00D7}' || last == '\u{00F7}' || last == '^') {
                    self.expr.push('\u{2212}');
                    return;
                }
                self.expr.pop();
            } else if last == '(' && op != BinOp::Sub {
                return;
            }
        }
        self.expr.push_str(op.symbol());
    }

    fn push_postfix(&mut self, ch: char) {
        self.record_undo();
        if self.error.is_some() {
            return;
        }
        if self.just_evaluated {
            let base = self
                .last_value
                .map_or_else(|| "0".to_owned(), |v| format_number(v).replace(',', ""));
            self.expr = format!("({base}){ch}");
            self.just_evaluated = false;
            self.repeat_op = None;
            return;
        }
        if self.expr.is_empty() {
            return;
        }
        if let Some(last) = self.expr.chars().last()
            && (last.is_ascii_digit()
                || last == ')'
                || last == '\u{03C0}'
                || last == 'e'
                || last == '!'
                || last == '%')
        {
            self.expr.push(ch);
        }
    }

    fn negate_current(&mut self) {
        self.record_undo();
        if self.error.is_some() {
            self.error = None;
            self.expr.clear();
            return;
        }
        if self.just_evaluated || self.expr.is_empty() {
            let val = self.last_value.unwrap_or(0.0);
            if val == 0.0 {
                return;
            }
            let negated = normalize_float(-val);
            self.last_value = Some(negated);
            self.display_result = format_number(negated);
            if self.just_evaluated {
                self.expr = self.display_result.replace(',', "");
                self.just_evaluated = false;
            }
            return;
        }
        // Toggle unary minus on the trailing number segment.
        let seg_len = current_number_segment(&self.expr).len();
        if seg_len > 0 {
            let start = self.expr.len() - seg_len;
            let prefix = &self.expr[..start];
            if let Some(without_minus) = prefix.strip_suffix('\u{2212}') {
                let is_unary = without_minus.is_empty()
                    || without_minus.ends_with('(')
                    || without_minus
                        .chars()
                        .last()
                        .is_some_and(|c| BinOp::from_char(c).is_some());
                if is_unary {
                    let num = self.expr[start..].to_owned();
                    self.expr = format!("{without_minus}{num}");
                    return;
                }
            }
            let num = self.expr.split_off(start);
            if self.expr.is_empty() || self.expr.ends_with('(') {
                self.expr.push('\u{2212}');
                self.expr.push_str(&num);
            } else {
                self.expr.push('(');
                self.expr.push('\u{2212}');
                self.expr.push_str(&num);
                self.expr.push(')');
            }
        }
    }

    fn push_lparen(&mut self) {
        self.record_undo();
        self.reset_if_error_or_evaluated();
        if needs_implicit_mul_before_primary(&self.expr) {
            self.expr.push('\u{00D7}');
        }
        self.expr.push('(');
    }

    fn push_rparen(&mut self) {
        self.record_undo();
        if self.error.is_some() || self.just_evaluated {
            return;
        }
        let open = self.expr.chars().filter(|&c| c == '(').count();
        let close = self.expr.chars().filter(|&c| c == ')').count();
        if open > close
            && let Some(last) = self.expr.chars().last()
            && last != '('
            && BinOp::from_char(last).is_none()
        {
            self.expr.push(')');
        }
    }

    fn push_func(&mut self, func: Func) {
        self.record_undo();
        if self.error.is_some() {
            self.error = None;
            self.expr.clear();
        }
        if self.just_evaluated {
            let base = self
                .last_value
                .map_or_else(|| "0".to_owned(), |v| format_number(v).replace(',', ""));
            self.expr = format!("{}({base})", func.expr_name());
            self.just_evaluated = false;
            self.evaluate();
            return;
        }
        if needs_implicit_mul_before_primary(&self.expr) {
            self.expr.push('\u{00D7}');
        }
        self.expr.push_str(func.expr_name());
        self.expr.push('(');
    }

    fn push_constant(&mut self, ch: char) {
        self.record_undo();
        self.reset_if_error_or_evaluated();
        if needs_implicit_mul_before_primary(&self.expr) {
            self.expr.push('\u{00D7}');
        }
        self.expr.push(ch);
    }

    fn push_square(&mut self) {
        self.record_undo();
        if self.error.is_some() {
            return;
        }
        if self.just_evaluated {
            let base = self
                .last_value
                .map_or_else(|| "0".to_owned(), |v| format_number(v).replace(',', ""));
            self.expr = format!("({base})^2");
            self.just_evaluated = false;
            self.evaluate();
            return;
        }
        if !self.expr.is_empty() {
            self.expr.push_str("^2");
        }
    }

    fn push_reciprocal(&mut self) {
        self.record_undo();
        if self.error.is_some() {
            return;
        }
        if self.just_evaluated {
            let base = self
                .last_value
                .map_or_else(|| "0".to_owned(), |v| format_number(v).replace(',', ""));
            self.expr = format!("1\u{00F7}({base})");
            self.just_evaluated = false;
            self.evaluate();
            return;
        }
        if self.expr.is_empty() {
            self.expr.push_str("1\u{00F7}(");
        } else {
            let closed = auto_close_parens(&self.expr);
            self.expr = format!("1\u{00F7}({closed})");
            self.evaluate();
        }
    }

    fn evaluate(&mut self) {
        if self.error.is_some() {
            return;
        }
        // Repeat last binary operation on repeated `=`.
        if self.just_evaluated {
            if let (Some(val), Some((op, rhs))) = (self.last_value, self.repeat_op) {
                self.record_undo();
                let lhs_str = format_number(val);
                let rhs_str = format_number(rhs);
                match op.apply(val, rhs) {
                    Ok(res) => {
                        let formatted = format_number(res);
                        self.last_expr_line = format!("{lhs_str} {} {rhs_str} =", op.symbol());
                        self.display_result.clone_from(&formatted);
                        self.last_value = Some(res);
                        self.push_history(
                            format!("{lhs_str} {} {rhs_str}", op.symbol()),
                            formatted,
                            res,
                        );
                    }
                    Err(err) => {
                        self.last_expr_line = format!("{lhs_str} {} {rhs_str}", op.symbol());
                        self.error = Some(err);
                    }
                }
            }
            return;
        }
        if self.expr.is_empty() {
            return;
        }

        self.record_undo();
        let closed = auto_close_parens(&self.expr);
        let pretty = format_expression(&closed);
        let repeat = extract_trailing_binary(&closed, self.angle_unit);

        match evaluate_expr(&closed, self.angle_unit) {
            Ok(value) => {
                let formatted = format_number(value);
                self.last_expr_line = format!("{pretty} =");
                self.display_result.clone_from(&formatted);
                self.last_value = Some(value);
                self.repeat_op = repeat;
                self.expr.clear();
                self.just_evaluated = true;
                self.error = None;
                self.push_history(pretty, formatted, value);
            }
            Err(err) => {
                self.last_expr_line = pretty;
                self.error = Some(err);
                self.just_evaluated = false;
            }
        }
    }

    fn push_history(&mut self, expression: String, result_display: String, value: f64) {
        self.history.insert(
            0,
            HistoryEntry {
                expression,
                result_display,
                value,
            },
        );
        if self.history.len() > MAX_HISTORY {
            self.history.truncate(MAX_HISTORY);
        }
    }

    fn recall_history(&mut self, idx: usize) {
        let Some(entry) = self.history.get(idx).cloned() else {
            return;
        };
        self.record_undo();
        self.error = None;
        self.expr = format_number(entry.value).replace(',', "");
        self.last_expr_line = entry.expression;
        self.display_result = entry.result_display;
        self.last_value = Some(entry.value);
        self.just_evaluated = false;
        self.repeat_op = None;
    }

    fn backspace(&mut self) {
        if self.error.is_some() {
            self.error = None;
            self.expr.clear();
            return;
        }
        if self.just_evaluated {
            self.just_evaluated = false;
            self.expr.clear();
            self.last_expr_line.clear();
            "0".clone_into(&mut self.display_result);
            self.last_value = Some(0.0);
            return;
        }
        if self.expr.is_empty() {
            return;
        }
        self.record_undo();
        // Remove entire function token like `sin(` in one press.
        for suffix in [
            "asin(",
            "acos(",
            "atan(",
            "sin(",
            "cos(",
            "tan(",
            "log(",
            "ln(",
            "abs(",
            "exp(",
            "\u{221A}(",
        ] {
            if let Some(trimmed) = self.expr.strip_suffix(suffix) {
                self.expr = trimmed.to_owned();
                return;
            }
        }
        self.expr.pop();
    }

    fn clear_entry(&mut self) {
        self.record_undo();
        self.expr.clear();
        self.last_expr_line.clear();
        "0".clone_into(&mut self.display_result);
        self.last_value = Some(0.0);
        self.repeat_op = None;
        self.just_evaluated = false;
        self.error = None;
    }

    fn all_clear(&mut self) {
        self.clear_entry();
        self.memory = 0.0;
    }

    fn current_numeric_value(&self) -> Option<f64> {
        if self.error.is_some() {
            return None;
        }
        if self.just_evaluated || self.expr.is_empty() {
            return self.last_value;
        }
        evaluate_expr(&auto_close_parens(&self.expr), self.angle_unit).ok()
    }

    fn memory_recall(&mut self) {
        self.record_undo();
        let mem_str = format_number(self.memory).replace(',', "");
        if self.just_evaluated || self.error.is_some() || self.expr.is_empty() {
            self.expr = mem_str;
            self.just_evaluated = false;
            self.error = None;
        } else {
            if needs_implicit_mul_before_primary(&self.expr) {
                self.expr.push('\u{00D7}');
            }
            self.expr.push_str(&mem_str);
        }
    }

    fn memory_adjust(&mut self, sign: f64) {
        if let Some(val) = self.current_numeric_value() {
            self.memory = normalize_float(self.memory + sign * val);
        }
    }
}

/// Cleans up IEEE-754 rounding artifacts (e.g. `0.1 + 0.2`, `sin(180°)`).
pub fn normalize_float(x: f64) -> f64 {
    if !x.is_finite() {
        return x;
    }
    if x.abs() < 1e-12 {
        return 0.0;
    }
    let abs = x.abs();
    if (1e-6..1e12).contains(&abs) {
        let magnitude = abs.log10().floor() as i32;
        let shift = 11 - magnitude;
        if (0..=15).contains(&shift) {
            let factor = 10_f64.powi(shift);
            let rounded = (x * factor).round() / factor;
            if rounded.abs() < 1e-12 {
                return 0.0;
            }
            return rounded;
        }
    }
    x
}

/// Formats a floating-point value for crisp display with thousand separators.
pub fn format_number(value: f64) -> String {
    let v = normalize_float(value);
    if !v.is_finite() {
        return if v.is_nan() {
            "Invalid input".to_owned()
        } else {
            "Overflow".to_owned()
        };
    }
    if v == 0.0 {
        return "0".to_owned();
    }
    let abs = v.abs();
    if !(1e-7..1e12).contains(&abs) {
        let exp_str = format!("{v:.6e}");
        if let Some((mant, exp)) = exp_str.split_once('e') {
            let trimmed_mant = trim_trailing_zeros(mant);
            return format!("{trimmed_mant}e{exp}");
        }
        return exp_str;
    }
    let raw = format!("{v:.10}");
    let trimmed = trim_trailing_zeros(&raw);
    add_thousand_separators(&trimmed)
}

fn trim_trailing_zeros(s: &str) -> String {
    if !s.contains('.') {
        return s.to_owned();
    }
    let trimmed = s.trim_end_matches('0').trim_end_matches('.');
    if trimmed == "-0" || trimmed.is_empty() {
        "0".to_owned()
    } else {
        trimmed.to_owned()
    }
}

fn add_thousand_separators(s: &str) -> String {
    let (neg, rest) = s
        .strip_prefix('-')
        .map_or((false, s), |stripped| (true, stripped));
    let (int_part, frac_part) = rest
        .split_once('.')
        .map_or((rest, None), |(i, f)| (i, Some(f)));
    let mut out = String::with_capacity(s.len() + int_part.len() / 3);
    if neg {
        out.push('\u{2212}');
    }
    for (idx, ch) in int_part.chars().enumerate() {
        let remaining = int_part.len() - idx;
        if idx > 0 && remaining.is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    if let Some(frac) = frac_part {
        out.push('.');
        out.push_str(frac);
    }
    out
}

fn format_expression(expr: &str) -> String {
    let mut out = String::with_capacity(expr.len() + 8);
    let chars: Vec<char> = expr.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                i += 1;
            }
            let num: String = chars[start..i].iter().collect();
            out.push_str(&add_thousand_separators(&num));
            continue;
        }
        if matches!(c, '+' | '\u{00D7}' | '\u{00F7}') {
            out.push(' ');
            out.push(c);
            out.push(' ');
        } else if c == '\u{2212}' || c == '-' {
            let prev = i.checked_sub(1).and_then(|p| chars.get(p)).copied();
            let is_binary = prev.is_some_and(|p| {
                p.is_ascii_digit()
                    || p == '.'
                    || p == ')'
                    || p == '\u{03C0}'
                    || p == 'e'
                    || p == '!'
                    || p == '%'
            });
            if is_binary {
                out.push_str(" \u{2212} ");
            } else {
                out.push('\u{2212}');
            }
        } else {
            out.push(c);
        }
        i += 1;
    }
    out
}

fn auto_close_parens(expr: &str) -> String {
    let open = expr.chars().filter(|&c| c == '(').count();
    let close = expr.chars().filter(|&c| c == ')').count();
    let mut out = expr.to_owned();
    for _ in 0..open.saturating_sub(close) {
        out.push(')');
    }
    out
}

fn has_operator_or_func(expr: &str) -> bool {
    expr.chars().any(|c| {
        matches!(
            c,
            '+' | '-' | '\u{2212}' | '*' | '\u{00D7}' | '/' | '\u{00F7}' | '^' | '%' | '!' | '('
        ) || c == '\u{221A}'
    })
}

fn current_number_segment(expr: &str) -> &str {
    let bytes = expr.as_bytes();
    let mut start = bytes.len();
    while start > 0 {
        let b = bytes[start - 1];
        if b.is_ascii_digit() || b == b'.' {
            start -= 1;
        } else {
            break;
        }
    }
    &expr[start..]
}

fn ends_with_implicit_mul_target(expr: &str) -> bool {
    expr.chars()
        .last()
        .is_some_and(|c| c == ')' || c == '\u{03C0}' || c == 'e' || c == '!' || c == '%')
}

fn needs_implicit_mul_before_primary(expr: &str) -> bool {
    expr.chars().last().is_some_and(|c| {
        c.is_ascii_digit()
            || c == '.'
            || c == ')'
            || c == '\u{03C0}'
            || c == 'e'
            || c == '!'
            || c == '%'
    })
}

fn extract_trailing_binary(expr: &str, angle: AngleUnit) -> Option<(BinOp, f64)> {
    let tokens = tokenize(expr).ok()?;
    if tokens.len() < 3 {
        return None;
    }
    let last_op_pos = tokens.iter().rposition(|t| matches!(t, Token::Op(_)))?;
    let Token::Op(op) = tokens[last_op_pos] else {
        return None;
    };
    let rhs_tokens = &tokens[last_op_pos + 1..];
    if rhs_tokens.len() == 1
        && let Token::Number(n) = rhs_tokens[0]
    {
        return Some((op, n));
    }
    let mut parser = Parser {
        tokens: rhs_tokens,
        pos: 0,
        angle,
    };
    let rhs = parser.parse_expr().ok()?;
    if parser.pos == rhs_tokens.len() {
        Some((op, rhs))
    } else {
        None
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Token {
    Number(f64),
    Op(BinOp),
    LParen,
    RParen,
    Func(Func),
    Percent,
    Factorial,
}

fn tokenize(input: &str) -> Result<Vec<Token>, CalcError> {
    let mut tokens = Vec::new();
    let chars: Vec<char> = input.chars().collect();
    let mut i = 0;

    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() || c == ',' {
            i += 1;
            continue;
        }
        if c.is_ascii_digit() || c == '.' {
            let start = i;
            let mut dots = 0;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
                if chars[i] == '.' {
                    dots += 1;
                    if dots > 1 {
                        return Err(CalcError::SyntaxError);
                    }
                }
                i += 1;
            }
            let num_str: String = chars[start..i].iter().collect();
            let val = num_str.parse::<f64>().map_err(|_| CalcError::SyntaxError)?;
            tokens.push(Token::Number(val));
            continue;
        }
        if c == '\u{03C0}' {
            tokens.push(Token::Number(PI));
            i += 1;
            continue;
        }
        if c == '\u{221A}' {
            tokens.push(Token::Func(Func::Sqrt));
            i += 1;
            continue;
        }
        if c.is_ascii_alphabetic() {
            let start = i;
            while i < chars.len() && chars[i].is_ascii_alphabetic() {
                i += 1;
            }
            let word: String = chars[start..i].iter().collect();
            match word.as_str() {
                "e" => tokens.push(Token::Number(E)),
                "pi" => tokens.push(Token::Number(PI)),
                "sin" => tokens.push(Token::Func(Func::Sin)),
                "cos" => tokens.push(Token::Func(Func::Cos)),
                "tan" => tokens.push(Token::Func(Func::Tan)),
                "asin" => tokens.push(Token::Func(Func::Asin)),
                "acos" => tokens.push(Token::Func(Func::Acos)),
                "atan" => tokens.push(Token::Func(Func::Atan)),
                "ln" => tokens.push(Token::Func(Func::Ln)),
                "log" => tokens.push(Token::Func(Func::Log10)),
                "sqrt" => tokens.push(Token::Func(Func::Sqrt)),
                "abs" => tokens.push(Token::Func(Func::Abs)),
                "exp" => tokens.push(Token::Func(Func::Exp)),
                _ => return Err(CalcError::SyntaxError),
            }
            continue;
        }
        if let Some(op) = BinOp::from_char(c) {
            tokens.push(Token::Op(op));
            i += 1;
            continue;
        }
        match c {
            '(' => tokens.push(Token::LParen),
            ')' => tokens.push(Token::RParen),
            '%' => tokens.push(Token::Percent),
            '!' => tokens.push(Token::Factorial),
            _ => return Err(CalcError::SyntaxError),
        }
        i += 1;
    }

    Ok(tokens)
}

/// Evaluates an expression string using full mathematical precedence.
pub fn evaluate_expr(input: &str, angle: AngleUnit) -> Result<f64, CalcError> {
    let tokens = tokenize(input)?;
    if tokens.is_empty() {
        return Ok(0.0);
    }
    let mut parser = Parser {
        tokens: &tokens,
        pos: 0,
        angle,
    };
    let val = parser.parse_expr()?;
    if parser.pos != tokens.len() {
        return Err(CalcError::SyntaxError);
    }
    if !val.is_finite() {
        return Err(CalcError::Overflow);
    }
    Ok(normalize_float(val))
}

struct Parser<'a> {
    tokens: &'a [Token],
    pos: usize,
    angle: AngleUnit,
}

impl Parser<'_> {
    fn peek(&self) -> Option<Token> {
        self.tokens.get(self.pos).copied()
    }

    fn next(&mut self) -> Option<Token> {
        let tok = self.peek()?;
        self.pos += 1;
        Some(tok)
    }

    fn parse_expr(&mut self) -> Result<f64, CalcError> {
        self.parse_add_sub()
    }

    fn parse_add_sub(&mut self) -> Result<f64, CalcError> {
        let mut lhs = self.parse_mul_div()?;
        while let Some(Token::Op(op @ (BinOp::Add | BinOp::Sub))) = self.peek() {
            self.next();
            let rhs = self.parse_mul_div()?;
            lhs = op.apply(lhs, rhs)?;
        }
        Ok(lhs)
    }

    fn parse_mul_div(&mut self) -> Result<f64, CalcError> {
        let mut lhs = self.parse_unary()?;
        while let Some(Token::Op(op @ (BinOp::Mul | BinOp::Div))) = self.peek() {
            self.next();
            let rhs = self.parse_unary()?;
            lhs = op.apply(lhs, rhs)?;
        }
        Ok(lhs)
    }

    fn parse_unary(&mut self) -> Result<f64, CalcError> {
        match self.peek() {
            Some(Token::Op(BinOp::Sub)) => {
                self.next();
                let val = self.parse_unary()?;
                Ok(normalize_float(-val))
            }
            Some(Token::Op(BinOp::Add)) => {
                self.next();
                self.parse_unary()
            }
            _ => self.parse_power(),
        }
    }

    fn parse_power(&mut self) -> Result<f64, CalcError> {
        let base = self.parse_postfix()?;
        if matches!(self.peek(), Some(Token::Op(BinOp::Pow))) {
            self.next();
            let exp = self.parse_unary()?;
            return BinOp::Pow.apply(base, exp);
        }
        Ok(base)
    }

    fn parse_postfix(&mut self) -> Result<f64, CalcError> {
        let mut val = self.parse_primary()?;
        loop {
            match self.peek() {
                Some(Token::Percent) => {
                    self.next();
                    val = normalize_float(val * 0.01);
                }
                Some(Token::Factorial) => {
                    self.next();
                    val = factorial(val)?;
                }
                _ => break,
            }
        }
        Ok(val)
    }

    fn parse_primary(&mut self) -> Result<f64, CalcError> {
        match self.next() {
            Some(Token::Number(n)) => Ok(n),
            Some(Token::LParen) => {
                let val = self.parse_expr()?;
                match self.next() {
                    Some(Token::RParen) => Ok(val),
                    _ => Err(CalcError::SyntaxError),
                }
            }
            Some(Token::Func(func)) => {
                let arg = if matches!(self.peek(), Some(Token::LParen)) {
                    self.next();
                    let inner = self.parse_expr()?;
                    match self.next() {
                        Some(Token::RParen) => inner,
                        _ => return Err(CalcError::SyntaxError),
                    }
                } else {
                    self.parse_unary()?
                };
                func.apply(arg, self.angle)
            }
            _ => Err(CalcError::SyntaxError),
        }
    }
}

fn factorial(x: f64) -> Result<f64, CalcError> {
    if !x.is_finite() || x < 0.0 || (x - x.round()).abs() > 1e-12 {
        return Err(CalcError::DomainError);
    }
    let n = x.round() as u64;
    if n > 170 {
        return Err(CalcError::Overflow);
    }
    let mut acc = 1.0_f64;
    for i in 2..=n {
        acc *= i as f64;
    }
    Ok(acc)
}
