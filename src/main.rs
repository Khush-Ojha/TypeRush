mod history;
mod score;
mod ui;

use crossterm::event::{self, Event, KeyCode, KeyEventKind, KeyModifiers};
use std::io::{self, Write};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(30);
const PROMPTS: &[&str] = &[
    "Rust makes programming fun.",
    "The quick brown fox jumps over the lazy dog.",
    "Small steps turn a blank page into a story.",
    "A quiet river winds through the valley.",
    "Pack my box with five dozen liquor jugs.",
    "First, solve the problem. Then write the code.",
    "My build passed on the first try!",
    "One more test before we ship version 2.0.",
];

fn main() -> io::Result<()> {
    println!("\n  T Y P E R U S H    /    Keyboard practice\n");
    print!("  Player name (Enter for Guest) > ");
    io::stdout().flush()?;
    let mut name = String::new();
    if io::stdin().read_line(&mut name)? == 0 {
        return Ok(());
    }
    let name: String = name
        .trim()
        .chars()
        .filter(|c| !c.is_control())
        .take(16)
        .collect();
    let player = if name.is_empty() { "Guest" } else { &name };
    let _screen = ui::Screen::open()?;
    let mut round = Round::new(player, 0, false);

    loop {
        // Poll periodically so the clock keeps moving between keystrokes.
        round.tick();
        ui::draw(&round)?;
        if matches!(round.phase, Phase::Typing(_)) && !event::poll(Duration::from_millis(80))? {
            continue;
        }
        let Event::Key(key) = event::read()? else {
            continue;
        };
        if key.kind == KeyEventKind::Release {
            continue;
        }
        if key.code == KeyCode::Esc
            || (key.modifiers.contains(KeyModifiers::CONTROL) && key.code == KeyCode::Char('c'))
        {
            break;
        }
        round.tick();
        round.handle(key.code);
    }
    Ok(())
}

enum Phase {
    Ready,
    Typing(Instant),
    Finished(Duration),
}

struct Round<'a> {
    player: &'a str,
    index: usize,
    sprint: bool,
    prompt: String,
    typed: String,
    phase: Phase,
    best: Option<f64>,
    message: &'static str,
}

impl<'a> Round<'a> {
    fn new(player: &'a str, index: usize, sprint: bool) -> Self {
        let prompt = if sprint {
            PROMPTS.join(" ")
        } else {
            PROMPTS[index].to_owned()
        };
        let mut round = Self {
            player,
            index,
            sprint,
            prompt,
            typed: String::new(),
            phase: Phase::Ready,
            best: None,
            message: "",
        };
        round.best = history::best(player, round.challenge());
        round
    }

    fn challenge(&self) -> &str {
        if self.sprint {
            "sprint-30"
        } else {
            PROMPTS[self.index]
        }
    }

    fn elapsed(&self) -> Duration {
        match self.phase {
            Phase::Ready => Duration::ZERO,
            Phase::Typing(start) => start.elapsed(),
            Phase::Finished(time) => time,
        }
    }

    fn tick(&mut self) {
        if self.sprint && matches!(self.phase, Phase::Typing(_)) && self.elapsed() >= LIMIT {
            self.finish(LIMIT);
        }
    }

    fn finish(&mut self, time: Duration) {
        self.phase = Phase::Finished(time);
        let result = score::measure(&self.prompt, &self.typed, time, self.sprint);
        self.message = if history::save(self.player, self.challenge(), &result).is_err() {
            "Score could not be saved"
        } else if result.correct == result.total && result.wpm > self.best.unwrap_or(0.) {
            self.best = Some(result.wpm);
            "New personal best!"
        } else if result.correct == result.total && result.total > 0 {
            "Perfect match!"
        } else {
            "Round complete"
        };
    }

    fn handle(&mut self, key: KeyCode) {
        match self.phase {
            Phase::Typing(start) => match key {
                KeyCode::Enter if !self.sprint => self.finish(start.elapsed()),
                KeyCode::Backspace => {
                    self.typed.pop();
                }
                KeyCode::Char(c) if c.is_ascii_graphic() || c == ' ' => {
                    self.typed.push(c);
                    if self.sprint && self.typed.len() >= self.prompt.len() {
                        self.prompt.push(' ');
                        self.prompt.push_str(&PROMPTS.join(" "));
                    }
                }
                _ => {}
            },
            Phase::Ready | Phase::Finished(_) => match key {
                KeyCode::Enter => {
                    self.typed.clear();
                    self.message = "";
                    self.phase = Phase::Typing(Instant::now());
                }
                KeyCode::Tab => *self = Self::new(self.player, self.index, !self.sprint),
                KeyCode::Right if !self.sprint => {
                    *self = Self::new(self.player, (self.index + 1) % PROMPTS.len(), false)
                }
                KeyCode::Left if !self.sprint => {
                    *self = Self::new(
                        self.player,
                        (self.index + PROMPTS.len() - 1) % PROMPTS.len(),
                        false,
                    )
                }
                _ => {}
            },
        }
    }
}

#[test]
fn wait_for_enter_then_allow_corrections() {
    let mut round = Round::new("Test", 0, false);
    round.handle(KeyCode::Char('x'));
    assert!(round.typed.is_empty());
    round.handle(KeyCode::Enter);
    round.handle(KeyCode::Char('x'));
    round.handle(KeyCode::Backspace);
    round.handle(KeyCode::Char('R'));
    assert_eq!(round.typed, "R");
    assert!(matches!(round.phase, Phase::Typing(_)));
}
