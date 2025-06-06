; Scopes
(instruction_macro) @scope

; Definitions
(label
  name: (identifier) @definition.label)

(expression_macro
  name: (identifier) @definition.constant)

(instruction_macro
  name: (identifier) @definition.macro)

(parameter_list
  (identifier) @definition.parameter)

; References
(label_ref
  (identifier) @reference.label)

(identifier) @reference
(parameter_ref
  (identifier) @reference.parameter)