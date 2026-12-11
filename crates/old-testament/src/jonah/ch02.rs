use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    super::trace_verses(VERSES, t, |v| match v {
        10 => w.jonah.released_to_dry_land = w.jonah.days_inside_fish.is_some(),
        _ => {}
    });
}

// World English Bible (engwebp), public domain.
const VERSES: &[&str] = &[
    "Then Jonah prayed to the LORD, his God, out of the fish’s belly.",
    "He said, “I called because of my affliction to the LORD. He answered me. Out of the belly of Sheol I cried. You heard my voice.",
    "For you threw me into the depths, in the heart of the seas. The flood was all around me. All your waves and your billows passed over me.",
    "I said, ‘I have been banished from your sight; yet I will look again toward your holy temple.’",
    "The waters surrounded me, even to the soul. The deep was around me. The weeds were wrapped around my head.",
    "I went down to the bottoms of the mountains. The earth barred me in forever; yet you have brought my life up from the pit, LORD my God.",
    "“When my soul fainted within me, I remembered the LORD. My prayer came in to you, into your holy temple.",
    "Those who regard vain idols forsake their own mercy.",
    "But I will sacrifice to you with the voice of thanksgiving. I will pay that which I have vowed. Salvation belongs to the LORD.”",
    "Then the LORD spoke to the fish, and it vomited out Jonah on the dry land.",
];
