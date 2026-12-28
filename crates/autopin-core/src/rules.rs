//! The rule table (docs/superpowers/specs/2026-12-28-autopin-app.md).
use serde::{Deserialize, Serialize};

/// A display's setting.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Mode {
    PinAll,
    #[default]
    Manual,
    NoPins,
}

/// An app's setting; anything but Default is an exception.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Rule {
    #[default]
    Default,
    Always,
    Never,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Want {
    Pinned,
    NotPinned,
    /// Take back our own pin, touch nothing else.
    LeaveAlone,
}

pub fn want(mode: Mode, rule: Rule) -> Want {
    match (mode, rule) {
        (Mode::NoPins, _) | (_, Rule::Never) => Want::NotPinned,
        (Mode::PinAll, _) | (Mode::Manual, Rule::Always) => Want::Pinned,
        (Mode::Manual, Rule::Default) => Want::LeaveAlone,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The table the owner approved: if a cell changes, apps get pinned or unpinned against his settings.
    #[test]
    fn the_approved_table() {
        use {Mode::*, Rule::*, Want::*};
        let table = [
            (Default, [Pinned, LeaveAlone, NotPinned]),
            (Always, [Pinned, Pinned, NotPinned]),
            (Never, [NotPinned, NotPinned, NotPinned]),
        ];
        for (rule, row) in table {
            for (mode, expected) in [PinAll, Manual, NoPins].into_iter().zip(row) {
                assert_eq!(want(mode, rule), expected, "{mode:?} {rule:?}");
            }
        }
    }
}
