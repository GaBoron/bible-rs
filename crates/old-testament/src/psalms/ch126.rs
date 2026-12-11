use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "When the LORD brought back those who returned to Zion, we were like those who dream.",
    "Then our mouth was filled with laughter, and our tongue with singing. Then they said among the nations, “The LORD has done great things for them.”",
    "The LORD has done great things for us, and we are glad.",
    "Restore our fortunes again, LORD, like the streams in the Negev.",
    "Those who sow in tears will reap in joy.",
    "He who goes out weeping, carrying seed for sowing, will certainly come again with joy, carrying his sheaves.",
];
