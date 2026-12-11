use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Vindicate me, God, and plead my cause against an ungodly nation. Oh, deliver me from deceitful and wicked men.",
    "For you are the God of my strength. Why have you rejected me? Why do I go mourning because of the oppression of the enemy?",
    "Oh, send out your light and your truth. Let them lead me. Let them bring me to your holy hill, to your tents.",
    "Then I will go to the altar of God, to God, my exceeding joy. I will praise you on the harp, God, my God.",
    "Why are you in despair, my soul? Why are you disturbed within me? Hope in God! For I shall still praise him: my Savior, my helper, and my God.",
];
