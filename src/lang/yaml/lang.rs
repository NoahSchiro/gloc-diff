//! The YAML language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The YAML language
pub static LANG: Lang = Lang {
    name: "yaml",
    extensions: &["yaml", "yml"],
    test_globs: &[],
    grammar: Some(Grammar {
        language: || tree_sitter_yaml::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: None,
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the yaml grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("yaml has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn config_files_are_never_test_paths() {
        assert!(!LANG.is_test_path("tests/config.yaml"));
        assert!(!LANG.is_test_path(".github/workflows/ci.yml"));
        assert!(!LANG.is_test_path("docker-compose.yml"));
    }

    #[test]
    fn line_comments_are_comment_lines() {
        let text = concat!(
            "# note\n",                 // comment
            "service:\n",               // code
            "  name: demo\n",           // code
            "\n",                       // blank
            "# section preamble\n",     // comment
            "  port: 8080\n",           // code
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
        let text = "color: \"#1c1c1c\"\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "port: 8080  # the listen port\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }

    #[test]
    fn hashes_inside_block_scalars_stay_code() {
        let text = concat!(
            "script: |\n",         // code
            "  # not a comment\n", // code: block scalar content
            "  echo done\n",       // code: block scalar content
        );
        assert_eq!(
            classes(text),
            vec![LineClass::Code, LineClass::Code, LineClass::Code]
        );
    }

    #[test]
    fn document_separators_are_code() {
        let text = concat!(
            "---\n",      // code
            "key: 1\n",   // code
            "---\n",      // code
            "# note\n",   // comment
            "key: 2\n",   // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Comment,
                LineClass::Code,
            ]
        );
    }
}
