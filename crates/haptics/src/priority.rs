//! Priority ordering used by the engine worker to coalesce bursts of
//! haptic patterns into a single highest-priority pulse. Pure logic so
//! it stays unit-testable without JNI or a Bevy app.

use crate::HapticPattern;

impl HapticPattern {
    /// Higher numbers preempt lower numbers when bursts arrive in the
    /// engine queue. `Win` is the rarest and most meaningful event;
    /// `CellSelect` is the most frequent and least informative.
    pub fn priority(self) -> u8 {
        match self {
            HapticPattern::CellSelect => 2,
            HapticPattern::UiTap => 2,
            HapticPattern::Action => 3,
            HapticPattern::Error => 4,
            HapticPattern::GameOver => 5,
            HapticPattern::Win => 6,
        }
    }

    /// Pick the highest-priority pattern from a non-empty slice. Ties
    /// resolve to the most recent (last) entry — most recent intent
    /// matters more than the earliest in a burst.
    pub fn coalesce(patterns: &[Self]) -> Self {
        patterns
            .iter()
            .copied()
            .reduce(|best, candidate| {
                if candidate.priority() >= best.priority() {
                    candidate
                } else {
                    best
                }
            })
            .expect("coalesce called with empty slice")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn priority_values_are_strictly_ordered() {
        assert!(HapticPattern::CellSelect.priority() < HapticPattern::Error.priority());
        assert!(HapticPattern::Error.priority() < HapticPattern::GameOver.priority());
        assert!(HapticPattern::GameOver.priority() < HapticPattern::Win.priority());
    }

    #[test]
    fn coalesce_single_element_returns_itself() {
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::CellSelect]),
            HapticPattern::CellSelect
        );
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::Error]),
            HapticPattern::Error
        );
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::Win]),
            HapticPattern::Win
        );
    }

    #[test]
    fn coalesce_error_beats_cell_select() {
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::CellSelect, HapticPattern::Error]),
            HapticPattern::Error
        );
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::Error, HapticPattern::CellSelect]),
            HapticPattern::Error
        );
    }

    #[test]
    fn coalesce_win_beats_everything() {
        assert_eq!(
            HapticPattern::coalesce(&[
                HapticPattern::Error,
                HapticPattern::Win,
                HapticPattern::CellSelect,
            ]),
            HapticPattern::Win
        );
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::Win, HapticPattern::Error]),
            HapticPattern::Win
        );
    }

    #[test]
    fn coalesce_picks_highest_amid_lower_noise() {
        // Realistic burst: rapid taps (CellSelect noise) with one Error
        // in the middle. The Error must win even though it's sandwiched.
        let patterns = [
            HapticPattern::CellSelect,
            HapticPattern::Error,
            HapticPattern::CellSelect,
        ];
        assert_eq!(HapticPattern::coalesce(&patterns), HapticPattern::Error);
    }

    #[test]
    fn coalesce_two_equal_inputs_returns_that_variant() {
        let patterns = [HapticPattern::CellSelect, HapticPattern::CellSelect];
        assert_eq!(
            HapticPattern::coalesce(&patterns),
            HapticPattern::CellSelect
        );
    }

    #[test]
    fn coalesce_win_beats_game_over() {
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::GameOver, HapticPattern::Win]),
            HapticPattern::Win
        );
    }

    #[test]
    fn coalesce_game_over_beats_error() {
        assert_eq!(
            HapticPattern::coalesce(&[HapticPattern::Error, HapticPattern::GameOver]),
            HapticPattern::GameOver
        );
    }
}
