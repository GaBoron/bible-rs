use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "In the LORD, I take refuge. How can you say to my soul, “Flee as a bird to your mountain”?",
    "For, behold, the wicked bend their bows. They set their arrows on the strings, that they may shoot in darkness at the upright in heart.",
    "If the foundations are destroyed, what can the righteous do?",
    "The LORD is in his holy temple. The LORD is on his throne in heaven. His eyes observe. His eyes examine the children of men.",
    "The LORD examines the righteous, but his soul hates the wicked and him who loves violence.",
    "On the wicked he will rain blazing coals; fire, sulfur, and scorching wind shall be the portion of their cup.",
    "For the LORD is righteous. He loves righteousness. The upright shall see his face.",
];
