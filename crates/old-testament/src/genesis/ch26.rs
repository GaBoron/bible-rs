use crate::{Structure, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    w.relocate(&["Isaac", "Rebekah"], "Gerar");
    t.note(
        1,
        "A new famine, distinct from Abraham's, sends Isaac to Abimelech at Gerar.",
    );
    t.note(
        2,
        "The LORD tells Isaac not to go down to Egypt but to dwell where he directs.",
    );
    let inherited_oath = w.covenants.abraham_land.expect("the earlier land covenant");
    t.note(3,format!("Stay and be blessed, the LORD says; the oath to Abraham for land from the {} to the {} stands.",inherited_oath.0,inherited_oath.1));
    t.note(4,"God promises offspring like the stars, the land, and blessing for all nations through that offspring.");
    t.note(5, "God recalls Abraham's obedience to his decrees.");
    t.note(6, "Isaac stays in Gerar.");
    t.note(7,"Asked about Rebekah, Isaac calls her his sister for fear that her beauty will cost him his life.");
    t.note(8,"After Isaac has lived there a long time, Abimelech sees him showing affection to Rebekah from a window.");
    let wife = w
        .person("Isaac")
        .unwrap()
        .spouses
        .iter()
        .map(|id| w.person(id).unwrap().name)
        .next()
        .unwrap();
    t.note(
        9,
        format!("Abimelech confronts Isaac: {wife} is his wife. Isaac explains his fear."),
    );
    t.note(
        10,
        "Abimelech says one of his people might have wronged the couple and incurred guilt.",
    );
    t.note(
        11,
        "Abimelech warns everyone not to harm Isaac or his wife.",
    );
    w.possessions("Isaac", &["harvest"]);
    w.isaac_gerar_harvest_multiple = Some(100);
    t.note(
        12,
        "Isaac sows and reaps a hundred times what he sowed that year; the LORD blesses him.",
    );
    t.note(13, "His wealth continues to increase.");
    w.possessions("Isaac", &["flocks", "herds", "servants"]);
    t.note(
        14,
        "Isaac has flocks, herds, and a large household, and the Philistines envy him.",
    );
    t.note(
        15,
        "The Philistines block the old wells Abraham's servants had dug.",
    );
    t.note(
        16,
        "Abimelech asks Isaac to leave because he has grown so powerful.",
    );
    w.relocate(&["Isaac", "Rebekah"], "Valley of Gerar");
    t.note(17, "Isaac camps and lives in the valley of Gerar.");
    // The text names no individual well in the restored group; preserve the
    // earlier named Beersheba title rather than relabeling it as a new well.
    t.note(
        18,
        "He reopens his father's wells in the valley and retains their old names.",
    );
    t.note(19, "His servants find a well of flowing water.");
    for (verse, name, text) in [
        (
            20,
            "Esek",
            "Gerar's herdsmen claim the water and quarrel, so Isaac calls the well",
        ),
        (
            21,
            "Sitnah",
            "They quarrel over another well, so he calls it",
        ),
    ] {
        w.build("Valley of Gerar", name, Structure::Well);
        w.disputed_wells.insert(name);
        t.note(verse, format!("{text} {name}."));
    }
    w.build("Valley of Gerar", "Rehoboth", Structure::Well);
    w.well_claims.insert("Rehoboth", "Isaac");
    t.note(22,"No one contests the next well. Isaac calls it Rehoboth, for the LORD has made room for them to flourish.");
    w.relocate(&["Isaac", "Rebekah"], "Beersheba");
    t.note(23, "Isaac goes to Beersheba.");
    t.note(24,"The LORD appears that night as Abraham's God, promising blessing, presence, and descendants for Abraham's sake.");
    w.build("Beersheba", "Isaac’s altar", Structure::Altar);
    t.note(
        25,
        "Isaac builds an altar, calls on the LORD, and pitches his tent. His servants dig a well.",
    );
    w.born("Ahuzzath", "Ahuzzath", &[]);
    t.note(
        26,
        "Abimelech visits with his friend Ahuzzath and army commander Phicol.",
    );
    t.note(
        27,
        "Isaac asks why they visit after sending him away in hostility.",
    );
    t.note(
        28,
        "They say they see the LORD is with him and ask for a covenant by oath.",
    );
    t.note(
        29,
        "They ask him to do no harm, claiming their own kindness and peaceful treatment.",
    );
    t.note(30, "Isaac serves them a feast.");
    // This oath does not replace the agreement with Abraham recorded in 21.
    w.agreements.insert(("Isaac", "Abimelech", "Beersheba"));
    t.note(
        31,
        "They swear to one another the next morning and part in peace.",
    );
    t.note(
        32,
        "On the same day the servants report that they have found water.",
    );
    w.build("Beersheba", "Shibah", Structure::Well);
    w.well_claims.insert("Shibah", "Isaac");
    t.note(
        33,
        "Isaac calls the well Shibah; the city's name is Beersheba.",
    );
    w.age("Esau", "Hittite marriages", 40);
    for (father, id, name) in [
        ("Beeri", "Judith", "Judith"),
        ("Elon", "Basemath (Elon)", "Basemath"),
    ] {
        w.record(father, father);
        w.born(id, name, &[father]);
        w.marry("Esau", id);
    }
    t.note(34,"At forty Esau marries Judith daughter of Beeri and Basemath daughter of Elon, both Hittite.");
    t.note(35, "These marriages grieve Isaac and Rebekah.");
}
