# wordle-rs

A Wordle clone in Rust with an information-theory solver. You can play it
yourself, watch the bot solve a word, or have the bot coach you through a real
game on the official site. Zero dependencies (std only).

## What it does

- `play` lets you guess a hidden 5-letter word in six tries with the usual
  green/yellow/gray coloring.
- `auto` runs the solver against a word (random if you don't name one) and prints
  how many candidates remain and how many bits each guess revealed.
- `assist` suggests guesses for a game you're playing elsewhere: you type the
  colors you got back and it narrows the answer.
- `bench` runs the solver over every word in the list and reports the
  guess-count distribution.

## Run it

Needs a Rust toolchain (`cargo`).

```sh
cargo run --release             # play
cargo run --release -- auto     # watch the bot solve a random word
cargo run --release -- auto house
cargo run --release -- assist   # bot coaches you; enter colors as g/y/x
cargo run --release -- bench    # stats over the whole word list
```

Color input for `assist` uses `g` (green), `y` (yellow), `x` (gray), e.g. `gyxxg`.

## Test it

```sh
cargo test --release
cargo clippy --release -- -D warnings
```

The suite includes the duplicate-letter scoring cases, a base-3 pattern
round-trip over all 243 codes, a 5000-pair randomized property check that
filtering on real feedback never discards the true answer, and a full sweep
that solves every word in the list within seven guesses with an average under
five.

## The interesting bit

Two parts are worth calling out.

**Duplicate-letter scoring.** Coloring a guess looks trivial until a letter
repeats. If the answer has one `e` but your guess has two, only one of them
should light up, and a green always wins over a yellow for the same letter. The
scorer does two passes: it claims greens first and decrements a per-letter count
from the answer, then a guessed letter only turns yellow if an unclaimed copy is
still left. A naive per-position check gets repeated letters wrong.

**The solver picks guesses by expected information gain.** For a candidate
guess, group the remaining possible answers by the feedback pattern they would
produce, turn the group sizes into a probability distribution, and take its
Shannon entropy (in bits). A guess that splits the candidates into many small,
equally-likely buckets has high entropy and shrinks the search the most on
average, so the bot guesses the word with the highest entropy. Feedback patterns
are packed as a base-3 code in `0..243` (gray/yellow/green per position), which
makes the grouping a single array index instead of a hash lookup. On the bundled
557-word list the opener is `TRACE` (about 6 bits) and the bot solves every word
in at most five guesses, averaging under three.

## Layout

- `src/feedback.rs` scoring, the base-3 `Pattern` encoding, color rendering.
- `src/solver.rs` candidate filtering and the entropy-maximizing guess.
- `src/words.rs` the embedded word list and input validation.
- `src/rng.rs` a small xorshift PRNG for picking a hidden answer.
- `src/main.rs` the CLI.
