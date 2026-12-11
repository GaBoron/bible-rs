use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Praise the LORD! Blessed is the man who fears the LORD, who delights greatly in his commandments.",
    "His offspring will be mighty in the land. The generation of the upright will be blessed.",
    "Wealth and riches are in his house. His righteousness endures forever.",
    "Light dawns in the darkness for the upright, gracious, merciful, and righteous.",
    "It is well with the man who deals graciously and lends. He will maintain his cause in judgment.",
    "For he will never be shaken. The righteous will be remembered forever.",
    "He will not be afraid of evil news. His heart is steadfast, trusting in the LORD.",
    "His heart is established. He will not be afraid in the end when he sees his adversaries.",
    "He has dispersed, he has given to the poor. His righteousness endures forever. His horn will be exalted with honor.",
    "The wicked will see it, and be grieved. He shall gnash with his teeth, and melt away. The desire of the wicked will perish.",
];
