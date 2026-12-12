//! The JSON language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The JSON language
pub static LANG: Lang = Lang {
    name: "json",
    extensions: &["json"],
    test_globs: &[],
    grammar: Some(Grammar {
        language: || tree_sitter_json::LANGUAGE.into(),
        comment_query: include_str!("comment.scm"),
        test_query: None,
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the json grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("json has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn objects_arrays_and_scalars_are_code() {
        let text = concat!(
            "{\n",                                 // code
            "  \"name\": \"app\",\n",              // code
            "  \"flags\": [true, null, false],\n", // code
            "  \"scale\": -1.5e2,\n",              // code
            "  \"nested\": {},\n",                 // code
            "}\n",                                 // code
        );
        assert_eq!(classes(text), vec![LineClass::Code; 6]);
    }

    #[test]
    fn jsonc_line_and_block_comments_are_comment_lines() {
        let text = concat!(
            "// header\n",           // comment
            "{\n",                   // code
            "  /* block */\n",       // comment
            "  \"name\": \"app\"\n", // code
            "}\n",                   // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Comment,
                LineClass::Code,
                LineClass::Comment,
                LineClass::Code,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn comment_markers_inside_strings_stay_code() {
        let text = concat!(
            "{\n",                                  // code
            "  \"url\": \"https://example.com\"\n", // code: // inside the string
            "}\n",                                  // code
        );
        assert_eq!(classes(text), vec![LineClass::Code; 3]);
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = concat!(
            "{\n",                   // code
            "  \"name\": \"app\"\n", // code
            "} // end of config\n",  // code: trailing comment shares the line
            "\n",                    // blank
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Blank,
            ]
        );
    }
}
