; `#[cfg(test)]` module: the whole module is test code.
(
  (attribute_item) @attr
  .
  (attribute_item)*
  .
  (mod_item) @test
  (#match? @attr "^#\\[\\s*cfg\\s*\\(\\s*test\\s*\\)\\s*\\]$")
)

; Test function: the whole function is test code. Matches things such as plain
; `#[test]`, `#[tokio::test]`, `#[actix_rt::test]`.
(
  (attribute_item
    (attribute
      [
        (identifier) @attr
        (scoped_identifier) @attr
      ]))
  .
  (attribute_item)*
  .
  (function_item) @test
  (#match? @attr "^(\\w+::)*test$")
)
