use crate::world::{ABRAHAM, SARAH};
use crate::{Heir, Trace, World};

// Genesis 17 includes household males regardless of how they entered the house.
fn sign_required(male: bool, age_days: u32, minimum: u8) -> bool {
    male && age_days >= u32::from(minimum)
}

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.covenants.abraham_heir, Some(Heir::AbramOffspring));
    let abram_age: u16 = 99;
    let ishmael_age = abram_age - world.person(ABRAHAM).unwrap().ages["Ishmael born"];
    world.age(ABRAHAM, "covenant sign", abram_age);
    world.age("Ishmael", "covenant sign", ishmael_age);
    t.note(
        1,
        format!(
            "At {abram_age}, {} meets the LORD, God Almighty, who calls him to walk blamelessly.",
            world.person(ABRAHAM).unwrap().name
        ),
    );
    t.note(
        2,
        "God declares a covenant and promises to multiply Abram greatly.",
    );
    t.note(3, "Abram falls on his face and God speaks.");
    t.note(4, "Abram is to father a multitude of nations.");
    let old = world.person(ABRAHAM).unwrap().name;
    world.rename(ABRAHAM, "Abraham");
    t.note(
        5,
        format!(
            "{old} is renamed {} because he is made father of many nations.",
            world.person(ABRAHAM).unwrap().name
        ),
    );
    t.note(6, "Many peoples and kings will come from Abraham.");
    t.note(
        7,
        "God makes the covenant enduring for Abraham and his descendants and will be their God.",
    );
    t.note(
        8,
        "God gives Canaan, the land of his sojourn, as an enduring possession.",
    );
    t.note(
        9,
        "Abraham and his descendants are told to keep the covenant across their generations.",
    );
    t.note(
        10,
        "Circumcision is required of the males of the household.",
    );
    t.note(11, "The mark in the flesh is a sign of the covenant.");
    world.covenants.abraham_sign_age_days = Some(8);
    t.note(12,format!("The sign is required at {} days for males in the family, whether born in the household or bought from foreigners.",world.covenants.abraham_sign_age_days.unwrap()));
    let minimum = world.covenants.abraham_sign_age_days.unwrap();
    assert!(sign_required(true, 8, minimum) && !sign_required(true, 7, minimum));
    t.note(
        13,
        "Those born or bought into the house both bear the covenant sign.",
    );
    t.note(
        14,
        "An uncircumcised male who breaks this covenant is to be cut off from his people.",
    );
    let old = world.person(SARAH).unwrap().name;
    world.rename(SARAH, "Sarah");
    t.note(
        15,
        format!("{old} is renamed {}.", world.person(SARAH).unwrap().name),
    );
    t.note(
        16,
        "God promises to bless Sarah with a son, and to make her a mother of nations and kings.",
    );
    t.note(17,"Abraham falls on his face and laughs at the thought of a child to a man of one hundred and a woman of ninety.");
    t.note(18, "Abraham asks that Ishmael might live before God.");
    world.covenants.abraham_heir = Some(Heir::Named("Isaac"));
    world.promised_children.insert(SARAH, "Isaac");
    t.note(
        19,
        format!(
            "God names Sarah's promised son {} and establishes the covenant with his descendants.",
            world.promised_children[SARAH]
        ),
    );
    world.covenants.ishmael_princes = Some(12);
    t.note(20,"God hears the request for Ishmael: he will be fruitful, father twelve princes, and become a great nation.");
    world.covenants.isaac_birth_promised = true;
    t.note(21,"The specific covenant is with Isaac, whom Sarah is to bear at the appointed time next year.");
    t.note(22, "God finishes speaking and goes up from Abraham.");
    assert!(world.person("Ishmael").unwrap().parents.contains(ABRAHAM));
    for (id, years) in [(ABRAHAM, abram_age), ("Ishmael", ishmael_age)] {
        assert!(sign_required(true, u32::from(years) * 365, minimum));
        world.person_mut(id).covenant_sign = true;
    }
    t.note(
        23,
        "Abraham marks Ishmael and the eligible men of the household that same day as God directs.",
    );
    t.note(
        24,
        format!("Abraham is {abram_age} when he is circumcised."),
    );
    t.note(
        25,
        format!("Ishmael is {ishmael_age} when he is circumcised."),
    );
    t.note(26, "Abraham and Ishmael receive the sign on the same day.");
    t.note(27,"The household's men, both those born in the house and those acquired from foreigners, receive it with him.");
}
