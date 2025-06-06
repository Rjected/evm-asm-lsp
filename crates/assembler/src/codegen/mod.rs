//! Code generation module

pub mod data;
pub mod instruction;
pub mod push_value;

use ast::{Program, Statement};

use crate::context::AssemblyContext;
use crate::error::AssemblerResult;

/// Generate bytecode from a processed AST
pub fn generate_bytecode(program: &Program, ctx: &mut AssemblyContext) -> AssemblerResult<Vec<u8>> {
    for statement in &program.statements {
        generate_statement(statement, ctx)?;
    }

    Ok(ctx.bytecode.clone())
}

/// Generate bytecode for a single statement
fn generate_statement(stmt: &Statement, ctx: &mut AssemblyContext) -> AssemblerResult<()> {
    match stmt {
        Statement::Instruction(inst) => {
            let bytecode = instruction::encode_instruction(inst, ctx)?;
            ctx.emit(&bytecode);
        }
        Statement::Label(_label) => {
            // Labels don't generate code, they're already resolved
            // The label address was set during the resolution pass
        }
        Statement::Comment(_) => {
            // Comments don't generate code
        }
        Statement::Data(data) => {
            // Raw data is emitted directly
            let bytecode = data::encode_data(data)?;
            ctx.emit(&bytecode);
        }
        _ => {
            // Other statements should have been processed in earlier passes
            // (macros expanded, includes processed, etc.)
        }
    }

    Ok(())
}
