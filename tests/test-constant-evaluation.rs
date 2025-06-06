use evm_asm_analysis::evaluate_constants;
use evm_asm_parser::Parser;

fn main() {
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
    
    println!("Evaluated constants:");
    for (name, value) in &constants {
        println!("  {} = {}", name, value.to_display_string());
    }
}