use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Look! Praise the LORD, all you servants of the LORD, who stand by night in the LORD’s house!",
    "Lift up your hands in the sanctuary. Praise the LORD!",
    "May the LORD bless you from Zion, even he who made heaven and earth.",
];
