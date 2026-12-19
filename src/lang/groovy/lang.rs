//! The Groovy language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The Groovy language
pub static LANG: Lang = Lang {
    name: "groovy",
    extensions: &["groovy", "gradle"],
    test_globs: &[
        "**/src/test/groovy/**",
        "**/*Test.groovy",
        "**/*Tests.groovy",
        "**/*Spec.groovy",
        "**/*IT.groovy",
    ],
    grammar: Some(Grammar {
        language: || dekobon_tree_sitter_groovy::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: Some(include_str!("test.scm")),
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the groovy grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("groovy has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn test_globs_cover_gradle_and_spock_layouts() {
        // Maven/Gradle test sources.
        assert!(LANG.is_test_path("src/test/groovy/demo/MathSpec.groovy"));
        assert!(LANG.is_test_path("backend/src/test/groovy/demo/MathSpec.groovy"));
        // Spock and JUnit naming conventions anywhere.
        assert!(LANG.is_test_path("src/main/groovy/demo/MathSpec.groovy"));
        assert!(LANG.is_test_path("src/main/groovy/demo/MathTests.groovy"));
        assert!(LANG.is_test_path("src/main/groovy/demo/MathTest.groovy"));
        assert!(LANG.is_test_path("src/main/groovy/demo/AppIT.groovy"));
        assert!(!LANG.is_test_path("src/main/groovy/demo/Math.groovy"));
        assert!(!LANG.is_test_path("src/main/groovy/demo/Latest.groovy"));
    }

    #[test]
    fn line_block_and_doc_comments_are_comment_lines() {
        let text = concat!(
            "// line\n",               // comment
            "/* block\n",              // comment
            "   ends */\n",            // comment
            "/** GroovyDoc. */\n",     // comment
            "def x = 1\n",             // code
            "def y = 2 // trailing\n", // code: trailing comment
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
        let text = "def s = \"// not a comment\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "def x = 1 // note\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn spock_specifications_are_test_lines() {
        let text = concat!(
            "import spock.lang.Specification\n",        // code
            "\n",                                       // blank
            "class MathSpec extends Specification {\n", // test
            "\n",                                       // blank
            "    def \"adds two numbers\"() {\n",       // test
            "        expect:\n",                        // test
            "        add(1, 1) == 2\n",                 // test
            "    }\n",                                  // test
            "\n",                                       // blank
            "    def helper() {\n",                     // test
            "        return 1\n",                       // test
            "    }\n",                                  // test
            "}\n",                                      // test
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
            ]
        );
    }

    #[test]
    fn junit_methods_are_test_lines() {
        let text = concat!(
            "import org.junit.Test\n",         // code
            "\n",                              // blank
            "class MathTests {\n",             // code
            "\n",                              // blank
            "    @Test\n",                     // test
            "    void adds() {\n",             // test
            "        assert add(1, 1) == 2\n", // test
            "    }\n",                         // test
            "\n",                              // blank
            "    @Test(timeout = 100L)\n",     // test
            "    void addsQuickly() {}\n",     // test
            "}\n",                             // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
                LineClass::Code,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn non_test_annotations_are_code() {
        let text = concat!(
            "@Singleton\n",                         // code
            "class Card {\n",                       // code
            "    @Deprecated\n",                    // code
            "    boolean testEnabled() { true }\n", // code: not run by any runner
            "}\n",                                  // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
            ]
        );
    }
}
