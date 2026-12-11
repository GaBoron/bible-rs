use super::ch06::NOAH_SONS;
use crate::{Structure, Trace, World};
fn add(world: &mut World, parent: &'static str, children: &[&'static str]) -> String {
    // The Table of Nations also calls peoples descendants. Keep that catalogue
    // separate from the household identities advanced in the story.
    let branch = world.clan_children.entry(parent).or_default();
    for name in children {
        if !branch.contains(name) {
            branch.push(name);
        }
    }
    children.join(", ")
}
pub fn run(world: &mut World, t: &mut Trace) {
    let [shem, ham, japheth] = NOAH_SONS;
    for id in NOAH_SONS {
        assert!(world.person(id).unwrap().parents.contains("Noah"));
    }
    t.note(
        1,
        format!(
            "After the flood, children are born to {}.",
            NOAH_SONS.join(", ")
        ),
    );
    t.note(
        2,
        format!(
            "Japheth: {}.",
            add(
                world,
                japheth,
                &[
                    "Gomer", "Magog", "Madai", "Javan", "Tubal", "Meshech", "Tiras"
                ]
            )
        ),
    );
    t.note(
        3,
        format!(
            "Gomer: {}.",
            add(world, "Gomer", &["Ashkenaz", "Riphath", "Togarmah"])
        ),
    );
    t.note(
        4,
        format!(
            "Javan: {}.",
            add(
                world,
                "Javan",
                &["Elishah", "Tarshish", "Kittim", "Dodanim"]
            )
        ),
    );
    t.note(
        5,
        "From these, coastland peoples divide by language, family, land, and nation.",
    );
    t.note(
        6,
        format!(
            "Ham: {}.",
            add(world, ham, &["Cush", "Mizraim", "Put", "Canaan"])
        ),
    );
    t.note(
        7,
        format!(
            "Cush: {}. Raamah: {}.",
            add(
                world,
                "Cush",
                &["Seba", "Havilah", "Sabtah", "Raamah", "Sabteca"]
            ),
            add(world, "Raamah", &["Sheba", "Dedan"])
        ),
    );
    // Only attach named people where the text also narrates personal actions.
    world.record("Cush (Ham)", "Cush");
    world.parentage(ham, "Cush (Ham)", "Cush");
    world.parentage("Cush (Ham)", "Nimrod", "Nimrod");
    t.note(
        8,
        format!(
            "Cush also fathers {}, who rises to be mighty on earth.",
            add(world, "Cush", &["Nimrod"])
        ),
    );
    t.note(
        9,
        "Nimrod is a hunter before the LORD and becomes proverbial for it.",
    );
    let seats = ["Babel", "Erech", "Accad", "Calneh"];
    world.places.extend(seats.into_iter().chain(["Shinar"]));
    world.kingdom_seats.entry("Nimrod").or_default().extend(seats);
    t.note(
        10,
        "His kingdom begins in Shinar: Babel, Erech, Accad, and Calneh.",
    );
    // WEB 10:11–12 names the cities; no claim that each was a seat of his kingdom.
    for city in ["Nineveh", "Rehoboth Ir", "Calah", "Resen"] {
        world.build("Assyria", city, Structure::City);
        world.places.insert(city);
    }
    t.note(
        11,
        "From Shinar he goes into Assyria and builds Nineveh, Rehoboth Ir, and Calah.",
    );
    t.note(
        12,
        "He also builds Resen, between Nineveh and the great city Calah.",
    );
    t.note(
        13,
        format!(
            "Mizraim: {}.",
            add(
                world,
                "Mizraim",
                &["Ludim", "Anamim", "Lehabim", "Naphtuhim"]
            )
        ),
    );
    t.note(
        14,
        format!(
            "Mizraim's line continues: {}. The Philistines descend from Casluhim.",
            add(world, "Mizraim", &["Pathrusim", "Casluhim", "Caphtorim"])
        ),
    );
    t.note(
        15,
        format!(
            "Canaan: {}. Sidon is the firstborn.",
            add(world, "Canaan", &["Sidon", "Heth"])
        ),
    );
    t.note(
        16,
        add(world, "Canaan", &["Jebusites", "Amorites", "Girgashites"]),
    );
    t.note(17, add(world, "Canaan", &["Hivites", "Arkites", "Sinites"]));
    t.note(
        18,
        format!(
            "{}; the Canaanite families spread out afterward.",
            add(world, "Canaan", &["Arvadites", "Zemarites", "Hamathites"])
        ),
    );
    t.note(19, "The Canaanite border runs from Sidon toward Gerar to Gaza, then toward Sodom, Gomorrah, Admah, and Zeboiim to Lasha.");
    t.note(
        20,
        "Ham's line is counted by families, languages, lands, and nations.",
    );
    t.note(
        21,
        "Shem, the elder brother of Japheth, is ancestor of all the children of Eber.",
    );
    t.note(
        22,
        format!(
            "Shem: {}.",
            add(
                world,
                shem,
                &["Elam", "Asshur", "Arpachshad", "Lud", "Aram"]
            )
        ),
    );
    t.note(
        23,
        format!(
            "Aram: {}.",
            add(world, "Aram", &["Uz", "Hul", "Gether", "Mash"])
        ),
    );
    // These are genealogical facts, not a replay of births in chronological time.
    world.parentage("Shem", "Arpachshad", "Arpachshad");
    world.parentage("Arpachshad", "Shelah", "Shelah");
    world.parentage("Shelah", "Eber", "Eber");
    t.note(
        24,
        format!(
            "Arpachshad → {} → {}.",
            add(world, "Arpachshad", &["Shelah"]),
            add(world, "Shelah", &["Eber"])
        ),
    );
    t.note(
        25,
        format!(
            "Eber fathers {}. The name Peleg recalls the earth being divided in his days.",
            add(world, "Eber", &["Peleg", "Joktan"])
        ),
    );
    for (verse, boys) in [
        (26, &["Almodad", "Sheleph", "Hazarmaveth", "Jerah"][..]),
        (27, &["Hadoram", "Uzal", "Diklah"][..]),
        (28, &["Obal", "Abimael", "Sheba"][..]),
        (29, &["Ophir", "Havilah", "Jobab"][..]),
    ] {
        t.note(
            verse,
            format!("Joktan's sons: {}.", add(world, "Joktan", boys)),
        );
    }
    assert_eq!(world.clan_children["Joktan"].len(), 13);
    t.note(
        30,
        "Joktan's line inhabits the land from Mesha toward Sephar, the eastern mountain.",
    );
    t.note(
        31,
        "Shem's line is counted by families, languages, lands, and nations.",
    );
    t.note(
        32,
        "The families of Noah's sons are the nations' lines of descent after the flood.",
    );
}
