//! Expression evaluator for computing constant values

use std::collections::HashMap;

use evm_asm_ast::{BinaryOperator, Expression, MacroDefinition, Program, Statement};

/// Represents a computed value
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    /// A numeric value
    Number(i128),
    /// A string value
    String(String),
    /// An unresolved identifier
    Unresolved(String),
}

impl Value {
    /// Convert to a display string
    pub fn to_display_string(&self) -> String {
        match self {
            Value::Number(n) => {
                if *n >= 0 {
                    format!("0x{:x}", n)
                } else {
                    format!("-0x{:x}", -n)
                }
            }
            Value::String(s) => format!("\"{}\"", s),
            Value::Unresolved(name) => format!("<unresolved: {}>", name),
        }
    }
}

/// Evaluates constant expressions
#[derive(Default)]
pub struct ExpressionEvaluator {
    /// Map of constant names to their values
    constants: HashMap<String, Value>,
}

impl ExpressionEvaluator {
    /// Create a new evaluator
    pub fn new() -> Self {
        Self {
            constants: HashMap::new(),
        }
    }

    /// Build the evaluator from a program
    pub fn from_program(program: &Program) -> Self {
        let mut evaluator = Self::new();

        // First pass: collect all expression macros
        for stmt in &program.statements {
            if let Statement::MacroDefinition(MacroDefinition::Expression {
                name,
                params,
                body,
                ..
            }) = stmt
            {
                // Only evaluate parameterless expression macros as constants
                if params.is_empty() {
                    evaluator.add_constant(name.clone(), body.clone());
                }
            }
        }

        // Resolve all constants (multiple passes for dependencies)
        evaluator.resolve_all();

        evaluator
    }

    /// Add a constant definition
    fn add_constant(&mut self, name: String, _expr: Expression) {
        // Initially store as unresolved
        self.constants.insert(name.clone(), Value::Unresolved(name));
        // We'll resolve in a separate pass
    }

    /// Resolve all constants
    fn resolve_all(&mut self) {
        // Collect expressions to evaluate
        let mut to_evaluate: Vec<(String, Expression)> = Vec::new();

        // First, collect all expression macros from the constants map
        for stmt in &self.get_all_statements() {
            if let Statement::MacroDefinition(MacroDefinition::Expression {
                name,
                params,
                body,
                ..
            }) = stmt
            {
                if params.is_empty() {
                    to_evaluate.push((name.clone(), body.clone()));
                }
            }
        }

        // Keep evaluating until we can't make progress
        let mut made_progress = true;
        let max_iterations = 10; // Prevent infinite loops
        let mut iteration = 0;

        while made_progress && iteration < max_iterations {
            made_progress = false;
            iteration += 1;

            for (name, expr) in &to_evaluate {
                if let Value::Unresolved(_) = self
                    .constants
                    .get(name)
                    .unwrap_or(&Value::Unresolved(name.clone()))
                {
                    if let Some(value) = self.evaluate_expression(expr) {
                        self.constants.insert(name.clone(), value);
                        made_progress = true;
                    }
                }
            }
        }
    }

    /// Helper to get all statements (placeholder - in real implementation this would come from the program)
    fn get_all_statements(&self) -> Vec<Statement> {
        Vec::new()
    }

    /// Evaluate an expression
    pub fn evaluate_expression(&self, expr: &Expression) -> Option<Value> {
        match expr {
            Expression::Number(n) => {
                // Parse hex or decimal number
                let value = if n.starts_with("0x") || n.starts_with("0X") {
                    i128::from_str_radix(&n[2..], 16).ok()?
                } else {
                    n.parse::<i128>().ok()?
                };
                Some(Value::Number(value))
            }

            Expression::String(s) => Some(Value::String(s.clone())),

            Expression::Identifier(name) => {
                // Look up the constant
                self.constants.get(name).cloned()
            }

            Expression::BinaryOp { left, op, right } => {
                let left_val = self.evaluate_expression(left)?;
                let right_val = self.evaluate_expression(right)?;

                match (left_val, right_val) {
                    (Value::Number(l), Value::Number(r)) => {
                        let result = match op {
                            BinaryOperator::Add => l.checked_add(r)?,
                            BinaryOperator::Sub => l.checked_sub(r)?,
                            BinaryOperator::Mul => l.checked_mul(r)?,
                            BinaryOperator::Div => {
                                if r == 0 {
                                    return None;
                                }
                                l.checked_div(r)?
                            }
                            BinaryOperator::Mod => {
                                if r == 0 {
                                    return None;
                                }
                                l % r
                            }
                            BinaryOperator::Shl => {
                                if !(0..=127).contains(&r) {
                                    return None;
                                }
                                l.checked_shl(r as u32)?
                            }
                            BinaryOperator::Shr => {
                                if !(0..=127).contains(&r) {
                                    return None;
                                }
                                l.checked_shr(r as u32)?
                            }
                            BinaryOperator::BitAnd => l & r,
                            BinaryOperator::BitOr => l | r,
                            BinaryOperator::BitXor => l ^ r,
                        };
                        Some(Value::Number(result))
                    }
                    _ => None, // Can't evaluate non-numeric operations yet
                }
            }

            Expression::FunctionCall { name, args: _ } => {
                // Handle built-in functions
                match name.as_str() {
                    ".selector" => {
                        // For now, just return unresolved
                        // In the future, we could compute the actual selector
                        Some(Value::Unresolved(".selector(...)".to_string()))
                    }
                    ".keccak256" => {
                        // For now, just return unresolved
                        // In the future, we could compute the actual hash
                        Some(Value::Unresolved(".keccak256(...)".to_string()))
                    }
                    _ => None,
                }
            }

            _ => None, // Other expression types not supported for constant evaluation
        }
    }

