use crate::world::{ENOCH_CAIN, LAMECH_CAIN, Life, Structure};
use crate::{Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    world.born("Cain", "Cain", &["Adam", "Eve"]);
    t.note(
        1,
        "Eve gives birth to Cain and credits the LORD for the child.",
    );
    world.born("Abel", "Abel", &["Adam", "Eve"]);
    world.possessions("Abel", &["flock"]);
    t.note(2, "Abel is born next and keeps sheep; Cain works the soil.");
    t.note(3, "Cain offers produce from the ground to the LORD.");
    t.note(
        4,
        "Abel brings firstborn animals and their fat. The LORD regards Abel and his offering.",
    );
    t.note(
        5,
        "The LORD does not regard Cain and his offering. Cain grows angry and his face falls.",
    );
    t.note(
        6,
        "The LORD asks Cain why he is angry and why his face has fallen.",
    );
    t.note(7, "Doing well can lift his face; otherwise sin waits at the door, and Cain must rule over it.");
    // 4:8–12: Abel's death is a narrative state change; Cain's denial does not undo it.
    world.relocate(&["Cain", "Abel"], "Field outside Eden");
    if world.person("Abel").unwrap().life == Life::Alive {
        world.die("Abel");
        t.note(
            8,
            "Cain calls Abel out to the field and kills his brother there.",
        );
    }
    t.note(
        9,
        "The LORD asks where Abel is. Cain denies knowing and asks if he is his brother's keeper.",
    );
    assert_eq!(world.person("Abel").unwrap().life, Life::Dead);
    t.note(10, "Abel's blood calls out to the LORD from the ground.");
    t.note(
        11,
        "The ground that received Abel's blood becomes the source of Cain's curse.",
    );
    world.cursed_ground.insert("Cain");
    t.note(
        12,
        "The soil will no longer give Cain its strength; he will wander as a fugitive.",
    );
    t.note(13, "Cain says the punishment is more than he can bear.");
    t.note(
        14,
        "Driven from the land and away from the LORD, he fears being killed by whoever finds him.",
    );
    // 4:15 protects Cain after judgment; 4:24 is a human boast, not a second grant.
    world.cain_protection = Some(7);
    t.note(15, format!("The LORD gives Cain a protective sign and pronounces {}fold vengeance if he is killed.", world.cain_protection.unwrap()));
    world.move_to("Cain", "Nod");
    t.note(
        16,
        "Cain leaves the LORD's presence and settles in Nod, east of Eden.",
    );
    // The account names neither her nor her parents; her role is explicit.
    world.record("Cain's wife", "Unnamed wife of Cain");
    world.marry("Cain", "Cain's wife");
    world.born(ENOCH_CAIN, "Enoch", &["Cain", "Cain's wife"]);
    world.build("Nod", "Enoch", Structure::City);
    t.note(
        17,
        "Cain's wife bears Enoch. Cain builds a city and names it for his son.",
    );
    let descent = ["Enoch", "Irad", "Mehujael", "Methushael", "Lamech"];
    for (parent, id, name) in [
        (ENOCH_CAIN, "Irad", "Irad"),
        ("Irad", "Mehujael", "Mehujael"),
        ("Mehujael", "Methushael", "Methushael"),
        ("Methushael", LAMECH_CAIN, "Lamech"),
    ] {
        world.parentage(parent, id, name);
    }
    t.note(
        18,
        format!("Cain's line continues: {}.", descent.join(" → ")),
    );
    for wife in ["Adah", "Zillah"] {
        world.record(wife, wife);
        world.marry(LAMECH_CAIN, wife);
    }
    t.note(19, "Lamech marries Adah and Zillah.");
    world.born("Jabal", "Jabal", &[LAMECH_CAIN, "Adah"]);
    t.note(
        20,
        "Adah bears Jabal, ancestor of the tent dwellers with livestock.",
    );
    world.born("Jubal", "Jubal", &[LAMECH_CAIN, "Adah"]);
    t.note(
        21,
        "Jabal's brother Jubal is ancestor of those who play harp and pipe.",
    );
    for child in ["Tubal Cain", "Naamah"] {
        world.born(child, child, &[LAMECH_CAIN, "Zillah"]);
    }
    t.note(22, "Zillah bears Tubal Cain, who forges cutting tools in bronze and iron; his sister is Naamah.");
    t.note(
        23,
        "Lamech calls on his wives to listen and claims he killed a man for wounding him.",
    );
    t.note(
        24,
        format!(
            "Lamech boasts of seventy-sevenfold vengeance against Cain's {}fold.",
            world.cain_protection.unwrap()
        ),
    );
    world.born("Seth", "Seth", &["Adam", "Eve"]);
    t.note(
        25,
        "Eve bears Seth, the child she says God has given in place of Abel, whom Cain killed.",
    );
    world.born("Enosh", "Enosh", &["Seth"]);
    t.note(
        26,
        "Seth names his son Enosh. At that time people begin to call on the LORD's name.",
    );
}
