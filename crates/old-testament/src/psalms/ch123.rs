use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "I lift up my eyes to you, you who sit in the heavens.",
    "Behold, as the eyes of servants look to the hand of their master, as the eyes of a maid to the hand of her mistress, so our eyes look to the LORD, our God, until he has mercy on us.",
    "Have mercy on us, LORD, have mercy on us, for we have endured much contempt.",
    "Our soul is exceedingly filled with the scoffing of those who are at ease, with the contempt of the proud.",
];
