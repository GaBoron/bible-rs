use crate::world::LOT_WIFE;
use crate::{Life, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.person("Lot").unwrap().place, Some("Sodom"));
    assert_eq!(world.sodom_threshold, Some(10));
    world.born(LOT_WIFE, LOT_WIFE, &[]);
    world.marry("Lot", LOT_WIFE);
    let family = [
        "Lot",
        LOT_WIFE,
        "Lot’s elder daughter",
        "Lot’s younger daughter",
    ];
    for daughter in &family[2..] {
        world.born(daughter, daughter, &["Lot", LOT_WIFE]);
    }
    world.relocate(&family, "Sodom");
    t.note(
        1,
        "Two angels reach Sodom in the evening. Lot sees them at the city gate and bows.",
    );
    t.note(
        2,
        "Lot offers lodging and water to wash their feet; at first they choose the street.",
    );
    t.note(
        3,
        "He insists. They accept, and he serves a feast with unleavened bread.",
    );
    t.note(
        4,
        "Before they sleep, men from across Sodom surround the house.",
    );
    t.note(
        5,
        "They demand that Lot hand over his guests for sexual violence.",
    );
    t.note(
        6,
        "Lot goes out to face them and shuts the door behind him.",
    );
    t.note(7, "Lot calls on them not to do this wrong.");
    t.note(
        8,
        "To spare his guests, Lot offers his two daughters to the mob instead.",
    );
    t.note(9,"The mob calls him a foreigner playing judge, threatens him too, and nearly breaks the door.");
    t.note(10, "The visitors pull Lot back inside and shut the door.");
    t.note(
        11,
        "The visitors blind those at the door, who tire themselves searching for it.",
    );
    t.note(
        12,
        "The visitors urge Lot to take every relative he has in the city out with him.",
    );
    t.note(13,"The great outcry has reached the LORD, and the visitors have been sent to destroy the place.");
    t.note(
        14,
        "Lot warns the men pledged to his daughters, but they think he is joking.",
    );
    t.note(
        15,
        "At dawn the angels urge Lot to take his wife and two daughters and leave.",
    );
    world.relocate(&family, "Outside Sodom");
    world.sodom_departure.led_out.extend(family);
    t.note(16,"Lot hesitates. In the LORD's mercy, the visitors take the four by the hands and lead them outside.");
    t.note(
        17,
        "They are told to flee, not to look back, and not to stop in the plain.",
    );
    world.sodom_departure.offered_refuge = Some("mountains");
    t.note(18, "Lot asks not to be sent to the mountains.");
    t.note(
        19,
        "Grateful for being spared, Lot fears he will die before reaching the mountains.",
    );
    t.note(20, "He asks instead to flee to a small town nearby.");
    world.spared_locations.insert("Zoar");
    world.sodom_departure.granted_refuge = Some("Zoar");
    t.note(
        21,
        "The request is granted; the town will not be overthrown.",
    );
    assert_ne!(world.person("Lot").unwrap().place, Some("Zoar"));
    t.note(
        22,
        "He is told to hurry, because the judgment waits for his arrival; the town is called Zoar.",
    );
    world.relocate(
        &["Lot", "Lot’s elder daughter", "Lot’s younger daughter"],
        "Zoar",
    );
    world.sodom_departure.arrival_named_at_refuge = Some("Lot");
    t.note(23, "The sun has risen when Lot reaches Zoar.");
    // The judgment waits for Lot to reach the granted refuge (19:21–24).
    assert_eq!(world.person("Lot").unwrap().place, Some("Zoar"));
    assert!(world.spared_locations.contains("Zoar"));
    world.destroyed_places.extend(["Sodom", "Gomorrah"]);
    t.note(24, "The LORD rains sulfur and fire on Sodom and Gomorrah.");
    t.note(
        25,
        "The cities, plain, inhabitants, and vegetation are overthrown.",
    );
    {
        world.person_mut(LOT_WIFE).life = Life::Transformed;
        world.move_to(LOT_WIFE, "Plain outside Sodom");
        t.note(26, "Lot's wife looks back and becomes a pillar of salt.");
    }
    t.note(
        27,
        "Early in the morning Abraham returns to the place where he stood before the LORD.",
    );
    t.note(
        28,
        "He looks across the plain and sees smoke rising like that from a furnace.",
    );
    t.note(
        29,
        "In destroying the cities, God remembers Abraham and sends Lot out of the overthrow.",
    );
    world.relocate(
        &["Lot", "Lot’s elder daughter", "Lot’s younger daughter"],
        "Mountain cave",
    );
    world.sodom_departure.later_hiding_place = Some("cave in the mountains");
    world.sodom_departure.later_companions_in_cave.extend(["Lot’s elder daughter", "Lot’s younger daughter"]);
    t.note(
        30,
        "Afraid to stay in Zoar, Lot settles in a mountain cave with his daughters.",
    );
    t.note(31,"The elder daughter says their father is old and they see no man with whom to have children.");
    t.note(
        32,
        "She proposes getting their father drunk and using him to continue the family line.",
    );
    t.note(
        33,
        "The elder acts on the plan that night while Lot is unaware of what happens.",
    );
    t.note(
        34,
        "The next day she urges her younger sister to repeat it for the family's sake.",
    );
    t.note(
        35,
        "The younger does so the second night, again without Lot's knowledge.",
    );
    t.note(36, "Both daughters become pregnant by their father.");
    // 19:37–38 closes with two genealogical identifications, not a further scene.
    for (verse, (mother, child, people)) in [
        (37, ("elder", "Moab", "Moabites")),
        (38, ("younger", "Ben Ammi", "Ammonites")),
    ] {
        t.note(
            verse,
            format!("The {mother} daughter bears {child}, ancestor of the {people}."),
        );
    }
}
