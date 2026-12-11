use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Praise the LORD! Praise God in his sanctuary! Praise him in his heavens for his acts of power!",
    "Praise him for his mighty acts! Praise him according to his excellent greatness!",
    "Praise him with the sounding of the trumpet! Praise him with harp and lyre!",
    "Praise him with tambourine and dancing! Praise him with stringed instruments and flute!",
    "Praise him with loud cymbals! Praise him with resounding cymbals!",
    "Let everything that has breath praise the LORD! Praise the LORD!",
];
