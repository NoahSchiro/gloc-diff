//! The INI language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The INI language
pub static LANG: Lang = Lang {
    name: "ini",
    extensions: &["ini", "cfg", "conf"],
    test_globs: &[],
    grammar: Some(Grammar {
        language: || tree_sitter_ini::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: None,
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the ini grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("ini has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn config_files_are_never_test_paths() {
        assert!(!LANG.is_test_path("tests/app.ini"));
        assert!(!LANG.is_test_path("setup.cfg"));
        assert!(!LANG.is_test_path("my.cnf"));
    }

    #[test]
    fn semicolon_and_hash_comments_are_comment_lines() {
        let text = concat!(
            "; note\n",                 // comment
            "[server]\n",               // code
            "host = localhost\n",       // code
            "\n",                       // blank
            "# section preamble\n",     // comment
            "[logging]\n",              // code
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
    fn comment_markers_inside_values_stay_code() {
        let text = "color = \"#1c1c1c\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "port = 8080  ; the listen port\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }
}
