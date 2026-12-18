use crate::score::Score;
use std::{
    env,
    fs::{self, OpenOptions},
    io::{self, Write},
    path::PathBuf,
};

fn path() -> io::Result<PathBuf> {
    let home = env::var_os("LOCALAPPDATA")
        .or_else(|| env::var_os("HOME"))
        .ok_or_else(|| io::Error::other("No profile directory"))?;
    Ok(PathBuf::from(home).join(".typerush").join("history.tsv"))
}

// Each line holds player, challenge, gross WPM, correct characters and total.
pub fn save(player: &str, challenge: &str, score: &Score) -> io::Result<()> {
    let file = path()?;
    fs::create_dir_all(file.parent().unwrap())?;
    let mut log = OpenOptions::new().create(true).append(true).open(file)?;
    writeln!(
        log,
        "{player}\t{challenge}\t{}\t{}\t{}",
        score.wpm, score.correct, score.total
    )
}

pub fn best(player: &str, challenge: &str) -> Option<f64> {
    let log = fs::read_to_string(path().ok()?).ok()?;
    best_in(&log, player, challenge)
}

fn best_in(log: &str, player: &str, challenge: &str) -> Option<f64> {
    log.lines()
        .filter_map(|line| {
            let mut fields = line.split('\t');
            if fields.next()? != player || fields.next()? != challenge {
                return None;
            }
            let speed = fields.next()?.parse::<f64>().ok()?;
            let correct = fields.next()?.parse::<usize>().ok()?;
            let total = fields.next()?.parse::<usize>().ok()?;
            (correct == total && correct > 0 && speed.is_finite() && speed > 0.).then_some(speed)
        })
        .reduce(f64::max)
}

#[test]
fn only_perfect_rounds_for_this_player_and_challenge_count() {
    let log = "broken\nSam\ta\t45\t3\t3\nSam\ta\t70\t2\t3\nLee\ta\t90\t3\t3\nSam\tb\t85\t3\t3";
    assert_eq!(best_in(log, "Sam", "a"), Some(45.));
    assert_eq!(best_in(log, "Guest", "a"), None);
}
