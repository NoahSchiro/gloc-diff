; XCTest classes.
(
  (class_declaration
    name: (type_identifier) @class_name)
  (#match? @class_name "(Tests|TestCase)$")
) @test

; XCTest strays
(
  (class_declaration
    (inheritance_specifier
      inherits_from: (user_type) @super))
  (#match? @super "^XCTestCase$")
) @test

; Swift Testing: @Test-marked functions and @Suite-marked types.
(
  (function_declaration
    (modifiers
      (attribute
        (user_type) @anno)))
  (#match? @anno "^(Test|Suite)$")
) @test

(
  (class_declaration
    (modifiers
      (attribute
        (user_type) @anno)))
  (#match? @anno "^(Test|Suite)$")
) @test
