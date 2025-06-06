//! Test parsing real .eas files

#[cfg(test)]
mod test_files {
    use evm_asm_ast::Statement;

    use crate::Parser;

    #[test]
    fn test_parse_example_eas() {
        // Use the 4788asm.eas file from test_data as our example
        let source = include_str!("../test_data/4788asm.eas");

        let parser = Parser::new(&source);
        let result = parser.parse();

        match result {
            Ok(program) => {
                // Verify some expected content
                assert!(!program.statements.is_empty());

                // Count different types of statements
                let mut instructions = 0;
                let mut labels = 0;
                let mut macros = 0;
                let mut pragmas = 0;

                for stmt in &program.statements {
                    match stmt {
                        Statement::Instruction(_) => instructions += 1,
                        Statement::Label(_) => labels += 1,
                        Statement::MacroDefinition(_) => macros += 1,
                        Statement::Pragma(_) => pragmas += 1,
                        _ => {}
                    }
                }

                println!("Parsed 4788asm.eas successfully:");
                println!("  Instructions: {}", instructions);
                println!("  Labels: {}", labels);
                println!("  Macros: {}", macros);
                println!("  Pragmas: {}", pragmas);

                // Should have at least one pragma target
                assert!(pragmas >= 1, "Expected at least one pragma");
                assert!(instructions > 0, "Expected some instructions");
                assert!(labels > 0, "Expected some labels");
            }
            Err(e) => {
                panic!("Failed to parse 4788asm.eas: {}", e);
            }
        }
    }

    #[test]
    fn test_parse_geas_examples() {
        // Test files from the geas repository
        let test_files = [
            ("4788asm example", include_str!("../test_data/4788asm.eas")),
            (
                "Simple operations",
                r#"
                ; Simple test
                push 1
                push 2
                add
                stop
            "#,
            ),
            (
                "Labels and jumps",
                r#"
                start:
                    push 10
                    jump @loop
                loop:
                    push 1
                    sub
                    dup1
                    iszero
                    jumpi @end
                    jump @loop
                end:
                    stop
            "#,
            ),
            (
                "Macros",
                r#"
                #define OWNER_SLOT = 0
                #define %require_owner {
                    caller
                    push OWNER_SLOT
                    sload
                    eq
                    iszero
                    jumpi @revert
                    jump @ok
                  revert:
                    push 0
                    push 0
                    revert
                  ok:
                }
                
                main:
                    %require_owner
                    stop
            "#,
            ),
            (
                "Builtin functions",
                r#"
                push .selector("transfer(address,uint256)")
                push .keccak256("hello")
                push .abs(0 - 100)
                push .address(0x1234567890123456789012345678901234567890)
            "#,
            ),
            (
                "Arithmetic expressions",
                r#"
                #define BASE = 100
                #define MULTIPLIER = 2
                
                push (BASE * MULTIPLIER + 50)
                push ((1 << 8) - 1)
                push (0xff & 0x0f)
            "#,
            ),
            (
                "Include and assemble",
                r#"
                #pragma target "shanghai"
                
                ; Would include another file
                ; #include "helpers.eas"
                
                .deploy:
                    push @.runtime
                    push @.deploy
                    sub
                    dup1
                    push @.deploy
                    push 0
                    codecopy
                    push 0
                    return
                    
                .runtime:
                    ; #assemble "runtime.eas"
                    stop
            "#,
            ),
        ];

        for (name, source) in &test_files {
            println!("\nTesting: {}", name);
            let parser = Parser::new(source);
            match parser.parse() {
                Ok(program) => {
                    println!(
                        "  ✓ Parsed successfully ({} statements)",
                        program.statements.len()
                    );
                }
                Err(e) => {
                    panic!("  ✗ Failed to parse {}: {}", name, e);
                }
            }
        }
    }

    #[test]
    fn test_parse_edge_cases() {
        let edge_cases = [
            ("Empty file", ""),
            ("Only comments", "; Comment 1\n; Comment 2\n"),
            ("Only whitespace", "   \n\n   \t\n"),
            ("Mixed case opcodes", "PUSH 1\nAdd\nSTOP"),
            ("Dotted labels", ".start:\n    push 1\n.end:"),
            ("Complex expressions", "push ((1 + 2) * (3 + 4) << 2)"),
            ("Nested parentheses", "push (((1)))"),
            ("Multiple pragmas", "#pragma target \"berlin\"\n; Code here"),
        ];

        for (name, source) in &edge_cases {
            println!("Testing edge case: {}", name);
            let parser = Parser::new(source);
            let result = parser.parse();

            // All should parse without panicking
            match result {
                Ok(_) => println!("  ✓ Parsed successfully"),
                Err(e) => println!("  ✓ Got expected error: {}", e),
            }
        }
    }

    #[test]
    fn test_parse_errors() {
        let error_cases = [
            (
                "Invalid opcode",
                "push 1\nINVALID_OP\n",
                "Unknown instruction",
            ),
            ("Missing expression", "push\nadd", "requires an argument"),
            (
                "Unclosed brace",
                "#define %test {\n  push 1",
                "Expected '}'",
            ),
            (
                "Invalid label ref",
                "jump @\n",
                "Expected label name after @",
            ),
            (
                "Bad macro param",
                "#define %test($) { }",
                "Expected parameter",
            ),
        ];

        for (name, source, expected_error) in &error_cases {
            println!("Testing error case: {}", name);
            let parser = Parser::new(source);
            let result = parser.parse();

            match result {
                Ok(_) => panic!("Expected parse error for {}, but succeeded", name),
                Err(e) => {
                    let error_msg = e.to_string();
                    assert!(
                        error_msg.contains(expected_error),
                        "Expected error containing '{}', got: {}",
                        expected_error,
                        error_msg
                    );
                    println!("  ✓ Got expected error: {}", error_msg);
                }
            }
        }
    }
}
