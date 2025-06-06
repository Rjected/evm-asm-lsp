//! Macro expansion pass

use std::collections::HashMap;

use evm_asm_ast::{Expression, MacroDefinition, MacroInvocation, Program, Statement};

use crate::context::AssemblyContext;
use crate::error::{AssemblerError, AssemblerResult};

/// Expand all macros in a program
pub fn expand_macros(program: &mut Program, ctx: &mut AssemblyContext) -> AssemblerResult<()> {
    // First, collect all macro definitions
    for stmt in &program.statements {
        if let Statement::MacroDefinition(macro_def) = stmt {
            ctx.register_macro(macro_def.clone());
        }
    }

    // Then expand all macro invocations
    let mut expanded_statements = Vec::new();
    for stmt in &program.statements {
        match stmt {
            Statement::MacroInvocation(invocation) => {
                let expanded = expand_macro_invocation(invocation, ctx)?;
                expanded_statements.extend(expanded);
            }
            Statement::MacroDefinition(_) => {
                // Keep macro definitions for reference
                expanded_statements.push(stmt.clone());
            }
            _ => {
                expanded_statements.push(stmt.clone());
            }
        }
    }

    program.statements = expanded_statements;
    Ok(())
}

/// Expand a single macro invocation
fn expand_macro_invocation(
    invocation: &MacroInvocation,
    ctx: &mut AssemblyContext,
) -> AssemblerResult<Vec<Statement>> {
    // Check recursion depth
    if ctx.macro_depth >= ctx.max_macro_depth {
        return Err(AssemblerError::CircularMacroExpansion(
            invocation.name.clone(),
        ));
    }

    let macro_def = ctx
        .get_macro(&invocation.name)
        .ok_or_else(|| AssemblerError::MacroNotFound(invocation.name.clone()))?
        .clone();

    ctx.macro_depth += 1;
    let result = match macro_def {
        MacroDefinition::Instruction {
            name, params, body, ..
        } => {
            // Check parameter count
            if params.len() != invocation.args.len() {
                return Err(AssemblerError::ParameterCountMismatch(
                    name,
                    params.len(),
                    invocation.args.len(),
                ));
            }

            // Build parameter map
            let param_map: HashMap<String, Expression> = params
                .into_iter()
                .zip(invocation.args.iter().cloned())
                .collect();

            // Expand the body with parameter substitution
            expand_statements(&body, &param_map, ctx)?
        }
        MacroDefinition::Expression { .. } => {
            // Expression macros shouldn't be invoked as statements
            return Err(AssemblerError::ExpressionEvalError(format!(
                "{} is an expression macro, not an instruction macro",
                invocation.name
            )));
        }
    };
    ctx.macro_depth -= 1;

    Ok(result)
}

/// Expand a list of statements with parameter substitution
fn expand_statements(
    statements: &[Statement],
    params: &HashMap<String, Expression>,
    ctx: &mut AssemblyContext,
) -> AssemblerResult<Vec<Statement>> {
    let mut expanded = Vec::new();

    for stmt in statements {
        match stmt {
            Statement::Instruction(inst) => {
                let mut new_inst = inst.clone();
                if let Some(arg) = &inst.argument {
                    new_inst.argument = Some(substitute_expression(arg, params)?);
                }
                expanded.push(Statement::Instruction(new_inst));
            }
            Statement::MacroInvocation(inv) => {
                // Recursively expand nested macros
                let mut new_inv = inv.clone();
                new_inv.args = inv
                    .args
                    .iter()
                    .map(|arg| substitute_expression(arg, params))
                    .collect::<Result<Vec<_>, _>>()?;

                let nested_expanded = expand_macro_invocation(&new_inv, ctx)?;
                expanded.extend(nested_expanded);
            }
            _ => {
                // Other statements are copied as-is
                expanded.push(stmt.clone());
            }
        }
    }

    Ok(expanded)
}

/// Substitute parameters in an expression
fn substitute_expression(
    expr: &Expression,
    params: &HashMap<String, Expression>,
) -> AssemblerResult<Expression> {
    match expr {
        Expression::ParamRef(name) => params
            .get(name)
            .cloned()
            .ok_or_else(|| AssemblerError::InvalidParameterRef(name.clone())),
        Expression::BinaryOp { left, op, right } => Ok(Expression::BinaryOp {
            left: Box::new(substitute_expression(left, params)?),
            op: *op,
            right: Box::new(substitute_expression(right, params)?),
        }),
        Expression::FunctionCall { name, args } => Ok(Expression::FunctionCall {
            name: name.clone(),
            args: args
                .iter()
                .map(|arg| substitute_expression(arg, params))
                .collect::<Result<Vec<_>, _>>()?,
        }),
        _ => Ok(expr.clone()),
    }
}
