use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "LORD, don’t rebuke me in your anger, neither discipline me in your wrath.",
    "Have mercy on me, LORD, for I am faint. LORD, heal me, for my bones are troubled.",
    "My soul is also in great anguish. But you, LORD—how long?",
    "Return, LORD. Deliver my soul, and save me for your loving kindness’ sake.",
    "For in death there is no memory of you. In Sheol, who shall give you thanks?",
    "I am weary with my groaning. Every night I flood my bed. I drench my couch with my tears.",
    "My eye wastes away because of grief. It grows old because of all my adversaries.",
    "Depart from me, all you workers of iniquity, for the LORD has heard the voice of my weeping.",
    "The LORD has heard my supplication. The LORD accepts my prayer.",
    "May all my enemies be ashamed and dismayed. They shall turn back, they shall be disgraced suddenly.",
];
