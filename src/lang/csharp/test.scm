; Test-runner attributes on methods.
(
  (method_declaration
    (attribute_list
      (attribute
        name: (identifier) @anno)))
  (#match? @anno "^(Test|TestCase|TestCaseSource|Theory|Fact|TestMethod|DataTestMethod)$")
) @test

; Runner-attributed classes.
(
  (class_declaration
    (attribute_list
      (attribute
        name: (identifier) @anno)))
  (#match? @anno "^(TestClass|TestFixture)$")
) @test
