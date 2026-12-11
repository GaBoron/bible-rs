use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "LORD, who shall dwell in your sanctuary? Who shall live on your holy hill?",
    "He who walks blamelessly and does what is right, and speaks truth in his heart;",
    "he who doesn’t slander with his tongue, nor does evil to his friend, nor casts slurs against his fellow man;",
    "in whose eyes a vile man is despised, but who honors those who fear the LORD; he who keeps an oath even when it hurts, and doesn’t change;",
    "he who doesn’t lend out his money for usury, nor take a bribe against the innocent. He who does these things shall never be shaken.",
];
