//! The XML language registration for gloc's registry.

use crate::lang::{Grammar, Lang};

/// The XML language
pub static LANG: Lang = Lang {
    name: "xml",
    extensions: &["xml", "xsd", "xsl", "xslt"],
    test_globs: &[],
    grammar: Some(Grammar {
        language: || tree_sitter_xml::LANGUAGE_XML.into(),
        comment_query: include_str!("comment.scm"),
        test_query: None,
    }),
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::classify::{LineClass, classify_lines};
    use crate::syntax::ranges;

    /// Classes of `text` as the xml grammar and queries see them.
    fn classes(text: &str) -> Vec<LineClass> {
        let grammar = LANG.grammar.expect("xml has a grammar");
        let (comments, tests) = ranges(text, &grammar);
        classify_lines(text, &comments, &tests, false)
    }

    #[test]
    fn xml_documents_are_never_test_paths() {
        assert!(!LANG.is_test_path("tests/config.xml"));
        assert!(!LANG.is_test_path("schema.xsd"));
        assert!(!LANG.is_test_path("style.xslt"));
    }

    #[test]
    fn comments_are_comment_lines() {
        let text = concat!(
            "<!-- note -->\n",                  // comment
            "<server port=\"8080\"/>\n",        // code
            "\n",                               // blank
            "text content\n",                   // code
            "<?xml version=\"1.0\"?>\n",        // code: processing instruction
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Comment,
                LineClass::Code,
                LineClass::Blank,
                LineClass::Code,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn multiline_block_comments_are_comment_lines() {
        let text = concat!(
            "<!-- starts\n", // comment
            "\n",            // comment: blank line inside a block comment
            "ends -->\n",    // comment
            "<e/>\n",        // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Comment,
                LineClass::Comment,
                LineClass::Comment,
                LineClass::Code,
            ]
        );
    }

    #[test]
    fn cdata_content_stays_code() {
        let text = concat!(
            "<e>\n",                        // code
            "  <![CDATA[\n",                // code
            "    <!-- not a comment -->\n", // code: CDATA content
            "  ]]>\n",                      // code
            "</e>\n",                       // code
        );
        assert_eq!(
            classes(text),
            vec![
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code,
                LineClass::Code
            ]
        );
    }

    #[test]
    fn trailing_comments_stay_code() {
        let text = "<server/> <!-- note -->\n";
        assert_eq!(classes(text), vec![LineClass::Code]);
    }
}
