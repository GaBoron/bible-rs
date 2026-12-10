use super::ch06::{FLOOD_DAYS, NOAH_SONS};
use crate::Trace;

#[derive(Clone, Copy)]
enum Kind {
    Clean,
    NotClean,
    Bird,
}

fn pairs(kind: Kind) -> u8 {
    match kind {
        Kind::Clean | Kind::Bird => 7,
        Kind::NotClean => 1,
    }
}

pub(super) const RAIN_DAYS: u8 = 40;

#[derive(PartialEq, Eq)]
enum Ark {
    TakingPassengers,
    Shut,
    Afloat,
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut ark = Ark::TakingPassengers;
    t.note(
        1,
        "The LORD calls the household aboard because he sees Noah as righteous in that generation.",
    );
    // 7:2–3 gives the boarding counts in pairs; do not conflate this with 6:19's general command.
    t.note(
        2,
        format!(
            "Take {} pairs of each clean kind and {} pair of each unclean kind.",
            pairs(Kind::Clean),
            pairs(Kind::NotClean)
        ),
    );
    t.note(
        3,
        format!(
            "Take {} pairs of the birds to preserve their seed on earth.",
            pairs(Kind::Bird)
        ),
    );
    t.note(4, format!("In seven days the LORD will send rain for {RAIN_DAYS} days and nights and wipe living things from the ground."));
    t.note(5, "Noah does all that the LORD commands.");
    t.note(6, "Noah is six hundred years old when the flood comes.");
    t.note(7, "The household enters the ark to escape the floodwaters.");
    t.note(
        8,
        "The entrants include clean and unclean animals, birds, and creeping things.",
    );
    t.note(
        9,
        "The animals come by pairs, male and female, as commanded.",
    );
    t.note(10, "After seven days the floodwaters arrive.");
    t.note(11, "Year 600, month 2, day 17: the fountains of the deep break open and the windows of the sky open.");
    t.note(12, format!("Rain falls for {RAIN_DAYS} days and nights."));
    t.note(
        13,
        format!(
            "That day Noah and his wife, {}, and their three wives enter.",
            NOAH_SONS.join(", ")
        ),
    );
    t.note(14, "Every sort of land animal, livestock, creeping thing, and bird is represented by its kind.");
    t.note(
        15,
        "Pairs of the creatures with the breath of life come to Noah.",
    );
    if ark == Ark::TakingPassengers {
        ark = Ark::Shut;
        t.note(
            16,
            "The passengers go in as commanded, and the LORD shuts Noah in.",
        );
    }
    if ark == Ark::Shut {
        ark = Ark::Afloat;
        t.note(
            17,
            format!("The flood rises for {RAIN_DAYS} days, lifting the ark off the ground."),
        );
    }
    t.note(
        18,
        "The waters increase greatly, and the ark floats on the surface.",
    );
    t.note(
        19,
        "Even the high mountains under the whole sky are covered.",
    );
    t.note(
        20,
        "The waters rise fifteen cubits above the covered mountains.",
    );
    t.note(21, "The moving life on earth dies: birds, livestock, wild animals, creeping things, and people.");
    t.note(22, "All on dry land with the breath of life die.");
    t.note(
        23,
        "Life on the ground is swept away; only Noah and those with him in the ark remain.",
    );
    t.note(24, format!("The waters prevail for {FLOOD_DAYS} days."));
    assert!(ark == Ark::Afloat);
    t
}
