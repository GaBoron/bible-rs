use bible_core::abraham::LotResidence;
use crate::world::{ABRAHAM, SARAH};
use crate::{Structure, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.person(ABRAHAM).unwrap().place, Some("Out of Egypt"));
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Negev");
    t.note(
        1,
        "Abram, Sarai, their possessions, and Lot leave Egypt for the Negev.",
    );
    world.possessions(ABRAHAM, &["herds", "silver", "gold"]);
    t.note(2, "Abram is rich in livestock, silver, and gold.");
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Bethel–Ai");
    t.note(
        3,
        "Abram goes back to the site of his first camp between Bethel and Ai.",
    );
    assert!(world.buildings["Bethel–Ai"].contains(&("Abram’s altar", Structure::Altar)));
    t.note(4, "At the earlier altar Abram calls on the LORD.");
    world.possessions("Lot", &["flocks", "herds", "tents"]);
    t.note(5, "Lot also has flocks, herds, and tents.");
    // 13:6–12 makes the shortage of shared pasture the reason to separate; Abram offers Lot first choice.
    let same_camp = world.person(ABRAHAM).unwrap().place == world.person("Lot").unwrap().place;
    let both_have_livestock = [ABRAHAM, "Lot"]
        .into_iter()
        .all(|id| world.person(id).unwrap().assets.contains("herds"));
    let crowded = same_camp && both_have_livestock;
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
    assert!(crowded);
    world.move_to("Lot", "Jordan plain");
    world.relocate(&[ABRAHAM, SARAH], "Canaan");
    t.note(
        11,
        "Lot chooses the Jordan plain and travels east, separating from Abram.",
    );
    world.move_to("Lot", "Sodom");
    world.lot_residence = Some(LotResidence::TentsTowardSodom);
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
    world.relocate(&[ABRAHAM, SARAH], "Mamre");
    world.build("Mamre", "Abram’s altar", Structure::Altar);
    t.note(
        18,
        "Abram settles among the oaks of Mamre at Hebron and builds an altar to the LORD.",
    );
}
