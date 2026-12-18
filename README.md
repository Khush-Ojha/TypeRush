# TypeRush

A terminal typing game I'm building to learn Rust. The first version gives you one sentence to copy and checks your answer character by character for an exact match.

## Play a round

With [Rust and Cargo](https://rustup.rs/) installed, run these commands from the project folder.

```sh
cargo run
```

Type the sentence as shown, then press Enter.

```text
Welcome to TypeRush!
Type this sentence and press Enter:
Rust makes programming fun.
Rust makes programming fun.
Perfect match!
```

Try adding a space after the period. TypeRush shows your answer in quotes so you can spot the extra space. Run `cargo run` again for another attempt.

## What's next

The next round will add a timer, words per minute, and accuracy. See the [project plan](PLAN.md) for scoring examples and future features.
