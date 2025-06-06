//! Include and assemble directive processing

use std::collections::HashSet;
use std::fs;

use evm_asm_ast::{Program, Statement};
use evm_asm_parser::Parser;

use crate::context::AssemblyContext;
use crate::error::{AssemblerError, AssemblerResult};
use crate::Assembler;

/// Process all include and assemble directives in a program
pub fn process_includes(
    program: &mut Program,
    ctx: &mut AssemblyContext,
    depth: usize,
) -> AssemblerResult<()> {
    const MAX_INCLUDE_DEPTH: usize = 128;

    if depth >= MAX_INCLUDE_DEPTH {
        return Err(AssemblerError::IncludeNotFound(
            "Include depth limit exceeded".to_string(),
        ));
    }

    let mut expanded_statements = Vec::new();
    let mut included_files = HashSet::new();

    for stmt in &program.statements {
        match stmt {
            Statement::Include(include) => {
                let path = ctx
                    .resolve_include(&include.path)
                    .ok_or_else(|| AssemblerError::IncludeNotFound(include.path.clone()))?;

                // Prevent circular includes
                if included_files.contains(&path) {
                    return Err(AssemblerError::IncludeNotFound(format!(
                        "Circular include detected: {}",
                        path.display()
                    )));
                }
                included_files.insert(path.clone());

                // Read and parse the included file
                let source = fs::read_to_string(&path).map_err(|e| {
                    AssemblerError::IncludeNotFound(format!("{}: {}", path.display(), e))
                })?;

                let parser = Parser::new(&source);
                let mut included_program = parser.parse()?;

                // Save current file context
                let prev_file = ctx.current_file.clone();
                ctx.current_file = Some(path);

                // Recursively process includes in the included file
                process_includes(&mut included_program, ctx, depth + 1)?;

                // Restore file context
                ctx.current_file = prev_file;

                // Add the included statements
                expanded_statements.extend(included_program.statements);
            }

            Statement::Assemble(assemble) => {
                let path = ctx
                    .resolve_include(&assemble.path)
                    .ok_or_else(|| AssemblerError::IncludeNotFound(assemble.path.clone()))?;

                // Read the file to assemble
                let source = fs::read_to_string(&path).map_err(|e| {
                    AssemblerError::IncludeNotFound(format!("{}: {}", path.display(), e))
                })?;

                // Create a new assembler for the sub-assembly
                let mut sub_assembler = Assembler::new();
                sub_assembler.set_target_fork(ctx.target_fork);

                // Add the same include paths
                for include_path in &ctx.include_paths {
                    sub_assembler.add_include_path(include_path.clone());
                }

                // Also add the directory of the assembled file
                if let Some(parent) = path.parent() {
                    sub_assembler.add_include_path(parent.to_path_buf());
                }

                // Assemble the file
                let bytecode = sub_assembler.assemble(&source).map_err(|e| {
                    AssemblerError::IncludeNotFound(format!(
                        "Failed to assemble {}: {}",
                        path.display(),
                        e
                    ))
                })?;

                // Add the assembled bytecode as raw data
                expanded_statements.push(Statement::Data(bytecode));
            }

            _ => {
                expanded_statements.push(stmt.clone());
            }
        }
    }

    program.statements = expanded_statements;
    Ok(())
}
