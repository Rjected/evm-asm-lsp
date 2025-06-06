; Comments
(comment) @comment

; Opcodes
(opcode) @keyword
(push_instruction) @keyword

; Labels
(label) @label
(label_ref) @label

; Macros
(expression_macro 
  name: (identifier) @function.macro)
(instruction_macro 
  "%" @punctuation.special
  name: (identifier) @function.macro)
(macro_invocation 
  "%" @punctuation.special
  name: (identifier) @function.macro)

; Parameters
(parameter_ref) @variable.parameter
(parameter_list (identifier) @variable.parameter)

; Directives
[
  "#define"
  "#include"
  "#assemble"
  "#pragma"
] @keyword.directive

; Built-in functions
(function_call
  "." @punctuation.delimiter
  function: (identifier) @function.builtin)

; Literals
(number) @constant.numeric
(string) @string

; Identifiers (constants)
(expression_macro 
  name: (identifier) @constant
  !params)

; Operators
[
  "+"
  "-"
  "*"
  "/"
  "%"
  "<<"
  ">>"
  "&"
  "|"
  "^"
] @operator

; Punctuation
[
  "("
  ")"
  "{"
  "}"
  ","
  ":"
  "="
] @punctuation.delimiter

; Special punctuation
[
  "@"
  "$"
  "."
  "%"
] @punctuation.special