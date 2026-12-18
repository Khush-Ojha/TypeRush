# TypeRush

Build a terminal typing test in Rust. Start with one sentence and a stopwatch. Add live feedback once the scoring rules have tests.

## First playable round

1. Show a short sentence and wait for Enter so reading time is free.
2. Start a stopwatch, read one line, and stop when the player presses Enter.
3. Remove the line ending while keeping spaces. Show elapsed time, words per minute (WPM), and accuracy.
4. Offer another round or quit.

The first version scores the submitted line. Players can use Backspace without penalty. Use English prompts and count characters with `.chars()` so byte length doesn't affect scores.

## Scoring rules

- Count matching characters at the same position. Case, punctuation, and spaces matter. A skipped character can shift later matches.
- Accuracy is 100 times the match count divided by the longer line's character count. This counts missing and extra characters as mistakes. Prompts must be nonempty.
- Gross WPM is submitted characters divided by five, divided by elapsed minutes. Show accuracy alongside speed. Return zero WPM for zero elapsed time.
- Round for display only. For personal bests, count only exact matches on the same prompt.

| Prompt | Submission | Seconds | WPM | Accuracy |
| --- | --- | ---: | ---: | ---: |
| rust! | rust! | 6 | 10 | 100% |
| rust! | rust? | 6 | 10 | 80% |
| rust! | rust | 6 | 8 | 80% |
| rust! | rust!! | 6 | 12 | 83.3% |
| rust! | empty input | 6 | 0 | 0% |

## Build in small commits

| Step | What to build | Rust practice | Check before committing |
| --- | --- | --- | --- |
| 1 | Initialize a Cargo binary here with `cargo init --bin --vcs git .`. Print a prompt, read a line, and report whether it matches. | String, &str, borrowing, Result | An exact match passes. A trailing space fails. |
| 2 | Add the start signal, Instant timer, and scoring functions in src/score.rs. Pass elapsed time into the functions. | Modules, iterators, floating-point arithmetic, unit tests | Run cargo test against the table above and zero elapsed time. |
| 3 | Rotate through a small list of prompts and offer retry or quit. Exit cleanly on end of input. | Arrays, loops, match | Play twice without restarting. Quit from the menu. |
| 4 | Write a README with setup, a sample round, scoring rules, and limitations. Choose a license before sharing if you want others to reuse the code. | Cargo and Git workflow | Run cargo fmt --check, cargo clippy, cargo test, and cargo run. Review git status before publishing. |

## After the first release

- Add live input with crossterm. Highlight mistakes, handle Backspace and Esc, and restore the terminal on exit or error.
- Add a 30-second mode that ends without pressing Enter. Score only the attempted portion of the prompt in this mode.
- Save personal bests locally. Ignore generated score files in Git and handle missing or invalid files gracefully.

## First exercise

Read a line with `std::io::stdin().read_line(&mut input)`. Print it with `println!("{input:?}")` to see what Enter adds. Can you remove just the line ending without losing intentional spaces? Try typing `rust!` and then `rust! `.
