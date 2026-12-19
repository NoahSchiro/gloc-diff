//! The Lua language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The Lua language
pub static LANG: Lang = Lang {
    name: "lua",
    extensions: &["lua"],
    test_globs: &[
        "**/*_spec.lua",
        "**/test_*.lua",
        "**/*_test.lua",
        "**/spec/**",
        "**/tests/**",
    ],
    grammar: Some(Grammar {
        language: || tree_sitter_lua::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: Some(include_str!("test.scm")),
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the lua grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("lua has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn test_globs_cover_busted_and_luaunit_layouts() {
        // Busted specs, in spec/ directories or co-located with the code.
        assert!(LANG.is_test_path("spec/math_spec.lua"));
        assert!(LANG.is_test_path("lua/math_spec.lua"));
        // luaunit files, by prefix or suffix, or gathered in tests/.
        assert!(LANG.is_test_path("tests/test_math.lua"));
        assert!(LANG.is_test_path("tests/math_test.lua"));
        assert!(LANG.is_test_path("test_math.lua"));
        assert!(!LANG.is_test_path("lua/math.lua"));
        assert!(!LANG.is_test_path("lua/tester.lua"));
    }

    #[test]
    fn line_and_block_comments_are_comment_lines() {
        let text = concat!(
            "-- line\n",             // comment
            "--[[ block\n",          // comment
            "   ends ]]\n",          // comment
            "--[==[ long\n",         // comment
            "]==]\n",                // comment
            "local x = 1\n",         // code
            "local y = 2 -- note\n", // code: trailing comment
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
        let text = "local s = \"-- not a comment\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "local x = 1 -- note\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn busted_blocks_are_test_lines() {
        let text = concat!(
            "describe(\"math\", function()\n", // test
            "  before_each(function() end)\n", // test
            "\n",                              // blank
            "  it(\"adds\", function()\n",     // test
            "    assert.equals(2, 1 + 1)\n",   // test
            "  end)\n",                        // test
            "end)\n",                          // test
        );
        assert_eq!(
            classes(text),
            vec![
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
    fn busted_aliases_are_test_lines() {
        let text = concat!(
            "context(\"adds\", function()\n",     // test
            "  specify(\"by two\", function()\n", // test
            "    assert.equals(4, 2 * 2)\n",      // test
            "  end)\n",                           // test
            "end)\n",                             // test
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
            ]
        );
    }

    #[test]
    fn luaunit_style_functions_are_test_lines() {
        let text = concat!(
            "function test_adds() end\n",        // test
            "function testAdds() end\n",         // test
            "function TestMath:testAdd() end\n", // test
            "function tester() end\n",           // code: a word, not a test
            "function testing() end\n",          // code: ditto
            "function M.test() end\n",           // code: module tables are not run
            "local helper = function() end\n",   // code: anonymous
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Test,
                LineClass::Test,
                LineClass::Test,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
            ]
        );
    }
}
