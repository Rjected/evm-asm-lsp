//! Tests with actual examples from the geas repository

use evm_asm_parser::Parser;

#[test]
fn test_4788_example() {
    let source = include_str!("../test_data/4788asm.eas");
    let parser = Parser::new(source);
    let result = parser.parse();

    match result {
        Ok(ast) => {
            println!("Successfully parsed 4788asm.eas:");
            println!("  Total statements: {}", ast.statements.len());

            let mut instruction_count = 0;
            let mut macro_count = 0;
            let mut label_count = 0;

            for stmt in &ast.statements {
                match stmt {
                    evm_asm_ast::Statement::Instruction(_) => instruction_count += 1,
                    evm_asm_ast::Statement::MacroDefinition(_) => macro_count += 1,
                    evm_asm_ast::Statement::Label(_) => label_count += 1,
                    _ => {}
                }
            }

            println!("  Instructions: {}", instruction_count);
            println!("  Macros: {}", macro_count);
            println!("  Labels: {}", label_count);

            // Verify we have the expected elements
            assert!(
                macro_count >= 2,
                "Expected at least 2 macros, found {}",
                macro_count
            );
            assert!(
                label_count >= 4,
                "Expected at least 4 labels, found {}",
                label_count
            );
            assert!(
                instruction_count > 40,
                "Expected many instructions, found {}",
                instruction_count
            );
        }
        Err(e) => {
            panic!("Failed to parse 4788asm.eas: {}", e);
        }
    }
}

#[test]
fn test_erc20_parsing() {
    // Test parsing the ERC20 example (without includes)
    let source = include_str!("../test_data/erc20.eas");
    let parser = Parser::new(source);
    let result = parser.parse();

    match result {
        Ok(ast) => {
            println!("Successfully parsed ERC20 example:");
            println!("  Total statements: {}", ast.statements.len());

            let mut instructions = 0;
            let mut macros = 0;
            let mut labels = 0;
            let mut includes = 0;

            for stmt in &ast.statements {
                match stmt {
                    evm_asm_ast::Statement::Instruction(_) => instructions += 1,
                    evm_asm_ast::Statement::MacroDefinition(_) => macros += 1,
                    evm_asm_ast::Statement::Label(_) => labels += 1,
                    evm_asm_ast::Statement::Include(_) => includes += 1,
                    _ => {}
                }
            }

            println!("  Instructions: {}", instructions);
            println!("  Macros: {}", macros);
            println!("  Labels: {}", labels);
            println!("  Includes: {}", includes);

            // Verify we found expected elements
            assert!(macros >= 3, "Expected at least 3 macros, found {}", macros);
            assert!(labels >= 2, "Expected at least 2 labels, found {}", labels);
            assert!(
                instructions > 15,
                "Expected many instructions, found {}",
                instructions
            );
        }
        Err(e) => {
            panic!("Failed to parse ERC20 example: {}", e);
        }
    }
}
