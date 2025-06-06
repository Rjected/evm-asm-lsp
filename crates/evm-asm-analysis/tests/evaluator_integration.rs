use evm_asm_analysis::{evaluate_constants, Value};
use evm_asm_parser::Parser;

#[test]
fn test_constant_evaluation_with_dependencies() {
    let source = r#"
#define MAX_SUPPLY = 1000000
#define FEE = MAX_SUPPLY * 10 / 100
#define BASE = 100
#define MULTIPLIER = 3
#define RESULT = BASE * MULTIPLIER
#define HEX_VALUE = 0xFF
#define SHIFTED = HEX_VALUE << 8
#define A = 10
#define B = 20
#define C = 30
#define COMPLEX = (A + B) * C
"#;

    let parser = Parser::new(source);
    let ast = parser.parse().expect("Failed to parse");
    
    let constants = evaluate_constants(&ast);
    
    // Check MAX_SUPPLY
    assert!(constants.contains_key("MAX_SUPPLY"));
    assert_eq!(constants["MAX_SUPPLY"], Value::Number(1000000));
    
    // Check FEE calculation: 1000000 * 10 / 100 = 100000
    assert!(constants.contains_key("FEE"));
    assert_eq!(constants["FEE"], Value::Number(100000));
    
    // Check RESULT: 100 * 3 = 300
    assert!(constants.contains_key("RESULT"));
    assert_eq!(constants["RESULT"], Value::Number(300));
    
    // Check SHIFTED: 0xFF << 8 = 0xFF00
    assert!(constants.contains_key("SHIFTED"));
    assert_eq!(constants["SHIFTED"], Value::Number(0xFF00));
    
    // Check COMPLEX: (10 + 20) * 30 = 900
    assert!(constants.contains_key("COMPLEX"));
    assert_eq!(constants["COMPLEX"], Value::Number(900));
    
    println!("All constant evaluations passed!");
    println!("\nEvaluated constants:");
    for (name, value) in &constants {
        println!("  {} = {}", name, value.to_display_string());
    }
}