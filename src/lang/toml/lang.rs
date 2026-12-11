//! The TOML language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The TOML language
pub static LANG: Lang = Lang {
    name: "toml",
    extensions: &["toml"],
    test_globs: &[],
    grammar: Some(Grammar {
        language: || tree_sitter_toml_ng::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: None,
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the toml grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("toml has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn config_files_are_never_test_paths() {
        assert!(!LANG.is_test_path("tests/config.toml"));
        assert!(!LANG.is_test_path("app.toml"));
    }

    #[test]
    fn line_comments_are_comment_lines() {
        let text = concat!(
            "# note\n",                 // comment
            "[package]\n",              // code
            "name = \"gloc\"\n",        // code
            "\n",                       // blank
            "# section preamble\n",     // comment
            "[dependencies]\n",         // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Comment,
                LineClass::Code,
                LineClass::Code,
                LineClass::Blank,
                LineClass::Comment,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn comment_markers_inside_strings_stay_code() {
        let text = "color = \"#1c1c1c\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "port = 8080  # the listen port\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }
}
