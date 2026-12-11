use bible_core::abraham::SodomAppeal;
use crate::world::{ABRAHAM, SARAH};
use crate::{Heir, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    let guests = 3;
    assert_eq!(world.person(ABRAHAM).unwrap().place, Some("Mamre"));
    t.note(
        1,
        "The LORD appears near the oaks of Mamre while Abraham sits at his tent in the day's heat.",
    );
    t.note(
        2,
        format!("Abraham sees {guests} men, runs to meet them, and bows to the earth."),
    );
    t.note(3, "He asks the visitor not to pass by his servant.");
    t.note(
        4,
        "He offers water to wash their feet and a place to rest under the tree.",
    );
    t.note(
        5,
        "He offers bread before they continue. They accept his hospitality.",
    );
    t.note(
        6,
        "Abraham asks Sarah to hurry and make cakes from three seahs of fine meal.",
    );
    t.note(
        7,
        "He chooses a tender calf and a servant hurries to prepare it.",
    );
    let meal = ["butter", "milk", "the calf"];
    t.note(
        8,
        format!(
            "Abraham serves {} and stands nearby while the visitors eat under the tree.",
            meal.join(", ")
        ),
    );
    t.note(
        9,
        "They ask where Sarah is; Abraham says she is in the tent.",
    );
    assert!(world.covenants.isaac_birth_promised);
    assert_eq!(
        world.covenants.abraham_heir,
        Some(Heir::Named(world.promised_children[SARAH]))
    );
    t.note(10,"The visitor promises to return about this time next year, when Sarah will have a son. She hears from the tent door.");
    t.note(
        11,
        "Abraham and Sarah are old, and Sarah is past childbearing.",
    );
    t.note(
        12,
        "Sarah laughs inwardly at the thought, with both of them so old.",
    );
    t.note(
        13,
        "The LORD asks Abraham why Sarah laughed about bearing a child in old age.",
    );
    t.note(
        14,
        "Is anything too hard for the LORD? The appointed time for a son will come around.",
    );
    t.note(
        15,
        "Sarah denies laughing out of fear. The LORD says she did.",
    );
    t.note(
        16,
        "The visitors rise and look toward Sodom; Abraham walks with them to see them off.",
    );
    t.note(
        17,
        "The LORD considers whether to hide his plans from Abraham.",
    );
    t.note(
        18,
        "Abraham will become a mighty nation and all the nations will be blessed in him.",
    );
    t.note(19,"He is chosen to teach his house the LORD's way of righteousness and justice so the promise can be fulfilled.");
    t.note(
        20,
        "The LORD says the outcry against Sodom and Gomorrah is great and their sin grave.",
    );
    t.note(
        21,
        "He will go down to see whether the deeds match the outcry.",
    );
    t.note(
        22,
        "The visitors turn toward Sodom, but Abraham stands before the LORD.",
    );
    t.note(
        23,
        "Abraham approaches and asks whether the righteous will be swept away with the wicked.",
    );
    t.note(
        24,
        "He asks whether the city would be spared for fifty righteous people.",
    );
    t.note(
        25,
        "He appeals to the Judge of all the earth not to treat the righteous like the wicked.",
    );
    world.sodom_threshold = Some(50);
    world.sodom_appeal = Some(SodomAppeal { mediator: ABRAHAM, agreed_counts: vec![50] });
    t.note(
        26,
        format!(
            "The LORD agrees to spare the whole city if he finds {} righteous people.",
            world.sodom_threshold.unwrap()
        ),
    );
    t.note(
        27,
        "Calling himself dust and ashes, Abraham ventures to speak again.",
    );
    for (verse, threshold, appeal) in [
        (28, 45, "for want of five"),
        (29, 40, "again"),
        (30, 30, "asking the Lord not to be angry"),
        (31, 20, "venturing to speak again"),
        (32, 10, "asking one last time"),
    ] {
        // This is an agreed threshold, not a count of Sodom's residents.
        assert!(threshold < world.sodom_threshold.unwrap());
        world.sodom_threshold = Some(threshold);
        if let Some(plea) = &mut world.sodom_appeal { plea.agreed_counts.push(threshold); }
        t.note(verse,format!("Abraham pleads {appeal}; the LORD agrees not to destroy the city if {threshold} are found."));
    }
    t.note(
        33,
        "The LORD departs when the conversation ends, and Abraham goes home.",
    );
}
