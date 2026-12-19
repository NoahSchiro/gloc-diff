; XCTest classes: the whole class.
(
  (class_implementation
    . (identifier) @class_name)
  (#match? @class_name "(Tests|TestCase)$")
) @test

(
  (class_interface
    . (identifier) @class_name)
  (#match? @class_name "(Tests|TestCase)$")
) @test

; XCTest strays.
(
  (class_implementation
    superclass: (identifier) @super)
  (#match? @super "^(XCTestCase|SenTestCase)$")
) @test

(
  (class_interface
    superclass: (identifier) @super)
  (#match? @super "^(XCTestCase|SenTestCase)$")
) @test
