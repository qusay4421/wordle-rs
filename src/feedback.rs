//! Wordle feedback scoring.
//!
//! The non-obvious part is duplicate letters. A guessed letter earns yellow
//! only up to the number of copies still unclaimed in the answer after greens
//! are removed, so scoring needs two passes (greens, then yellows) instead of
//! an independent per-position decision.

pub const WORD_LEN: usize = 5;
pub const NUM_PATTERNS: usize = 243; // 3^5

/// One position's result. Discriminants are the base-3 digit values, so a
/// `Pattern` code can be built and decoded by treating tiles as digits.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tile {
    Gray = 0,
    Yellow = 1,
    Green = 2,
}

/// A whole guess result packed as a base-3 code in `0..243`.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Hash)]
pub struct Pattern(pub u8);

/// All five green.
pub const WIN: Pattern = Pattern(242);

impl Pattern {
    pub fn tiles(self) -> [Tile; WORD_LEN] {
        let mut code = self.0;
        let mut out = [Tile::Gray; WORD_LEN];
        for t in out.iter_mut() {
            *t = match code % 3 {
                0 => Tile::Gray,
                1 => Tile::Yellow,
                _ => Tile::Green,
            };
            code /= 3;
        }
        out
    }
}

/// Score `guess` against the hidden `answer`.
///
/// Greens are claimed first and consumed from the answer's letter pool, so a
/// second copy of a letter only goes yellow if an unmatched copy still remains.
/// Skipping the consume step mis-colors repeated letters (e.g. an extra 'e' in
/// the guess would wrongly show yellow even when the answer has only one).
pub fn score(guess: &[u8; WORD_LEN], answer: &[u8; WORD_LEN]) -> Pattern {
    let mut tiles = [Tile::Gray; WORD_LEN];
    let mut counts = [0u8; 26];
    for &c in answer {
        counts[(c - b'a') as usize] += 1;
    }
    for i in 0..WORD_LEN {
        if guess[i] == answer[i] {
            tiles[i] = Tile::Green;
            counts[(guess[i] - b'a') as usize] -= 1;
        }
    }
    for i in 0..WORD_LEN {
        if tiles[i] == Tile::Green {
            continue;
        }
        let idx = (guess[i] - b'a') as usize;
        if counts[idx] > 0 {
            tiles[i] = Tile::Yellow;
            counts[idx] -= 1;
        }
    }
    let mut code = 0u32;
    for i in (0..WORD_LEN).rev() {
        code = code * 3 + tiles[i] as u32;
    }
    Pattern(code as u8)
}

/// Parse a typed pattern like "gyxxg" (g=green, y=yellow, x=gray).
pub fn parse_pattern(s: &str) -> Option<Pattern> {
    let s = s.trim().to_ascii_lowercase();
    if s.len() != WORD_LEN {
        return None;
    }
    let mut code = 0u32;
    for (i, ch) in s.bytes().enumerate() {
        let digit = match ch {
            b'x' | b'b' | b'_' => 0, // gray (b/_ accepted as aliases)
            b'y' => 1,
            b'g' => 2,
            _ => return None,
        };
        code += digit * 3u32.pow(i as u32);
    }
    Some(Pattern(code as u8))
}

/// Render a guess with ANSI background colors for a terminal.
pub fn render(guess: &[u8; WORD_LEN], p: Pattern) -> String {
    let tiles = p.tiles();
    let mut s = String::new();
    for i in 0..WORD_LEN {
        let ch = (guess[i] as char).to_ascii_uppercase();
        let color = match tiles[i] {
            Tile::Green => "\x1b[42;30m",
            Tile::Yellow => "\x1b[43;30m",
            Tile::Gray => "\x1b[100;97m",
        };
        s.push_str(&format!("{} {} \x1b[0m", color, ch));
    }
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn w(s: &str) -> [u8; WORD_LEN] {
        let mut a = [0u8; WORD_LEN];
        a.copy_from_slice(s.as_bytes());
        a
    }

    #[test]
    fn exact_match_wins() {
        assert_eq!(score(&w("crate"), &w("crate")), WIN);
    }

    #[test]
    fn all_gray() {
        // no shared letters
        assert_eq!(score(&w("fghij"), &w("klmno")), Pattern(0));
    }

    #[test]
    fn duplicate_guess_letter_yields_one_yellow() {
        // answer "speed": guess "erase" has two e's, both unmatched by greens,
        // and the answer has two e's, so both go yellow.
        let p = score(&w("erase"), &w("speed"));
        // tiles: e=Y r=X a=X s=Y e=Y -> 1 + 0 + 0 + 27 + 81
        assert_eq!(p, Pattern(109));
    }

    #[test]
    fn green_consumes_the_only_copy() {
        // answer "abide" has one e, matched green at the last position; the
        // guess "eerie" must NOT also color its leading e's yellow.
        let p = score(&w("eerie"), &w("abide"));
        // tiles: e=X e=X r=X i=Y e=G -> 0 + 0 + 0 + 27 + 162
        assert_eq!(p, Pattern(189));
    }

    #[test]
    fn pattern_roundtrip() {
        for code in 0u8..=242 {
            let p = Pattern(code);
            let mut back = 0u32;
            let tiles = p.tiles();
            for i in (0..WORD_LEN).rev() {
                back = back * 3 + tiles[i] as u32;
            }
            assert_eq!(back as u8, code);
        }
    }

    #[test]
    fn parse_matches_score() {
        let p = score(&w("erase"), &w("speed"));
        assert_eq!(parse_pattern("yxxyy"), Some(p));
        assert_eq!(parse_pattern("ggggg"), Some(WIN));
        assert_eq!(parse_pattern("ggg"), None);
        assert_eq!(parse_pattern("ggggz"), None);
    }
}
