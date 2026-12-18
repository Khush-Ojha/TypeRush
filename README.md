# TypeRush

Practice one sentence or race a 30-second clock in your terminal. TypeRush shows your speed, accuracy and mistakes as you type, and remembers your best perfect rounds.

## Play

Install [Rust](https://rustup.rs/), open a terminal at least 56 columns wide and 17 rows tall, and run the following commands.

```sh
git clone https://github.com/Khush-Ojha/TypeRush.git
cd TypeRush
cargo run --locked --release
```

Enter a name (up to 16 characters) or press Enter for Guest. Read the prompt before you start. Green letters match, red letters are mistakes, and a red dot marks an extra or misplaced space.

| Key | Action |
| --- | --- |
| Left / Right | Choose one of eight sentences before a round or after results |
| Tab | Switch between sentence practice and a 30-second sprint between rounds |
| Enter | Start or retry a round. During sentence practice, submit your answer |
| Backspace | Correct a mistake |
| Esc | Quit without saving an unfinished round |

In a sprint, keep typing across sentences, including the space between them. The passage scrolls and repeats until the clock runs out. Prompts use printable ASCII. Use a real terminal for live keyboard input.

## How scoring works

Gross WPM = typed characters ÷ 5 ÷ minutes. Typing 25 characters in 15 seconds gives 20 WPM. Backspaced characters disappear from the count, but the clock keeps running.

Accuracy compares characters at the same position, including spaces and punctuation. During typing and at the end of a sprint, only attempted positions count. Submitting a sentence early counts missing characters as mistakes. Extra characters count too.

Only nonempty, perfect rounds qualify for personal bests. Each player has a separate best for each sentence and for sprint mode. Completed rounds are appended to a local text file at `%LOCALAPPDATA%\.typerush\history.tsv` on Windows or `~/.typerush/history.tsv` on other systems. The file contains the name, challenge, WPM, correct count and total.

## Learn by changing the game

1. Open [main.rs](src/main.rs) and change the first sentence in `PROMPTS`. Run `cargo run` to see it.
2. Find `Round::handle`. Follow Enter from `Ready` to `Typing(Instant::now())`, then find where `elapsed()` records a result.
3. Open [score.rs](src/score.rs). Predict the accuracy for typing `rust` when the prompt says `rust!`. Run `cargo test` and inspect the examples.
4. Change a color in [ui.rs](src/ui.rs). Follow `draw` to see how the prompt and input line up.
5. Read [history.rs](src/history.rs) to see how a saved score becomes a personal best.

The [original plan](PLAN.md) describes the earlier learning milestones.
