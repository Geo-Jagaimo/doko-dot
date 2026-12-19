use crate::rng::Rng;

pub const ROUND_SECONDS: f32 = 60.0;
pub const CHOICE_COUNT: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Outcome {
    Correct { score: u32 },
    Wrong { chosen: usize },
    TimeUp,
}

#[derive(Debug, Clone)]
pub struct Round {
    answer: usize,
    choices: [usize; CHOICE_COUNT],
    land_count: usize,
    elapsed: f32,
    outcome: Option<Outcome>,
}

impl Round {
    pub fn new(land_counts: &[usize], rng: &mut Rng) -> Self {
        assert!(land_counts.len() >= CHOICE_COUNT, "選択肢より県が少ない");
        let answer = rng.below(land_counts.len());
        let mut choices = [answer; CHOICE_COUNT];
        let mut filled = 1;
        while filled < CHOICE_COUNT {
            let candidate = rng.below(land_counts.len());
            if !choices[..filled].contains(&candidate) {
                choices[filled] = candidate;
                filled += 1;
            }
        }
        rng.shuffle(&mut choices);
        Self {
            answer,
            choices,
            land_count: land_counts[answer],
            elapsed: 0.0,
            outcome: None,
        }
    }

    pub fn answer(&self) -> usize {
        self.answer
    }

    pub fn choices(&self) -> [usize; CHOICE_COUNT] {
        self.choices
    }

    pub fn outcome(&self) -> Option<Outcome> {
        self.outcome
    }

    pub fn remaining(&self) -> f32 {
        (ROUND_SECONDS - self.elapsed).max(0.0)
    }

    pub fn revealed(&self) -> usize {
        if self.outcome.is_some() {
            return self.land_count;
        }
        let shown = (self.elapsed / ROUND_SECONDS * self.land_count as f32).floor() as usize;
        shown.min(self.land_count)
    }

    pub fn advance(&mut self, seconds: f32) {
        if self.outcome.is_some() {
            return;
        }
        self.elapsed = (self.elapsed + seconds).min(ROUND_SECONDS);
        if self.elapsed >= ROUND_SECONDS {
            self.outcome = Some(Outcome::TimeUp);
        }
    }

    pub fn choose(&mut self, choice: usize) -> Option<Outcome> {
        if self.outcome.is_some() || choice >= CHOICE_COUNT {
            return None;
        }
        let outcome = if self.choices[choice] == self.answer {
            Outcome::Correct {
                // 残り 1 秒未満で正解しても 0 点にならないよう、切り上げる
                score: self.remaining().ceil() as u32,
            }
        } else {
            Outcome::Wrong { chosen: choice }
        };
        self.outcome = Some(outcome);
        self.outcome
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn round(seed: u64) -> Round {
        Round::new(&[120; 47], &mut Rng::new(seed))
    }

    #[test]
    fn choices_contain_the_answer_once_and_no_duplicates() {
        for seed in 0..200 {
            let round = round(seed);
            let choices = round.choices();
            assert_eq!(choices.iter().filter(|c| **c == round.answer()).count(), 1);
            for (index, choice) in choices.iter().enumerate() {
                assert!(!choices[index + 1..].contains(choice));
            }
        }
    }

    #[test]
    fn the_whole_shape_appears_in_exactly_60_seconds() {
        let mut round = Round::new(&[120; 4], &mut Rng::new(3));
        let land = round.land_count;
        round.advance(30.0);
        assert_eq!(round.revealed(), land / 2);
        round.advance(29.9);
        assert!(round.revealed() < land);
        assert_eq!(round.outcome(), None);
        round.advance(0.1);
        assert_eq!(round.revealed(), land);
        assert_eq!(round.outcome(), Some(Outcome::TimeUp));
    }

    #[test]
    fn correct_answer_scores_the_remaining_seconds_rounded_up() {
        let mut round = round(7);
        let correct = round
            .choices()
            .iter()
            .position(|c| *c == round.answer())
            .unwrap();
        round.advance(17.5);
        assert_eq!(round.choose(correct), Some(Outcome::Correct { score: 43 }));
        assert_eq!(round.revealed(), round.land_count);
    }

    #[test]
    fn only_the_first_answer_counts() {
        let mut round = round(11);
        let wrong = round
            .choices()
            .iter()
            .position(|c| *c != round.answer())
            .unwrap();
        assert_eq!(round.choose(wrong), Some(Outcome::Wrong { chosen: wrong }));
        assert_eq!(round.choose(0), None);
        round.advance(100.0);
        assert_eq!(round.outcome(), Some(Outcome::Wrong { chosen: wrong }));
    }
}
