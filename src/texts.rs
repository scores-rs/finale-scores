//! The `<texts>` section: text content, keyed by number, in Enigma string
//! form (see [`crate::enigma_string`]).

use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq)]
pub struct Texts {
    /// `blockText`s, by number (a `textBlock`'s `text_id`).
    pub block_texts: HashMap<u32, String>,
    /// `expression`s, by number (a `textExprDef`'s `text_id_key`).
    pub expressions: HashMap<u32, String>,
    /// `fileInfo`, by type (`title`, `composer`, `copyright`, ...).
    pub file_info: HashMap<String, String>,
    /// Lyric texts (`verse`, `chorus`, `section`), by kind and number.
    pub lyrics: HashMap<(crate::details::LyricKind, u32), String>,
}

/// One syllable of a lyric text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Syllable {
    pub text: String,
    /// A hyphen joins it to the next syllable (the word goes on).
    pub hyphen_after: bool,
}

/// A lyric text's syllables, as Finale counts them: runs of characters
/// between separators (whitespace and `-`), a separator holding a `-`
/// joining its two syllables (musxdom's `createSyllableInfo`). Enigma
/// formatting is stripped first.
pub fn syllables(text: &str) -> Vec<Syllable> {
    let plain = crate::enigma_string::plain_text(text);
    let mut out: Vec<Syllable> = Vec::new();
    let mut current = String::new();
    let is_space = |c: char| c.is_whitespace() || c == '\u{1}' || c == '\u{6}';
    for c in plain.chars() {
        if c == '-' && current.is_empty() {
            // A hyphen in a separator run after a syllable.
            if let Some(last) = out.last_mut() {
                last.hyphen_after = true;
            }
        } else if c == '-' || is_space(c) {
            if !current.is_empty() {
                out.push(Syllable {
                    text: std::mem::take(&mut current),
                    hyphen_after: c == '-',
                });
            }
        } else {
            current.push(c);
        }
    }
    if !current.is_empty() {
        out.push(Syllable {
            text: current,
            hyphen_after: false,
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splits_syllables_at_hyphens_and_spaces() {
        let s = syllables("Hal-le - lu-ja, A  men");
        let pairs: Vec<(&str, bool)> = s
            .iter()
            .map(|s| (s.text.as_str(), s.hyphen_after))
            .collect();
        assert_eq!(
            pairs,
            [
                ("Hal", true),
                ("le", true),
                ("lu", true),
                ("ja,", false),
                ("A", false),
                ("men", false)
            ]
        );
    }
}
