//! The [`HapticPattern`] taxonomy of vibration cues plus the mapping
//! from each pattern to its [`FeedbackCategory`] and on-device
//! [`Duration`]. Pattern preemption / coalesce ordering lives
//! separately in [`crate::priority`] so the type's data definition
//! stays uncluttered.

use std::time::Duration;

use __APP_CRATE_NAME_SNAKE___persistence::FeedbackCategory;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HapticPattern {
    /// Sharp short buzz — wrong digit feedback.
    Error,
    /// Light tick — cell selected.
    CellSelect,
    /// Long pulse — game won.
    Win,
    /// Long single pulse — game lost. Distinct from Win's celebratory
    /// length and from Error's sharp shortness.
    GameOver,
    /// Light tick — outside-game UI navigation tap.
    UiTap,
    /// Medium pulse — outside-game UI state change (start, pause,
    /// resume, leave, home-out, new-game, dialog confirm).
    Action,
}

impl HapticPattern {
    pub fn category(self) -> FeedbackCategory {
        match self {
            HapticPattern::Win | HapticPattern::GameOver => FeedbackCategory::Milestone,
            HapticPattern::Error => FeedbackCategory::Error,
            HapticPattern::CellSelect => FeedbackCategory::ContentInteraction,
            HapticPattern::UiTap => FeedbackCategory::UiTap,
            HapticPattern::Action => FeedbackCategory::Action,
        }
    }

    /// On-device vibration length for this pattern. Single source of
    /// truth — platform backends read this rather than carrying their
    /// own timing tables.
    pub fn duration(self) -> Duration {
        match self {
            HapticPattern::CellSelect => Duration::from_millis(20),
            HapticPattern::UiTap => Duration::from_millis(20),
            HapticPattern::Action => Duration::from_millis(35),
            HapticPattern::Error => Duration::from_millis(60),
            HapticPattern::GameOver => Duration::from_millis(250),
            HapticPattern::Win => Duration::from_millis(300),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn haptic_pattern_categories() {
        assert_eq!(HapticPattern::Win.category(), FeedbackCategory::Milestone);
        assert_eq!(HapticPattern::GameOver.category(), FeedbackCategory::Milestone);
        assert_eq!(HapticPattern::Error.category(), FeedbackCategory::Error);
        assert_eq!(HapticPattern::CellSelect.category(), FeedbackCategory::ContentInteraction);
    }
}
