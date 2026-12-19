; JUnit and TestNG methods.
(
  (method_declaration
    (annotation
      name: (qualified_name (identifier) @anno)))
  (#match? @anno "^(Test|ParameterizedTest|RepeatedTest|TestFactory|TestTemplate)$")
) @test

; Spock specifications.
(
  (class_declaration
    (superclass
      (type_identifier) @super))
  (#match? @super "^Specification$")
) @test
