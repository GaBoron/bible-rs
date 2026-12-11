use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    super::trace_verses(VERSES, t, |v| match v {
        2 => w.hosea.silver_payment_shekels = Some(15),
        _ => {}
    });
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "The LORD said to me, “Go again, love a woman loved by another, and an adulteress, even as the LORD loves the children of Israel, though they turn to other gods, and love cakes of raisins.”",
    "So I bought her for myself for fifteen pieces of silver and a homer and a half of barley.",
    "I said to her, “You shall stay with me many days. You shall not play the prostitute, and you shall not be with any other man. I will also be so toward you.”",
    "For the children of Israel shall live many days without king, without prince, without sacrifice, without sacred stone, and without ephod or idols.",
    "Afterward the children of Israel shall return and seek the LORD their God, and David their king, and shall come with trembling to the LORD and to his blessings in the last days.",
];
