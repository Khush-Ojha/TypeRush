use std::time::Duration;

#[derive(Debug)]
pub struct Score {
    pub correct: usize,
    pub total: usize,
    pub wpm: f64,
    pub accuracy: f64,
}

pub fn measure(prompt: &str, typed: &str, elapsed: Duration, partial: bool) -> Score {
    let count = typed.chars().count();
    let correct = prompt
        .chars()
        .zip(typed.chars())
        .filter(|(a, b)| a == b)
        .count();
    // In a timed sprint the player isn't expected to finish the entire passage.
    let total = if partial {
        count
    } else {
        count.max(prompt.chars().count())
    };
    let seconds = elapsed.as_secs_f64();
    let wpm = if seconds > 0.0 {
        count as f64 / 5.0 * 60.0 / seconds
    } else {
        0.0
    };
    let accuracy = 100.0 * correct as f64 / total.max(1) as f64;
    Score {
        correct,
        total,
        wpm,
        accuracy,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn six_second_rounds() {
        for (typed, speed, accuracy) in [
            ("rust!", 10., 100.),
            ("rust?", 10., 80.),
            ("rust", 8., 80.),
            ("rust!!", 12., 100. * 5. / 6.),
            ("", 0., 0.),
        ] {
            let s = measure("rust!", typed, Duration::from_secs(6), false);
            assert!((s.wpm - speed).abs() < 0.001);
            assert!((s.accuracy - accuracy).abs() < 0.001);
        }
    }

    #[test]
    fn sprint_only_scores_attempted_characters() {
        let s = measure("rust!", "ru", Duration::from_secs(30), true);
        assert_eq!(s.accuracy, 100.);
        assert_eq!(s.total, 2);
    }

    #[test]
    fn count_characters_and_handle_zero_time() {
        let s = measure("café", "café", Duration::ZERO, false);
        assert_eq!(s.correct, 4);
        assert_eq!(s.wpm, 0.);
    }
}
