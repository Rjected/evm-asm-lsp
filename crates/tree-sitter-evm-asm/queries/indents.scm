; Indent inside macro bodies
(instruction_macro
  "{" @indent
  "}" @outdent)

; Align to opening delimiter
(parameter_list
  "(" @align
  ")" @align)

(argument_list
  "(" @align
  ")" @align)