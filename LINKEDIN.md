Built a Wordle clone in Rust, plus a solver that picks guesses by information gain.

The fun parts were two bits of correctness most people skip: the duplicate-letter coloring (a green has to win over a yellow for the same letter, so scoring takes two passes), and packing each feedback result as a base-3 code 0..243 so the solver can bucket candidate answers with a plain array index. The solver guesses the word whose feedback distribution has the highest Shannon entropy, since that splits the remaining answers the most. On my word list it solves everything in at most five guesses, averaging under three.

Play it, watch the bot, or have it coach you on a real game. No dependencies, full test suite.

https://github.com/qusay4421/wordle-rs
