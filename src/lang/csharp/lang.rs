//! The C# language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The C# language
pub static LANG: Lang = Lang {
    name: "csharp",
    extensions: &["cs"],
    test_globs: &["**/*Tests.cs", "**/*Test.cs", "**/*Tests/**", "**/tests/**"],
    grammar: Some(Grammar {
        language: || tree_sitter_c_sharp::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: Some(include_str!("test.scm")),
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the c-sharp grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("csharp has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn test_globs_cover_dotnet_layouts() {
        // Test project files, named anywhere or gathered under tests/.
        assert!(LANG.is_test_path("tests/App.Tests/MathTests.cs"));
        assert!(LANG.is_test_path("src/App.Tests/MathTests.cs"));
        assert!(LANG.is_test_path("src/App.Tests/TestData.cs"));
        assert!(LANG.is_test_path("src/MathTest.cs"));
        assert!(!LANG.is_test_path("src/Math.cs"));
        assert!(!LANG.is_test_path("src/Contest.cs"));
    }

    #[test]
    fn line_block_and_doc_comments_are_comment_lines() {
        let text = concat!(
            "// line\n",                     // comment
            "/* block\n",                    // comment
            "   ends */\n",                  // comment
            "/// <summary>Doc.</summary>\n", // comment
            "var x = 1;\n",                  // code
            "var y = 2; // trailing\n",      // code: trailing comment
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
        let text = "var s = \"// not a comment\";\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "var x = 1; // note\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn xunit_methods_are_test_lines() {
        let text = concat!(
            "using Xunit;\n",                    // code
            "\n",                                // blank
            "public class MathTests\n",          // code
            "{\n",                               // code
            "    [Fact]\n",                      // test
            "    public void Adds()\n",          // test
            "    {\n",                           // test
            "        Assert.Equal(2, 1 + 1);\n", // test
            "    }\n",                           // test
            "\n",                                // blank
            "    [Theory]\n",                    // test
            "    [InlineData(1)]\n",             // test
            "    [InlineData(2)]\n",             // test
            "    public void AddsEach(int a)\n", // test
            "    { }\n",                         // test
            "}\n",                               // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Blank,
                LineClass::Code,
                LineClass::Code,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Blank,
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
    fn runner_attributed_classes_are_test_lines() {
        let text = concat!(
            "[TestClass]\n",                  // test
            "public class WidgetTests\n",     // test
            "{\n",                            // test
            "    [TestMethod]\n",             // test
            "    public void Adds() { }\n",   // test
            "    public void Helper() { }\n", // test
            "}\n",                            // test
        );
        assert_eq!(
            classes(text),
            vec![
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
    fn non_test_attributes_are_code() {
        let text = concat!(
            "[Obsolete]\n",                             // code
            "public class Card\n",                      // code
            "{\n",                                      // code
            "    [Serializable]\n",                     // code
            "    public bool TestEnabled() => true;\n", // code: not run by any runner
            "}\n",                                      // code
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
