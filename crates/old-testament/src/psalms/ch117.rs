use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Praise the LORD, all you nations! Extol him, all you peoples!",
    "For his loving kindness is great toward us. The LORD’s faithfulness endures forever. Praise the LORD!",
];
