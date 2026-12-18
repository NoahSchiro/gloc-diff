; JUnit methods: @Test, @ParameterizedTest, @RepeatedTest, @TestFactory,
; @TestTemplate (plain and argument-carrying forms). The whole declaration —
; annotations included — is test code, the way a whole #[cfg(test)] module is
; in Rust.
(
  (function_declaration
    (modifiers
      (annotation
        (user_type) @anno)))
  (#match? @anno "^(Test|ParameterizedTest|RepeatedTest|TestFactory|TestTemplate)$")
) @test

(
  (function_declaration
    (modifiers
      (annotation
        (constructor_invocation
          (user_type) @anno))))
  (#match? @anno "^(Test|ParameterizedTest|RepeatedTest|TestFactory|TestTemplate)$")
) @test

; @Nested test classes: the whole class, helpers included, is test code.
(
  (class_declaration
    (modifiers
      (annotation
        (user_type) @anno)))
  (#match? @anno "^(Nested)$")
) @test
