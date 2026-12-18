//! The Kotlin language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The Kotlin language
pub static LANG: Lang = Lang {
    name: "kotlin",
    extensions: &["kt", "kts"],
    test_globs: &[
        "**/src/test/kotlin/**",
        "**/src/test/java/**",
        "**/Test*.kt",
        "**/*Test.kt",
        "**/*Tests.kt",
        "**/*TestCase.kt",
        "**/*IT.kt",
    ],
    grammar: Some(Grammar {
        language: || arborium_kotlin::language().into(),
        comment_query: include_str!("comment.scm"),
        test_query: Some(include_str!("test.scm")),
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the kotlin grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("kotlin has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn test_globs_cover_gradle_layout_and_junit_names() {
        assert!(LANG.is_test_path("src/test/kotlin/demo/GreeterTest.kt"));
        assert!(LANG.is_test_path("backend/src/test/kotlin/demo/GreeterTest.kt"));
        // Mixed Java/Kotlin projects put Kotlin tests in the Java source set.
        assert!(LANG.is_test_path("src/test/java/demo/GreeterTest.kt"));
        assert!(LANG.is_test_path("src/main/kotlin/demo/TestUtils.kt"));
        assert!(LANG.is_test_path("src/main/kotlin/demo/GreeterTests.kt"));
        assert!(LANG.is_test_path("src/main/kotlin/demo/GreeterTestCase.kt"));
        assert!(LANG.is_test_path("src/main/kotlin/demo/GreeterIT.kt"));
        assert!(!LANG.is_test_path("src/main/kotlin/demo/Greeter.kt"));
        assert!(!LANG.is_test_path("src/main/kotlin/demo/Contest.kt"));
        assert!(!LANG.is_test_path("src/main/kotlin/demo/Latest.kt"));
    }

    #[test]
    fn line_block_doc_and_shebang_comments_are_comment_lines() {
        let text = concat!(
            "// line\n",                    // comment
            "/* block\n",                   // comment
            "   ends */\n",                 // comment
            "/** KDoc. */\n",               // comment
            "fun one() = 1\n",              // code
            "val note = 1 // note\n",       // code: trailing comment
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Comment,
                LineClass::Comment,
                LineClass::Comment,
                LineClass::Comment,
                LineClass::Code,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn comment_markers_inside_strings_stay_code() {
        let text = "val s = \"// not a comment\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "val x = 1 // note\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn junit_annotated_functions_are_test_lines() {
        let text = concat!(
            "class A {\n",                                  // code
            "    @Test\n",                                  // test
            "    fun greets() {\n",                         // test
            "        assertEquals(2, 1 + 1)\n",             // test
            "    }\n",                                      // test
            "    @Test(timeout = 100)\n",                   // test
            "    fun greetsQuickly() {}\n",                 // test
            "    @ParameterizedTest\n",                     // test
            "    @ValueSource(strings = [\"x\"])\n",        // test
            "    fun greetsEach(name: String) {}\n",        // test
            "}\n",                                          // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn nested_test_classes_are_test_lines() {
        let text = concat!(
            "class A {\n",                 // code
            "    @Nested\n",               // test
            "    inner class WhenEmpty {\n",  // test
            "        fun helper() {}\n",   // test
            "        @Test\n",             // test
            "        fun isEmpty() {}\n",  // test
            "    }\n",                     // test
            "}\n",                         // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn other_annotations_are_code() {
        let text = concat!(
            "class A {\n",                       // code
            "    @Deprecated(\"old\")\n",        // code
            "    fun old() = 1\n",               // code
            "    @Suppress(\"unused\")\n",       // code
            "    fun hidden() = 2\n",            // code
            "}\n",                               // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
            ]
        );
    }
}
