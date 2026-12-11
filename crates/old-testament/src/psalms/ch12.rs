use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    super::trace_verses(VERSES, t, |_| {});
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Help, LORD; for the godly man ceases. For the faithful fail from among the children of men.",
    "Everyone lies to his neighbor. They speak with flattering lips, and with a double heart.",
    "May the LORD cut off all flattering lips, and the tongue that boasts,",
    "who have said, “With our tongue we will prevail. Our lips are our own. Who is lord over us?”",
    "“Because of the oppression of the weak and because of the groaning of the needy, I will now arise,” says the LORD; “I will set him in safety from those who malign him.”",
    "The LORD’s words are flawless words, as silver refined in a clay furnace, purified seven times.",
    "You will keep them, LORD. You will preserve them from this generation forever.",
    "The wicked walk on every side, when what is vile is exalted among the sons of men.",
];
