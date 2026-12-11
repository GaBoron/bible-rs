use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "See how good and how pleasant it is for brothers to live together in unity!",
    "It is like the precious oil on the head, that ran down on the beard, even Aaron’s beard, that came down on the edge of his robes,",
    "like the dew of Hermon, that comes down on the hills of Zion; for there the LORD gives the blessing, even life forever more.",
];
