//! The Objective-C language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The Objective-C language
pub static LANG: Lang = Lang {
    name: "objc",
    extensions: &["m"],
    test_globs: &[
        "**/*Tests.m",
        "**/*TestCase.m",
        "**/*Test.m",
        "**/*Tests/**",
    ],
    grammar: Some(Grammar {
        language: || tree_sitter_objc::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: Some(include_str!("test.scm")),
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the objc grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("objc has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn test_globs_cover_xcode_layouts() {
        // Xcode test target directories, helpers included.
        assert!(LANG.is_test_path("MyAppTests/GreetingTests.m"));
        assert!(LANG.is_test_path("MyAppUITests/RotationUITests.m"));
        assert!(LANG.is_test_path("vendor/MyAppTests/Helpers.m"));
        // Test files named anywhere.
        assert!(LANG.is_test_path("Sources/App/GreetingTests.m"));
        assert!(LANG.is_test_path("Sources/App/GreetingTestCase.m"));
        assert!(LANG.is_test_path("Sources/App/GreetingTest.m"));
        assert!(!LANG.is_test_path("Sources/App/Greeting.m"));
        assert!(!LANG.is_test_path("Sources/App/Contest.m"));
    }

    #[test]
    fn line_block_and_doc_comments_are_comment_lines() {
        let text = concat!(
            "// line\n",                // comment
            "/* block\n",               // comment
            "   ends */\n",             // comment
            "/** doc */\n",             // comment
            "#import \"App.h\"\n",      // code
            "int x = 1; // trailing\n", // code: trailing comment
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
        let text = "NSString *s = @\"// not a comment\";\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "int x = 1; // note\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn xctest_classes_are_test_lines() {
        let text = concat!(
            "#import <XCTest/XCTest.h>\n",               // code
            "\n",                                        // blank
            "@interface GreeterTests : XCTestCase\n",    // test
            "@end\n",                                    // test
            "\n",                                        // blank
            "@implementation GreeterTests\n",            // test
            "- (void)testGreets {\n",                    // test
            "    XCTAssertEqual([g greet], @\"hi\");\n", // test
            "}\n",                                       // test
            "- (void)helper {}\n",                       // test
            "@end\n",                                    // test
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
                LineClass::Test,
                LineClass::Test,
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
            "@implementation LoginChecks : XCTestCase\n", // test
            "- (void)testLogin {}\n",                     // test
            "@end\n",                                     // test
        );
        assert_eq!(
            classes(text),
            vec![LineClass::Test, LineClass::Test, LineClass::Test]
        );
    }

    #[test]
    fn test_prefixed_methods_outside_test_classes_are_code() {
        let text = concat!(
            "@interface Card : NSObject\n",          // code
            "- (BOOL)testEnabled;\n",                // code
            "@end\n",                                // code
            "@implementation Card\n",                // code
            "- (BOOL)testEnabled { return YES; }\n", // code: not run by XCTest
            "@end\n",                                // code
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
