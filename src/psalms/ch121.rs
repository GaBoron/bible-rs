use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "I will lift up my eyes to the hills. Where does my help come from?",
    "My help comes from the LORD, who made heaven and earth.",
    "He will not allow your foot to be moved. He who keeps you will not slumber.",
    "Behold, he who keeps Israel will neither slumber nor sleep.",
    "The LORD is your keeper. The LORD is your shade on your right hand.",
    "The sun will not harm you by day, nor the moon by night.",
    "The LORD will keep you from all evil. He will keep your soul.",
    "The LORD will keep your going out and your coming in, from this time forward, and forever more.",
];
