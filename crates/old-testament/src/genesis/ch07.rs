use super::ch06::{FLOOD_DAYS, NOAH_SONS};
use crate::{ArkStage, Trace, World};

use bible_core::flood::{ArkAnimal, BoardingRules, FloodDate};

pub(super) const RAIN_DAYS: u8 = 40;

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.ark.stage, ArkStage::Prepared);
    assert!(world.ark.provisions);
    assert!(world.covenants.noah_promised);
    t.note(
        1,
        "The LORD calls the household aboard because he sees Noah as righteous in that generation.",
    );
    let boarding = BoardingRules { clean_pairs: 7, not_clean_pairs: 1, bird_pairs: 7 };
    world.ark.animal_boarding_rules = Some(boarding);
    // 7:2–3 gives the boarding counts in pairs; do not conflate this with 6:19's general command.
    t.note(
        2,
        format!(
            "Take {} pairs of each clean kind and {} pair of each unclean kind.",
            boarding.pairs(ArkAnimal::Clean),
            boarding.pairs(ArkAnimal::NotClean)
        ),
    );
    t.note(
        3,
        format!(
            "Take {} pairs of the birds to preserve their seed on earth.",
            boarding.pairs(ArkAnimal::Bird)
        ),
    );
    t.note(4, format!("In seven days the LORD will send rain for {RAIN_DAYS} days and nights and wipe living things from the ground."));
    t.note(5, "Noah does all that the LORD commands.");
    world.age("Noah", "flood", 600);
    t.note(6, "Noah is six hundred years old when the flood comes.");
    // 7:13 restates the boarding party; it does not board anyone a second time.
    for (husband, wife) in [
        ("Noah", "Noah's wife"),
        ("Shem", "Shem's wife"),
        ("Ham", "Ham's wife"),
        ("Japheth", "Japheth's wife"),
    ] {
        world.born(wife, wife, &[]);
        world.marry(husband, wife);
        world.ark.passengers.extend([husband, wife]);
        world.relocate(&[husband, wife], "Ark");
    }
    world.ark.stage = ArkStage::Loaded;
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
    world.ark.flood.began = Some(FloodDate::new(600, 2, 17));
    t.note(11, "Year 600, month 2, day 17: the fountains of the deep break open and the windows of the sky open.");
    world.ark.flood.rain_days_and_nights = Some(RAIN_DAYS);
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
    if world.ark.stage == ArkStage::Loaded {
        world.ark.stage = ArkStage::Sealed;
        t.note(
            16,
            "The passengers go in as commanded, and the LORD shuts Noah in.",
        );
    }
    if world.ark.stage == ArkStage::Sealed {
        world.ark.stage = ArkStage::Afloat;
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
    world.apply_flood();
    t.note(21, "The moving life on earth dies: birds, livestock, wild animals, creeping things, and people.");
    t.note(22, "All on dry land with the breath of life die.");
    t.note(
        23,
        "Life on the ground is swept away; only Noah and those with him in the ark remain.",
    );
    world.ark.flood_days = Some(FLOOD_DAYS);
    t.note(24, format!("The waters prevail for {FLOOD_DAYS} days."));
    assert_eq!(world.ark.stage, ArkStage::Afloat);
}
