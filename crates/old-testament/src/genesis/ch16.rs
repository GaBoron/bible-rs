use crate::world::{ABRAHAM, SARAH};
use crate::{Structure, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.children_of(SARAH).count(), 0);
    world.record("Hagar", "Hagar").life = crate::Life::Alive;
    world.hagar_origin = Some("Egypt");
    world.hagar_served = Some(SARAH);
    world.move_to("Hagar", world.person(SARAH).unwrap().place.unwrap());
    t.note(
        1,
        "Sarai has borne Abram no child; Hagar is her Egyptian servant.",
    );
    t.note(2,"Sarai says the LORD has kept her from bearing and asks Abram to have a child through Hagar; he agrees.");
    world.marry(ABRAHAM, "Hagar");
    world.hagar_marriage_years_in_canaan = Some(10);
    t.note(
        3,
        "After ten years in Canaan, Sarai gives her servant Hagar to Abram as wife.",
    );
    world.pregnancy.insert("Hagar", ABRAHAM);
    t.note(
        4,
        "Hagar conceives and begins to regard Sarai with contempt.",
    );
    t.note(
        5,
        "Sarai blames Abram and calls on the LORD to judge between them.",
    );
    assert_eq!(
        world.person("Hagar").unwrap().place,
        world.person(SARAH).unwrap().place
    );
    world.move_to("Hagar", "Road to Shur");
    t.note(
        6,
        "Abram leaves Hagar in Sarai's power. Sarai deals harshly with her, and Hagar flees.",
    );
    t.note(
        7,
        "The LORD's angel finds Hagar at a wilderness spring on the road to Shur.",
    );
    t.note(
        8,
        "Asked where she came from and where she is going, Hagar says she is fleeing Sarai.",
    );
    t.note(
        9,
        "The angel tells Hagar to return and submit to her mistress.",
    );
    t.note(
        10,
        "The angel promises that Hagar's descendants will be too numerous to count.",
    );
    // 16:11 supplies the child's name before the birth recorded in verse 15.
    world.promised_children.insert("Hagar", "Ishmael");
    t.note(
        11,
        format!(
            "The angel says her son will be named {} because the LORD has heard her suffering.",
            world.promised_children["Hagar"]
        ),
    );
    t.note(12,"He will be like a wild donkey among people, in conflict with others and opposed to his brothers.");
    t.note(
        13,
        "Hagar calls the LORD the God who sees, marveling that she has seen him and stayed alive.",
    );
    world.build(
        "Between Kadesh and Bered",
        "Beer Lahai Roi",
        Structure::Well,
    );
    t.note(
        14,
        "The well is named Beer Lahai Roi, between Kadesh and Bered.",
    );
    assert_eq!(world.person("Hagar").unwrap().place, Some("Road to Shur"));
    let father = world.pregnancy.remove("Hagar").expect("child's father");
    let child = world.promised_children["Hagar"];
    world.born(child, child, &[father, "Hagar"]);
    let home = world.person(father).unwrap().place.unwrap();
    world.relocate(&["Hagar", child], home);
    t.note(
        15,
        format!(
            "Hagar bears Abram a son, and Abram names him {}.",
            world.promised_children["Hagar"]
        ),
    );
    world.age(ABRAHAM, "Ishmael born", 86);
    world.age("Ishmael", "birth", 0);
    t.note(16, "Abram is eighty-six when Hagar bears Ishmael.");
}
