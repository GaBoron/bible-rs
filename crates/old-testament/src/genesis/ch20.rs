use bible_core::abraham::GerarHandover;
use crate::world::{ABRAHAM, SARAH};
use crate::{Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.person(ABRAHAM).unwrap().name, "Abraham");
    world.relocate(&[ABRAHAM, SARAH], "Gerar");
    world.born("Abimelech", "Abimelech", &[]);
    world.move_to("Abimelech", "Gerar");
    t.note(
        1,
        "Abraham goes toward the Negev, between Kadesh and Shur, and sojourns in Gerar.",
    );
    world.move_to(SARAH, "Abimelech’s house");
    world.sarah_in_gerar = Some(GerarHandover {
        ruler: "Abimelech", woman: SARAH, sent_to_restore_her: false, restored_to: None,
        silver_pieces_reported: None, healed_household_members: None,
    });
    t.note(
        2,
        "Abraham calls Sarah his sister; Abimelech king of Gerar takes her.",
    );
    t.note(
        3,
        "God comes in a dream to warn Abimelech that the woman he took is already married.",
    );
    t.note(
        4,
        "Abimelech has not touched her and asks whether God would kill a righteous nation.",
    );
    t.note(
        5,
        "He says both had presented themselves as siblings; he took Sarah without guilty intent.",
    );
    t.note(
        6,
        "God acknowledges his innocence of intent and says he prevented him from touching her.",
    );
    if let Some(hearing) = &mut world.sarah_in_gerar { hearing.sent_to_restore_her = true; }
    t.note(7,"The king must return Sarah; Abraham is a prophet and will pray for him. Refusal will mean death for the king and his people.");
    t.note(
        8,
        "Early the next morning Abimelech tells the household, and they are afraid.",
    );
    t.note(
        9,
        "He summons Abraham and asks why he did what could bring such guilt upon the kingdom.",
    );
    t.note(
        10,
        "Abimelech asks what Abraham saw in Gerar that prompted it.",
    );
    t.note(11,"Abraham says he feared there was no fear of God there and that he would be killed for his wife.");
    // 20:12 first gives Sarah’s paternal relation; attach it to the existing Sarah.
    world.parentage("Terah", SARAH, "Sarah");
    t.note(
        12,
        "He says Sarah shares his father, but not his mother, and became his wife.",
    );
    t.note(13,"He explains that since leaving his father's house, he had asked Sarah to call him her brother wherever they traveled.");
    // 20:7 and 17: restore Sarah to the same household before Abraham intercedes.
    assert_eq!(
        world.person(SARAH).unwrap().place,
        Some("Abimelech’s house")
    );
    world.move_to(SARAH, world.person(ABRAHAM).unwrap().place.unwrap());
    world.possessions(ABRAHAM, &["sheep", "cattle", "servants"]);
    if let Some(hearing) = &mut world.sarah_in_gerar { hearing.restored_to = Some(ABRAHAM); }
    t.note(
        14,
        "Abimelech gives Abraham livestock and servants and returns Sarah to him.",
    );
    t.note(15, "Abimelech tells him to settle anywhere in his land.");
    world.possessions(ABRAHAM, &["Abimelech’s thousand pieces of silver"]);
    if let Some(hearing) = &mut world.sarah_in_gerar { hearing.silver_pieces_reported = Some(1000); }
    t.note(
        16,
        "He tells Sarah that a thousand pieces of silver are given as a public vindication.",
    );
    assert_eq!(
        world.person(SARAH).unwrap().place,
        world.person(ABRAHAM).unwrap().place
    );
    world.gerar_household_healed = true;
    if let Some(hearing) = &mut world.sarah_in_gerar { hearing.healed_household_members = Some(["Abimelech", "his wife", "his female servants"]); }
    t.note(17,"Abraham prays, and God heals Abimelech, his wife, and his servants so they can bear children.");
    t.note(
        18,
        "The LORD had closed the wombs of Abimelech's house because of Sarah.",
    );
}
