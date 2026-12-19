(
  (function_call
    name: (identifier) @call_name)
  (#match? @call_name "^(describe|it|context|specify)$")
) @test

(
  (function_declaration
    name: (identifier) @fn_name)
  (#match? @fn_name "^test(_|[A-Z])")
) @test

(
  (function_declaration
    name: (method_index_expression
      method: (identifier) @fn_name))
  (#match? @fn_name "^test(_|[A-Z])")
) @test
