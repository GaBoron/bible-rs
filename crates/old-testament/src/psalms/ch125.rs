use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Those who trust in the LORD are as Mount Zion, which can’t be moved, but remains forever.",
    "As the mountains surround Jerusalem, so the LORD surrounds his people from this time forward and forever more.",
    "For the scepter of wickedness won’t remain over the allotment of the righteous, so that the righteous won’t use their hands to do evil.",
    "Do good, LORD, to those who are good, to those who are upright in their hearts.",
    "But as for those who turn away to their crooked ways, the LORD will lead them away with the workers of iniquity. Peace be on Israel.",
];
