use crate::world::{ABRAHAM, BurialDeed, SARAH};
use crate::{Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    const FIELD: &str = "Machpelah";
    const CITY: &str = "Hebron";
    const PRICE: u16 = 400;

    world.person_mut(SARAH).lifespan = Some(127);
    t.note(1, "Sarah lives a hundred and twenty-seven years.");
    world.move_to(SARAH, CITY);
    world.die(SARAH);
    world.move_to(ABRAHAM, CITY);
    t.note(
        2,
        "Sarah dies at Kiriath Arba, also called Hebron. Abraham comes to mourn her.",
    );
    t.note(
        3,
        "Abraham rises from beside her and addresses the sons of Heth.",
    );
    t.note(
        4,
        "As a resident foreigner he asks for a burial plot of his own.",
    );
    t.note(5, "The sons of Heth answer him.");
    t.note(
        6,
        "They call him a prince of God and offer the best of their tombs to bury her.",
    );
    t.note(7, "Abraham bows to the people of the land.");
    t.note(
        8,
        "He asks them to appeal on his behalf to Ephron son of Zohar.",
    );
    t.note(9,"He wants to buy the cave at the edge of Ephron's field at full price for a family burial place.");
    world.record("Zohar", "Zohar");
    world.parentage("Zohar", "Ephron", "Ephron");
    t.note(
        10,
        "Ephron answers before the sons of Heth and the others passing through the city gate.",
    );
    t.note(
        11,
        "Ephron offers both field and cave publicly and tells Abraham to bury his dead.",
    );
    t.note(12, "Abraham bows before them again.");
    t.note(
        13,
        "He insists that Ephron take payment for the field before he buries Sarah.",
    );
    t.note(14, "Ephron replies to Abraham.");
    t.note(
        15,
        format!("Ephron names {PRICE} shekels of silver and again tells Abraham to bury his dead."),
    );
    t.note(16,format!("Abraham weighs out {PRICE} shekels by the merchants' standard in the witnesses' hearing."));

    // Payment and public conveyance precede interment; preserve the parcel and
    // its title for the later family burial, not just an asset label.
    world.places.insert(FIELD);
    let deed = world
        .burial_deeds
        .entry(FIELD)
        .or_insert_with(|| BurialDeed {
            owner: ABRAHAM,
            former_owner: "Ephron",
            price_shekels: PRICE,
            contents: ["field", "cave", "trees within the boundary"],
            buried: Default::default(),
        });
    t.note(
        17,
        format!(
            "The parcel at {FIELD} before Mamre includes its {}.",
            deed.contents.join(", ")
        ),
    );
    t.note(
        18,
        "It is transferred to Abraham in the presence of those at the city gate.",
    );
    deed.buried.insert(SARAH);
    t.note(
        19,
        "Only then does Abraham bury Sarah in the cave before Mamre, at Hebron in Canaan.",
    );
    t.note(
        20,
        "The field and cave stand deeded to Abraham as a burial property.",
    );
}
