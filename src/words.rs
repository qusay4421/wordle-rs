//! Embedded word list. The same set is used as both the answer pool and the
//! pool of allowed guesses, which keeps the solver self-contained (no external
//! dictionary file to ship).

use crate::feedback::WORD_LEN;

const RAW: &str = include_str!("words.txt");

pub type Word = [u8; WORD_LEN];

pub fn word_list() -> Vec<Word> {
    let mut list: Vec<Word> = RAW
        .split_whitespace()
        .filter(|w| w.len() == WORD_LEN && w.bytes().all(|b| b.is_ascii_lowercase()))
        .map(|w| {
            let mut arr = [0u8; WORD_LEN];
            arr.copy_from_slice(&w.as_bytes()[..WORD_LEN]);
            arr
        })
        .collect();
    list.sort_unstable();
    list.dedup();
    list
}

/// Validate and normalize user input into a `Word`.
pub fn to_word(s: &str) -> Option<Word> {
    let s = s.trim().to_ascii_lowercase();
    if s.len() != WORD_LEN || !s.bytes().all(|b| b.is_ascii_lowercase()) {
        return None;
    }
    let mut arr = [0u8; WORD_LEN];
    arr.copy_from_slice(s.as_bytes());
    Some(arr)
}

pub fn show(w: &Word) -> String {
    String::from_utf8_lossy(w).into_owned()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn list_is_nonempty_and_well_formed() {
        let words = word_list();
        assert!(words.len() > 200, "word list too small: {}", words.len());
        assert!(words.iter().all(|w| w.iter().all(|c| c.is_ascii_lowercase())));
    }

    #[test]
    fn list_has_no_duplicates() {
        let words = word_list();
        let mut sorted = words.clone();
        sorted.sort_unstable();
        sorted.dedup();
        assert_eq!(words.len(), sorted.len());
    }

    #[test]
    fn to_word_validates() {
        assert!(to_word("crate").is_some());
        assert!(to_word("CRATE").is_some());
        assert!(to_word("cr8te").is_none());
        assert!(to_word("four").is_none());
        assert!(to_word("sixsix").is_none());
    }
}