    /// Get the computed value of a constant
    pub fn get_constant_value(&self, name: &str) -> Option<&Value> {
        self.constants.get(name)
    }

    /// Get all constants
    pub fn get_all_constants(&self) -> &HashMap<String, Value> {
        &self.constants
    }
}

/// Create an evaluator from a program and evaluate all constants
pub fn evaluate_constants(program: &Program) -> HashMap<String, Value> {
    let mut evaluator = ExpressionEvaluator::new();
    let mut expressions: Vec<(String, Expression)> = Vec::new();

    // Collect all expression macros
    for stmt in &program.statements {
        if let Statement::MacroDefinition(MacroDefinition::Expression {
            name, params, body, ..
        }) = stmt
        {
            if params.is_empty() {
                expressions.push((name.clone(), body.clone()));
            }
        }
    }

    // Evaluate in dependency order (multiple passes)
    let mut made_progress = true;
    let max_iterations = 10;
    let mut iteration = 0;

    while made_progress && iteration < max_iterations {
        made_progress = false;
        iteration += 1;

        for (name, expr) in &expressions {
            if !evaluator.constants.contains_key(name)
                || matches!(evaluator.constants.get(name), Some(Value::Unresolved(_)))
            {
                if let Some(value) = evaluator.evaluate_expression(expr) {
                    evaluator.constants.insert(name.clone(), value);
                    made_progress = true;
                }
            }
        }
    }

    evaluator.constants
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_evaluate_number() {
        let evaluator = ExpressionEvaluator::new();

        // Decimal
        let expr = Expression::Number("42".to_string());
        assert_eq!(
            evaluator.evaluate_expression(&expr),
            Some(Value::Number(42))
        );

        // Hex
        let expr = Expression::Number("0xFF".to_string());
        assert_eq!(
            evaluator.evaluate_expression(&expr),
            Some(Value::Number(255))
        );
    }

    #[test]
    fn test_evaluate_binary_ops() {
        let evaluator = ExpressionEvaluator::new();

        // Addition
        let expr = Expression::BinaryOp {
            left: Box::new(Expression::Number("10".to_string())),
            op: BinaryOperator::Add,
            right: Box::new(Expression::Number("20".to_string())),
        };
        assert_eq!(
            evaluator.evaluate_expression(&expr),
            Some(Value::Number(30))
        );

        // Multiplication
        let expr = Expression::BinaryOp {
            left: Box::new(Expression::Number("5".to_string())),
            op: BinaryOperator::Mul,
            right: Box::new(Expression::Number("6".to_string())),
        };
        assert_eq!(
            evaluator.evaluate_expression(&expr),
            Some(Value::Number(30))
        );

        // Division
        let expr = Expression::BinaryOp {
            left: Box::new(Expression::Number("100".to_string())),
            op: BinaryOperator::Div,
            right: Box::new(Expression::Number("10".to_string())),
        };
        assert_eq!(
            evaluator.evaluate_expression(&expr),
            Some(Value::Number(10))
        );
    }

    #[test]
    fn test_complex_expression() {
        let evaluator = ExpressionEvaluator::new();

        // (10 + 20) * 3
        let expr = Expression::BinaryOp {
            left: Box::new(Expression::BinaryOp {
                left: Box::new(Expression::Number("10".to_string())),
                op: BinaryOperator::Add,
                right: Box::new(Expression::Number("20".to_string())),
            }),
            op: BinaryOperator::Mul,
            right: Box::new(Expression::Number("3".to_string())),
        };
        assert_eq!(
            evaluator.evaluate_expression(&expr),
            Some(Value::Number(90))
        );
    }
}
