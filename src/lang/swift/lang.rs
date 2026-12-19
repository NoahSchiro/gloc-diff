//! The Swift language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The Swift language
pub static LANG: Lang = Lang {
    name: "swift",
    extensions: &["swift"],
    test_globs: &[
        "**/Tests/**",
        "**/*Tests.swift",
        "**/*TestCase.swift",
        "**/*Test.swift",
    ],
    grammar: Some(Grammar {
        language: || tree_sitter_swift::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: Some(include_str!("test.scm")),
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the swift grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("swift has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn test_globs_cover_swiftpm_and_xcode_layouts() {
        // SwiftPM test targets.
        assert!(LANG.is_test_path("Tests/AppTests/GreetingTests.swift"));
        assert!(LANG.is_test_path("vendor/pkg/Tests/AppTests/GreetingTests.swift"));
        // Xcode test files, by directory or by name.
        assert!(LANG.is_test_path("AppTests/GreetingTests.swift"));
        assert!(LANG.is_test_path("Sources/App/GreetingTests.swift"));
        assert!(LANG.is_test_path("Sources/App/GreetingTestCase.swift"));
        assert!(LANG.is_test_path("Sources/App/GreetingTest.swift"));
        assert!(!LANG.is_test_path("Sources/App/Greeting.swift"));
        assert!(!LANG.is_test_path("Sources/App/Contest.swift"));
    }

    #[test]
    fn line_block_and_doc_comments_are_comment_lines() {
        let text = concat!(
            "// line\n",               // comment
            "/* block\n",              // comment
            "   ends */\n",            // comment
            "/** doc block. */\n",     // comment
            "/// doc line\n",          // comment
            "let n = 1\n",             // code
            "let m = 2 // trailing\n", // code: trailing comment
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Comment,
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
        let text = "let s = \"// not a comment\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "let x = 1 // note\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn xctest_classes_are_test_lines() {
        let text = concat!(
            "import XCTest\n",                           // code
            "\n",                                        // blank
            "final class GreeterTests: XCTestCase {\n",  // test
            "    func testGreets() {\n",                 // test
            "        XCTAssertEqual(greet(), \"hi\")\n", // test
            "    }\n",                                   // test
            "    func helper() {}\n",                    // test
            "}\n",                                       // test
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
            ]
        );
    }

    #[test]
    fn misnamed_xctestcase_subclasses_are_test_lines() {
        let text = concat!(
            "final class LoginChecks: XCTestCase {\n", // test
            "    func testLogin() {}\n",               // test
            "}\n",                                     // test
        );
        assert_eq!(
            classes(text),
            vec![LineClass::Test, LineClass::Test, LineClass::Test]
        );
    }

    #[test]
    fn swift_testing_suites_and_tests_are_test_lines() {
        let text = concat!(
            "import Testing\n",                         // code
            "\n",                                       // blank
            "@Suite(.serialized)\n",                    // test
            "struct Flow {\n",                          // test
            "    @Test\n",                              // test
            "    func runs() {\n",                      // test
            "        #expect(1 + 1 == 2)\n",            // test
            "    }\n",                                  // test
            "    @Test(\"adds\", arguments: [1, 2])\n", // test
            "    func adds(a: Int) {}\n",               // test
            "}\n",                                      // test
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
            ]
        );
    }

    #[test]
    fn non_test_annotations_and_names_are_code() {
        let text = concat!(
            "@testable import App\n",                       // code
            "\n",                                           // blank
            "@MainActor\n",                                 // code
            "class Card: ObservableObject {\n",             // code
            "    @Published var name = \"\"\n",             // code
            "    func testEnabled() -> Bool { true }\n",    // code: not run by XCTest
            "    func testEverything() -> Bool { true }\n", // code: ditto
            "}\n",                                          // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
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
