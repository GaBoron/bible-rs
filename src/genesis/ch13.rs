use crate::Trace;

#[derive(PartialEq, Eq)]
enum Camp {
    Shared,
    Canaan,
    JordanPlain,
    BySodom,
    Mamre,
}
struct Herds {
    abram: Camp,
    lot: Camp,
    shared_pasture: bool,
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut camps = Herds {
        abram: Camp::Shared,
        lot: Camp::Shared,
        shared_pasture: true,
    };
    t.note(
        1,
        "Abram, Sarai, their possessions, and Lot leave Egypt for the Negev.",
    );
    t.note(2, "Abram is rich in livestock, silver, and gold.");
    t.note(
        3,
        "Abram goes back to the site of his first camp between Bethel and Ai.",
    );
    t.note(4, "At the earlier altar Abram calls on the LORD.");
    t.note(5, "Lot also has flocks, herds, and tents.");
    // 13:6–12 makes the shortage of shared pasture the reason to separate; Abram offers Lot first choice.
    camps.shared_pasture = false;
    t.note(
        6,
        "Their combined possessions are more than the land can support together.",
    );
    t.note(
        7,
        "Their herdsmen quarrel; Canaanites and Perizzites also live in the land.",
    );
    t.note(
        8,
        "Abram appeals to Lot not to quarrel: they are kin, and their herdsmen should not fight.",
    );
    t.note(
        9,
        "Abram offers Lot first choice: whichever direction Lot takes, Abram will take the other.",
    );
    t.note(10,"Lot sees the well-watered Jordan plain toward Zoar, like the LORD's garden or Egypt before the destruction of Sodom and Gomorrah.");
    assert!(!camps.shared_pasture);
    camps.lot = Camp::JordanPlain;
    camps.abram = Camp::Canaan;
    t.note(
        11,
        "Lot chooses the Jordan plain and travels east, separating from Abram.",
    );
    assert!(camps.lot == Camp::JordanPlain && camps.abram == Camp::Canaan);
    camps.lot = Camp::BySodom;
    t.note(
        12,
        "Abram stays in Canaan while Lot camps near Sodom among the towns of the plain.",
    );
    t.note(13, "Sodom's people are exceedingly wicked before the LORD.");
    t.note(
        14,
        "After Lot leaves, the LORD tells Abram to look north, south, east, and west.",
    );
    t.note(
        15,
        "God promises all the visible land to Abram and his offspring forever.",
    );
    t.note(
        16,
        "Abram's offspring will be as uncountable as the dust of the earth.",
    );
    t.note(
        17,
        "The LORD tells Abram to walk the length and breadth of the promised land.",
    );
    camps.abram = Camp::Mamre;
    t.note(
        18,
        "Abram settles among the oaks of Mamre at Hebron and builds an altar to the LORD.",
    );
    assert!(camps.abram == Camp::Mamre && camps.lot == Camp::BySodom);
    t
}
