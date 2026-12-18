use crate::{LIMIT, PROMPTS, Phase, Round, score};
use crossterm::{
    cursor::{Hide, MoveTo, Show},
    execute, queue,
    style::{Color, Print, ResetColor, SetForegroundColor as Ink},
    terminal::{self, Clear, ClearType, EnterAlternateScreen, LeaveAlternateScreen},
};
use std::io::{self, Write};

// Drop runs on normal exit and when a terminal operation returns an error.
pub struct Screen;
impl Screen {
    pub fn open() -> io::Result<Self> {
        terminal::enable_raw_mode()?;
        let screen = Self;
        execute!(io::stdout(), EnterAlternateScreen, Hide)?;
        Ok(screen)
    }
}
impl Drop for Screen {
    fn drop(&mut self) {
        let _ = execute!(io::stdout(), ResetColor, Show, LeaveAlternateScreen);
        let _ = terminal::disable_raw_mode();
    }
}

pub fn draw(round: &Round) -> io::Result<()> {
    let (width, height) = terminal::size()?;
    let mut out = io::BufWriter::with_capacity(8192, io::stdout().lock());
    queue!(out, MoveTo(0, 0), Clear(ClearType::All))?;
    if width < 56 || height < 17 {
        execute!(out, Print("Resize to 56 x 17 or larger. Esc exits."))?;
        return Ok(());
    }
    let span = (width - 4).min(72);
    let x = (width - span) / 2;
    let y = (height - 16) / 2;
    let done = matches!(round.phase, Phase::Finished(_));
    let elapsed = round.elapsed();
    let score = score::measure(&round.prompt, &round.typed, elapsed, round.sprint || !done);
    let time = if round.sprint && !done {
        LIMIT.saturating_sub(elapsed)
    } else {
        elapsed
    };
    let mode = if round.sprint {
        "30s SPRINT".to_string()
    } else {
        format!("SENTENCE  {}/{}", round.index + 1, PROMPTS.len())
    };
    let best = round.best.map_or("--".to_string(), |n| format!("{n:.1}"));
    let status = match round.phase {
        Phase::Ready => "READY",
        Phase::Typing(_) => "GO!",
        Phase::Finished(_) => round.message,
    };
    queue!(
        out,
        MoveTo(x, y),
        Ink(Color::Cyan),
        Print("T Y P E R U S H"),
        ResetColor,
        Print(format!("    /    {mode}")),
        MoveTo(x, y + 1),
        Print(format!("{}    Best: {best} WPM", round.player)),
        MoveTo(x, y + 3),
        Ink(Color::Yellow),
        Print(status),
        MoveTo(x, y + 4),
        ResetColor,
        Print(format!(
            "{:5.2}s    {:.1} WPM    {:.1}% accuracy",
            time.as_secs_f64(),
            score.wpm,
            score.accuracy
        )),
        MoveTo(x, y + 6),
        Ink(Color::DarkGrey),
        Print("-".repeat(span as usize)),
    )?;

    // All playable text is ASCII. Slide the view as the cursor approaches the edge.
    let start = round.typed.len().saturating_sub(span as usize * 2 / 3);
    let target = round.prompt.as_bytes();
    let input = round.typed.as_bytes();
    for column in 0..span as usize {
        let i = start + column;
        let expected = target.get(i);
        let actual = input.get(i);
        let color = match actual {
            Some(_) if actual == expected => Color::Green,
            Some(_) => Color::Red,
            None if i == input.len() => Color::Yellow,
            None => Color::Grey,
        };
        queue!(
            out,
            MoveTo(x + column as u16, y + 7),
            Ink(color),
            Print(*expected.unwrap_or(&b' ') as char)
        )?;
        if let Some(&byte) = actual {
            let glyph = if byte == b' ' && actual != expected {
                '.'
            } else {
                byte as char
            };
            queue!(out, MoveTo(x + column as u16, y + 8), Print(glyph))?;
        } else if i == input.len() && !done {
            queue!(out, MoveTo(x + column as u16, y + 8), Print('_'))?;
        }
    }
    let progress = if round.sprint {
        elapsed.as_secs_f64() / 30.
    } else {
        input.len() as f64 / target.len() as f64
    };
    let filled = (progress.min(1.) * span as f64) as usize;
    let hint = match round.phase {
        Phase::Ready => "Enter  Start",
        Phase::Typing(_) if round.sprint => "Keep typing until time runs out",
        Phase::Typing(_) => "Enter  Submit",
        Phase::Finished(_) => "Enter  Retry",
    };
    let controls = match round.phase {
        Phase::Typing(_) => "Backspace  Correct",
        _ if round.sprint => "Tab  Sentence mode",
        _ => "Left/Right  Change sentence    Tab  Sprint",
    };
    queue!(
        out,
        MoveTo(x, y + 10),
        Ink(Color::Cyan),
        Print("=".repeat(filled)),
        Ink(Color::DarkGrey),
        Print("-".repeat(span as usize - filled)),
        MoveTo(x, y + 11),
        ResetColor,
        Print(format!("{} / {} correct", score.correct, score.total)),
        MoveTo(x, y + 13),
        Ink(Color::Cyan),
        Print(hint),
        ResetColor,
        Print("    Esc  Quit"),
        MoveTo(x, y + 14),
        Print(controls)
    )?;
    out.flush()
}
