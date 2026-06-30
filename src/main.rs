mod feedback;
mod rng;
mod solver;
mod words;

use std::io::{self, Write};

use feedback::{parse_pattern, render, score, WIN};
use rng::Rng;
use solver::Solver;
use words::{show, to_word, word_list, Word};

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let cmd = args.get(1).map(String::as_str).unwrap_or("play");
    let list = word_list();

    match cmd {
        "play" => play(&list),
        "auto" => auto(&list, args.get(2)),
        "assist" => assist(&list),
        "bench" => bench(&list),
        "help" | "-h" | "--help" => usage(),
        other => {
            eprintln!("unknown command: {other}\n");
            usage();
            std::process::exit(2);
        }
    }
}

fn usage() {
    println!(
        "wordle-rs\n\n\
         Commands:\n\
         \x20 play            guess the hidden word (6 tries)\n\
         \x20 auto [word]     watch the solver play; random answer if none given\n\
         \x20 assist          solver suggests guesses, you type the colors you got\n\
         \x20 bench           run the solver over every word and print stats\n\
         \x20 help            show this message\n\n\
         Color input uses g=green, y=yellow, x=gray, e.g. gyxxg."
    );
}

fn pick_answer(list: &[Word]) -> Word {
    let mut r = Rng::from_clock();
    list[r.below(list.len())]
}

fn read_line(prompt: &str) -> Option<String> {
    print!("{prompt}");
    io::stdout().flush().ok()?;
    let mut buf = String::new();
    match io::stdin().read_line(&mut buf) {
        Ok(0) => None, // EOF
        Ok(_) => Some(buf),
        Err(_) => None,
    }
}

fn play(list: &[Word]) {
    let answer = pick_answer(list);
    println!("Guess the 5-letter word. You have 6 tries.\n");
    for turn in 1..=6 {
        let raw = match read_line(&format!("[{turn}/6] > ")) {
            Some(s) => s,
            None => {
                println!();
                break;
            }
        };
        let guess = match to_word(&raw) {
            Some(g) => g,
            None => {
                println!("  not a 5-letter word, try again");
                continue;
            }
        };
        if !list.contains(&guess) {
            println!("  not in word list, try again");
            continue;
        }
        let p = score(&guess, &answer);
        println!("  {}", render(&guess, p));
        if p == WIN {
            println!("\nSolved in {turn}!");
            return;
        }
    }
    println!("\nOut of tries. The word was {}.", show(&answer));
}

fn auto(list: &[Word], arg: Option<&String>) {
    let answer = match arg {
        Some(a) => match to_word(a) {
            Some(w) if list.contains(&w) => w,
            Some(_) => {
                eprintln!("'{a}' is not in the word list");
                return;
            }
            None => {
                eprintln!("'{a}' is not a valid 5-letter word");
                return;
            }
        },
        None => pick_answer(list),
    };

    let mut solver = Solver::new(list);
    println!("Solver is playing. Answer: {}\n", show(&answer));
    for turn in 1..=6 {
        let guess = match solver.best_guess() {
            Some(g) => g,
            None => {
                println!("solver ran out of candidates (answer not in list?)");
                return;
            }
        };
        let p = score(&guess, &answer);
        let bits = solver.entropy(&guess);
        println!(
            "[{turn}] {}   {} candidates, {:.2} bits",
            render(&guess, p),
            solver.remaining(),
            bits
        );
        if p == WIN {
            println!("\nSolved in {turn}.");
            return;
        }
        solver.observe(&guess, p);
    }
    println!("\nDid not solve in 6 (answer {}).", show(&answer));
}

fn assist(list: &[Word]) {
    let mut solver = Solver::new(list);
    println!(
        "I'll suggest guesses. Type them into your real game, then tell me the\n\
         colors using g/y/x (e.g. gyxxg). Type 'q' to quit.\n"
    );
    for turn in 1..=6 {
        let guess = match solver.best_guess() {
            Some(g) => g,
            None => {
                println!("No candidates left. Check the colors you entered.");
                return;
            }
        };
        println!(
            "[{turn}] try \x1b[1m{}\x1b[0m  ({} candidates left)",
            show(&guess).to_uppercase(),
            solver.remaining()
        );
        let raw = match read_line("    colors > ") {
            Some(s) => s,
            None => break,
        };
        let trimmed = raw.trim();
        if trimmed.eq_ignore_ascii_case("q") {
            return;
        }
        let p = match parse_pattern(trimmed) {
            Some(p) => p,
            None => {
                println!("    use 5 of g/y/x, e.g. gyxxg");
                continue;
            }
        };
        if p == WIN {
            println!("\nNice, solved in {turn}.");
            return;
        }
        solver.observe(&guess, p);
    }
}

fn bench(list: &[Word]) {
    // The opening guess is identical for every game (same full candidate set),
    // so compute it once instead of paying for it on each of the N answers.
    let opening = Solver::new(list).best_guess().expect("non-empty list");
    println!(
        "Opening guess: {} ({:.2} bits over {} words)\n",
        show(&opening).to_uppercase(),
        Solver::new(list).entropy(&opening),
        list.len()
    );

    let mut dist = [0usize; 11]; // index = guesses used
    let mut total = 0usize;
    let mut worst = 0usize;
    let mut fails = 0usize;

    for answer in list {
        let n = play_out(list, opening, answer);
        if n > 6 {
            fails += 1;
        }
        dist[n.min(10)] += 1;
        total += n;
        worst = worst.max(n);
    }

    let n = list.len();
    println!("Guess-count distribution:");
    for (g, &count) in dist.iter().enumerate() {
        if g == 0 || count == 0 {
            continue;
        }
        let bar = "#".repeat((count * 40 / n).max(1));
        let label = if g >= 10 { "10+".to_string() } else { g.to_string() };
        println!("  {label:>3}: {count:>4}  {bar}");
    }
    println!(
        "\nwords: {n}   avg: {:.3}   worst: {worst}   solved in <=6: {} ({:.1}%)",
        total as f64 / n as f64,
        n - fails,
        100.0 * (n - fails) as f64 / n as f64
    );
}

/// Play the solver to completion against `answer` with a fixed opening; returns
/// the number of guesses used (11 means it never converged, which should not
/// happen because the true answer always survives the consistency filter).
fn play_out(list: &[Word], opening: Word, answer: &Word) -> usize {
    let mut solver = Solver::new(list);
    let mut guess = opening;
    for turn in 1..=10 {
        let p = score(&guess, answer);
        if p == WIN {
            return turn;
        }
        solver.observe(&guess, p);
        guess = match solver.best_guess() {
            Some(g) => g,
            None => return turn,
        };
    }
    11
}
