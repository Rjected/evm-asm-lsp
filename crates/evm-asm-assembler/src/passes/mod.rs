//! Assembly passes

pub mod include_processing;
pub mod label_resolution;
pub mod macro_expansion;

use evm_asm_ast::Program;

use crate::context::AssemblyContext;
use crate::error::AssemblerResult;

/// Run all assembly passes on a program
pub fn run_passes(program: &mut Program, ctx: &mut AssemblyContext) -> AssemblerResult<()> {
    // 1. Process includes and assembles first (they may contain macros)
    include_processing::process_includes(program, ctx, 0)?;

    // 2. Expand macros
    macro_expansion::expand_macros(program, ctx)?;

    // 3. Resolve labels
    label_resolution::resolve_labels(program, ctx)?;

    Ok(())
}
