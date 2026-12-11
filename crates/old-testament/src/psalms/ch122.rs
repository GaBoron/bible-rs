use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "I was glad when they said to me, “Let’s go to the LORD’s house!”",
    "Our feet are standing within your gates, Jerusalem!",
    "Jerusalem is built as a city that is compact together,",
    "where the tribes go up, even the LORD’s tribes, according to an ordinance for Israel, to give thanks to the LORD’s name.",
    "For there are set thrones for judgment, the thrones of David’s house.",
    "Pray for the peace of Jerusalem. Those who love you will prosper.",
    "Peace be within your walls, and prosperity within your palaces.",
    "For my brothers’ and companions’ sakes, I will now say, “Peace be within you.”",
    "For the sake of the house of the LORD our God, I will seek your good.",
];
