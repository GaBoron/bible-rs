use crate::world::{ABRAHAM, BabelProject, SARAH};
use crate::{Structure, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    // 11:1 resumes an earlier scene, not a reversal of the nations listed in chapter 10.
    assert!(world.places.contains("Babel"));
    world.babel.shared_speech = true;
    t.note(1, "The whole earth shares one speech and one language.");
    t.note(2, "Traveling east, the people settle a plain in Shinar.");
    t.note(
        3,
        "They fire bricks to stand for stone and use tar instead of mortar.",
    );
    world.babel.building = world.babel.shared_speech;
    world.babel.project = Some(BabelProject {
        site: "Shinar", masonry: "fired brick", binder: "tar",
        intended_works: [Structure::City, Structure::Tower], halted: false,
    });
    t.note(4, "They begin a city and a tower reaching skyward to make themselves a name and avoid scattering.");
    t.note(5, "The LORD comes down to see what they build.");
    assert!(world.babel.shared_speech && world.babel.building);
    t.note(6, "The LORD observes that one people with one language has begun this work and could do what they plan.");
    t.note(
        7,
        "The LORD resolves to confuse their language so they no longer understand one another.",
    );
    world.babel.shared_speech = false;
    world.babel.building = false;
    world.babel.scattered = true;
    if let Some(project) = &mut world.babel.project { project.halted = true; }
    if world.babel.scattered && !world.babel.building {
        t.note(
            8,
            "The workers scatter across the earth and stop building the city.",
        );
    }
    world.build("Shinar", "Babel", Structure::City);
    t.note(9, "The place is called Babel because their language was confused and they scattered from there.");
    world.age("Shem", "Arpachshad born", 100);
    t.note(
        10,
        "Shem fathers Arpachshad at one hundred, two years after the flood.",
    );
    t.note(
        11,
        "Shem lives five hundred years after the birth and has other sons and daughters.",
    );
    // 11:12–25 records the age at each named birth and the time afterward separately.
    for (i, (parent, child, birth_age, later)) in [
        ("Arpachshad", "Shelah", 35, 403),
        ("Shelah", "Eber", 30, 403),
        ("Eber", "Peleg", 34, 430),
        ("Peleg", "Reu", 30, 209),
        ("Reu", "Serug", 32, 207),
        ("Serug", "Nahor", 30, 200),
        ("Nahor", "Terah", 29, 119),
    ]
    .into_iter()
    .enumerate()
    {
        // The family has two Nahors; Terah's father and Terah's son are not the same.
        let parent_id = if parent == "Nahor" {
            "Nahor (elder)"
        } else {
            parent
        };
        let child_id = if child == "Nahor" {
            "Nahor (elder)"
        } else {
            child
        };
        world.parentage(parent_id, child_id, child);
        world.age(parent_id, "birth in Genesis 11", birth_age);
        let verse = 12 + 2 * i as u16;
        t.note(verse, format!("{parent} fathers {child} at {birth_age}."));
        t.note(
            verse + 1,
            format!("{parent} lives {later} more years and has other sons and daughters."),
        );
    }
    world.age("Terah", "genealogy heading", 70);
    for (id, name) in [
        (ABRAHAM, "Abram"),
        ("Nahor (younger)", "Nahor"),
        ("Haran", "Haran"),
    ] {
        world.born(id, name, &["Terah"]);
    }
    t.note(
        26,
        "Terah is seventy when the account names his sons Abram, Nahor, and Haran.",
    );
    world.born("Lot", "Lot", &["Haran"]);
    t.note(
        27,
        "Terah's family account begins with those three sons; Haran fathers Lot.",
    );
    world.move_to("Haran", "Ur of the Chaldees");
    world.die("Haran");
    t.note(
        28,
        "Haran dies during Terah's lifetime in his native Ur of the Chaldees.",
    );
    world.born(SARAH, "Sarai", &[]);
    world.born("Milcah", "Milcah", &["Haran"]);
    world.born("Iscah", "Iscah", &["Haran"]);
    world.marry(ABRAHAM, SARAH);
    world.marry("Nahor (younger)", "Milcah");
    t.note(
        29,
        "Abram marries Sarai; Nahor marries Milcah, the daughter of Haran, who also fathers Iscah.",
    );
    t.note(30, "Sarai has no child.");
    let (origin, intended, settlement) = ("Ur of the Chaldees", "Canaan", "Haran");
    world.relocate(&["Terah", ABRAHAM, "Lot", SARAH], settlement);
    t.note(31, format!("Terah takes Abram, Lot, and Sarai out of {origin} toward {intended}. They settle instead at {settlement}."));
    world.person_mut("Terah").lifespan = Some(205);
    world.die("Terah");
    t.note(
        32,
        format!("Terah lives two hundred and five years and dies in {settlement}."),
    );
}
