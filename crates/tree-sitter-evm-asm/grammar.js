module.exports = grammar({
  name: 'evm_asm',

  extras: $ => [
    /\s/,
    $.comment,
  ],

  word: $ => $.identifier,

  conflicts: $ => [
    [$.instruction, $.statement],
  ],

  rules: {
    source_file: $ => repeat($.statement),

    statement: $ => choice(
      $.instruction,
      $.push_instruction,
      $.label,
      $.macro_definition,
      $.macro_invocation,
      $.directive,
    ),

    // Comments
    comment: $ => token(seq(';', /.*/)),

    // Instructions (opcodes)
    instruction: $ => prec.left(1, seq(
      $.opcode,
      optional(field('argument', $.expression)),
    )),

    // Push instructions always require an argument
    push_instruction: $ => seq(
      /push(3[0-2]|2[0-9]|1[0-9]|[0-9])?/i,
      field('argument', $.expression),
    ),

    opcode: $ => token(choice(
      // Stack operations
      /stop/i,
      /add/i,
      /mul/i,
      /sub/i,
      /div/i,
      /sdiv/i,
      /mod/i,
      /smod/i,
      /addmod/i,
      /mulmod/i,
      /exp/i,
      /signextend/i,
      
      // Comparison & bitwise logic
      /lt/i,
      /gt/i,
      /slt/i,
      /sgt/i,
      /eq/i,
      /iszero/i,
      /and/i,
      /or/i,
      /xor/i,
      /not/i,
      /byte/i,
      /shl/i,
      /shr/i,
      /sar/i,
      
      // Memory operations
      /mload/i,
      /mstore8?/i,
      /msize/i,
      
      // Storage operations
      /sload/i,
      /sstore/i,
      
      // Context operations
      /address/i,
      /balance/i,
      /origin/i,
      /caller/i,
      /callvalue/i,
      /calldataload/i,
      /calldatasize/i,
      /calldatacopy/i,
      /codesize/i,
      /codecopy/i,
      /gasprice/i,
      /extcodesize/i,
      /extcodecopy/i,
      /returndatasize/i,
      /returndatacopy/i,
      /extcodehash/i,
      /selfbalance/i,
      /basefee/i,
      /blobhash/i,
      /blobbasefee/i,
      
      // Block operations
      /blockhash/i,
      /coinbase/i,
      /timestamp/i,
      /number/i,
      /difficulty/i,
      /random/i,
      /prevrandao/i,
      /gaslimit/i,
      /chainid/i,
      
      // Stack, memory, storage and flow operations
      /pop/i,
      /dup(1[0-6]|[1-9])/i,
      /swap(1[0-6]|[1-9])/i,
      
      // Control flow
      /jump/i,
      /jumpi/i,
      /pc/i,
      /gas/i,
      /jumpdest/i,
      
      // System operations
      /create2?/i,
      /call/i,
      /callcode/i,
      /return/i,
      /delegatecall/i,
      /staticcall/i,
      /revert/i,
      /invalid/i,
      /selfdestruct/i,
      
      // Logging
      /log[0-4]/i,
      
      // Transient storage (EIP-1153)
      /tload/i,
      /tstore/i,
    )),

    // Labels
    label: $ => seq(
      optional('.'),
      field('name', $.identifier),
      ':',
    ),

    // Label reference
    label_ref: $ => seq('@', optional('.'), $.identifier),

    // Macro definitions
    macro_definition: $ => choice(
      $.expression_macro,
      $.instruction_macro,
    ),

    expression_macro: $ => seq(
      '#define',
      field('name', $.identifier),
      field('params', optional($.parameter_list)),
      '=',
      field('body', $.expression),
    ),

    instruction_macro: $ => seq(
      '#define',
      '%',
      field('name', $.identifier),
      field('params', optional($.parameter_list)),
      '{',
      field('body', repeat($.statement)),
      '}',
    ),

    parameter_list: $ => seq(
      '(',
      optional(seq(
        $.identifier,
        repeat(seq(',', $.identifier)),
      )),
      ')',
    ),

    // Macro invocation
    macro_invocation: $ => seq(
      '%',
      field('name', $.identifier),
      field('args', optional($.argument_list)),
    ),

    argument_list: $ => seq(
      '(',
      optional(seq(
        $.expression,
        repeat(seq(',', $.expression)),
      )),
      ')',
    ),

    // Directives
    directive: $ => choice(
      $.include_directive,
      $.assemble_directive,
      $.pragma_directive,
    ),

    include_directive: $ => seq(
      '#include',
      $.string,
    ),

    assemble_directive: $ => seq(
      '#assemble',
      $.string,
    ),

    pragma_directive: $ => seq(
      '#pragma',
      $.identifier,
      $.string,
    ),

    // Expressions
    expression: $ => choice(
      $.number,
      $.string,
      $.identifier,
      $.label_ref,
      $.parameter_ref,
      $.binary_expression,
      $.function_call,
    ),

    binary_expression: $ => prec.left(2, seq(
      $.expression,
      choice('+', '-', '*', '/', '%', '<<', '>>', '&', '|', '^'),
      $.expression,
    )),

    function_call: $ => seq(
      '.',
      field('function', $.identifier),
      '(',
      optional(seq(
        $.expression,
        repeat(seq(',', $.expression)),
      )),
      ')',
    ),

    parameter_ref: $ => seq('$', $.identifier),

    // Literals
    number: $ => choice(
      /0x[0-9a-fA-F]+/,
      /0X[0-9a-fA-F]+/,
      /[0-9]+/,
    ),

    string: $ => seq(
      '"',
      repeat(choice(
        /[^"\\]/,
        /\\./,
      )),
      '"',
    ),

    identifier: $ => /[a-zA-Z_][a-zA-Z0-9_]*/,
  }
});