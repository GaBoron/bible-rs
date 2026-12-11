use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Blessed is everyone who fears the LORD, who walks in his ways.",
    "For you will eat the labor of your hands. You will be happy, and it will be well with you.",
    "Your wife will be as a fruitful vine in the innermost parts of your house, your children like olive shoots around your table.",
    "Behold, this is how the man who fears the LORD is blessed.",
    "May the LORD bless you out of Zion, and may you see the good of Jerusalem all the days of your life.",
    "Yes, may you see your children’s children. Peace be upon Israel.",
];
