//! Information-theory Wordle solver.
//!
//! The bot picks the guess whose feedback distribution over the remaining
//! candidate answers has the highest Shannon entropy. Entropy measures the
//! expected number of bits the guess reveals: a guess that splits the
//! candidates into many small, equally-likely groups removes the most
//! uncertainty, so on average it shrinks the search the fastest.

use crate::feedback::{score, Pattern, NUM_PATTERNS};
use crate::words::Word;

pub struct Solver {
    pub candidates: Vec<Word>,
    guess_pool: Vec<Word>,
}

impl Solver {
    pub fn new(words: &[Word]) -> Self {
        Solver {
            candidates: words.to_vec(),
            guess_pool: words.to_vec(),
        }
    }

    pub fn remaining(&self) -> usize {
        self.candidates.len()
    }

    /// Drop every candidate that would not have produced the observed pattern.
    /// This is the same consistency filter a human applies: the true answer is
    /// always one of the survivors, so the set can only shrink.
    pub fn observe(&mut self, guess: &Word, pattern: Pattern) {
        self.candidates.retain(|ans| score(guess, ans) == pattern);
    }

    /// Expected information gain of `guess` in bits: the entropy of the feedback
    /// pattern distribution over the current candidate set.
    pub fn entropy(&self, guess: &Word) -> f64 {
        let mut buckets = [0u32; NUM_PATTERNS];
        for ans in &self.candidates {
            buckets[score(guess, ans).0 as usize] += 1;
        }
        let n = self.candidates.len() as f64;
        let mut h = 0.0;
        for &c in buckets.iter() {
            if c > 0 {
                let p = c as f64 / n;
                h -= p * p.log2();
            }
        }
        h
    }

    /// Pick the highest-entropy guess. Ties are broken toward a guess that is
    /// itself still a candidate, so on the last bits of uncertainty the bot
    /// guesses a possible answer (a chance to win now) rather than a pure probe.
    pub fn best_guess(&self) -> Option<Word> {
        match self.candidates.len() {
            0 => return None,
            1 => return Some(self.candidates[0]),
            _ => {}
        }
        let mut best: Option<(Word, f64, bool)> = None;
        for g in &self.guess_pool {
            let h = self.entropy(g);
            let is_cand = self.candidates.contains(g);
            let take = match best {
                None => true,
                Some((_, bh, bc)) => h > bh + 1e-9 || (h >= bh - 1e-9 && is_cand && !bc),
            };
            if take {
                best = Some((*g, h, is_cand));
            }
        }
        best.map(|(w, _, _)| w)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::feedback::{score, WIN};
    use crate::words::{to_word, word_list};

    /// Run the bot end to end against a known answer using a fixed opening, so
    /// the per-game cost stays low. Returns the number of guesses to solve.
    fn solve_count(words: &[Word], opening: Word, answer: &Word) -> usize {
        let mut solver = Solver::new(words);
        let mut guess = opening;
        for turn in 1..=10 {
            let p = score(&guess, answer);
            if p == WIN {
                return turn;
            }
            solver.observe(&guess, p);
            guess = solver.best_guess().expect("answer must remain a candidate");
        }
        panic!("did not solve within 10 guesses");
    }

    #[test]
    fn observe_always_keeps_the_true_answer() {
        let words = word_list();
        let answer = to_word("house").unwrap();
        let guess = to_word("mouse").unwrap();
        assert!(words.contains(&answer) && words.contains(&guess));
        let mut solver = Solver::new(&words);
        solver.observe(&guess, score(&guess, &answer));
        assert!(solver.candidates.contains(&answer));
        assert!(solver.remaining() < words.len());
    }

    #[test]
    fn random_observe_never_drops_the_answer() {
        // Property: filtering on the real feedback can never remove the true
        // answer, no matter the guess. Check it over many random pairs.
        let words = word_list();
        let mut r = crate::rng::Rng::from_clock();
        for _ in 0..5000 {
            let answer = words[r.below(words.len())];
            let guess = words[r.below(words.len())];
            let mut solver = Solver::new(&words);
            solver.observe(&guess, score(&guess, &answer));
            assert!(solver.candidates.contains(&answer));
        }
    }

    #[test]
    fn entropy_zero_when_one_candidate() {
        let words = word_list();
        let mut solver = Solver::new(&words);
        solver.candidates = vec![words[0]];
        assert!(solver.entropy(&words[0]).abs() < 1e-9);
    }

    #[test]
    fn opening_guess_is_informative() {
        // A good opener over this list should reveal several bits of info.
        let words = word_list();
        let solver = Solver::new(&words);
        let g = solver.best_guess().unwrap();
        assert!(solver.entropy(&g) > 3.0, "opener entropy too low");
    }

    #[test]
    fn solves_every_word_within_seven_guesses() {
        let words = word_list();
        let opening = Solver::new(&words).best_guess().unwrap();
        let mut worst = 0;
        let mut total = 0usize;
        for answer in &words {
            let n = solve_count(&words, opening, answer);
            assert!(n <= 7, "took {} guesses for {}", n, crate::words::show(answer));
            worst = worst.max(n);
            total += n;
        }
        // Average should be well under five for an entropy bot on this set.
        let avg = total as f64 / words.len() as f64;
        assert!(avg < 5.0, "average {} too high", avg);
    }
}
