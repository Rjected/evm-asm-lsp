use evm_asm_ast::{MacroDefinition, Statement};
use evm_asm_parser::Parser;

#[test]
fn test_comprehensive_geas_features() {
    let source = include_str!("../test_data/geas_comprehensive.eas");
    let parser = Parser::new(source);
    let result = parser.parse();

    assert!(result.is_ok(), "Failed to parse: {:?}", result.err());
    let ast = result.unwrap();

    // Count different types of statements
    let mut expression_macros = 0;
    let mut instruction_macros = 0;
    let mut instructions = 0;
    let mut labels = 0;
    let mut comments = 0;

    for stmt in &ast.statements {
        match stmt {
            Statement::MacroDefinition(MacroDefinition::Expression { .. }) => {
                expression_macros += 1
            }
            Statement::MacroDefinition(MacroDefinition::Instruction { .. }) => {
                instruction_macros += 1
            }
            Statement::Instruction(_) => instructions += 1,
            Statement::Label(_) => labels += 1,
            Statement::Comment(_) => comments += 1,
            _ => {}
        }
    }

    println!("Parsed geas comprehensive test:");
    println!("  Expression macros: {}", expression_macros);
    println!("  Instruction macros: {}", instruction_macros);
    println!("  Instructions: {}", instructions);
    println!("  Labels: {}", labels);
    println!("  Comments: {}", comments);

    // Verify we found the expected counts
    assert!(
        expression_macros >= 8,
        "Expected at least 8 expression macros, found {}",
        expression_macros
    );
    assert!(
        instruction_macros >= 4,
        "Expected at least 4 instruction macros, found {}",
        instruction_macros
    );
    assert!(
        instructions > 20,
        "Expected many instructions, found {}",
        instructions
    );
    assert!(labels >= 5, "Expected at least 5 labels, found {}", labels);
}

#[test]
fn test_erc20_example() {
    let source = r#"
;;; ERC20 Transfer
#pragma target "constantinople"

#define S_transfer = .selector("transfer(address,uint256)")
#define logtopic = .keccak256("Transfer(address,address,uint256)")

#define %match(candidate, label) {
    dup1
    push $candidate
    eq
    push $label
    jumpi
}

main:
    push 0
    calldataload
    push 224
    shr
    %match(S_transfer, @Transfer)
    
    ; Not a transfer, revert
    push 0
    push 0
    revert

Transfer:
    caller
    sload
    push 36
    mload
    dup2
    dup2
    
    ; if amt > from_balance, revert
    gt
    jumpi @FAIL
    
    ; Continue with transfer logic
    stop
    
FAIL:
    push 0
    push 0
    revert
"#;

    let parser = Parser::new(source);
    let result = parser.parse();
    assert!(result.is_ok(), "Failed to parse ERC20: {:?}", result.err());
}

#[test]
fn test_4788_features() {
    let source = r#"
#pragma target "cancun"

;;; Constants from EIP-4788
#define buflen = 93600
#define sysaddr = .address(0xfffffffffffffffffffffffffffffffffffffffe)

;;; Revert macro
#define %do_revert {
    push 0
    push 0
    revert
}

main:
    ; Check caller
    caller
    push sysaddr
    eq
    jumpi @submit
    
    ; Verify calldata size
    push 32
    calldatasize
    eq
    jumpi @loadtime
    %do_revert

loadtime:
    push 0
    calldataload
    dup1
    
    ; Check non-zero
    iszero
    jumpi @throw
    
    ; Ring buffer logic
    push buflen
    dup2
    mod
    swap1
    dup2
    sload
    
    ; Verify timestamp match
    eq
    jumpi @loadroot
    %do_revert

loadroot:
    push buflen
    add
    sload
    
    ; Return root
    push 0
    mstore
    push 32
    push 0
    return

submit:
    ; System address submit logic
    stop

throw:
    %do_revert
"#;

    let parser = Parser::new(source);
    let result = parser.parse();
    assert!(result.is_ok(), "Failed to parse 4788: {:?}", result.err());
}

#[test]
fn test_complex_expressions() {
    let test_cases = vec![
        // Basic arithmetic
        ("push 10 + 20", true),
        ("push 100 - 50", true),
        ("push 5 * 6", true),
        ("push 100 / 10", true),
        ("push 17 % 5", true),
        // Bit operations
        ("push 1 << 8", true),
        ("push 256 >> 4", true),
        ("push 0xff & 0x0f", true),
        ("push 0xf0 | 0x0f", true),
        ("push 0xff ^ 0xaa", true),
        // Complex expressions
        ("push ((1 + 2) * 3)", true),
        ("push (10 + 20) * (30 - 10)", true),
        ("push (0xff << 8) & 0xff00", true),
        // With macros
        ("#define X = 100\npush X + 50", true),
        ("#define add(a,b) = $a + $b\npush add(10, 20)", true),
    ];

    for (source, should_succeed) in test_cases {
        let parser = Parser::new(source);
        let result = parser.parse();

        if should_succeed {
            assert!(
                result.is_ok(),
                "Failed to parse '{}': {:?}",
                source,
                result.err()
            );
        } else {
            assert!(result.is_err(), "Expected '{}' to fail parsing", source);
        }
    }
}

#[test]
fn test_builtin_functions() {
    let builtins = vec![
        (".abs(-100)", Some("100")),
        (".selector(\"transfer(address,uint256)\")", None), // Can't easily predict
        (".keccak256(\"data\")", None),                     // Can't easily predict
        (".sha256(\"data\")", None),                        // Can't easily predict
        (".address(0x658bdf435d810c91414ec09147daa6db62406379)", None),
    ];

    for (expr, _expected) in builtins {
        let source = format!("#define TEST = {}", expr);
        let parser = Parser::new(&source);
        let result = parser.parse();
        assert!(
            result.is_ok(),
            "Failed to parse builtin {}: {:?}",
            expr,
            result.err()
        );
    }
}

#[test]
fn test_instruction_macro_with_labels() {
    let source = r#"
#define %complex_macro {
    ; Local label in macro
  .check:
    dup1
    iszero
    jumpi @.revert
    
    ; Continue
    jump @.done
    
  .revert:
    push 0
    push 0
    revert
    
  .done:
    ; Exit macro
}

main:
    push 1
    %complex_macro
    stop
"#;

    let parser = Parser::new(source);
    let result = parser.parse();
    assert!(
        result.is_ok(),
        "Failed to parse macro with labels: {:?}",
        result.err()
    );
}
