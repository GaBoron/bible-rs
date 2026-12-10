use crate::{Structure, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let prior_vow = w.bethel_vow.expect("Genesis 28 Bethel vow");
    t.note(1,format!("God calls {prior_vow} to return to Bethel and build an altar where God appeared on the flight from Esau."));
    t.note(2,"Jacob tells his household to give up foreign gods, purify themselves, and change their clothes.");
    t.note(3,"They are to go to Bethel, where he will build an altar to God who answered and accompanied him.");
    // 35:4 does not itemize the objects. The previously recorded household
    // idols belong to the surrendered class; the text supplies no count.
    if w.person_mut("Rachel").assets.remove("Laban’s teraphim") {
        w.places.insert("Oak by Shechem");
    }
    t.note(4,"The household hands over foreign gods and earrings, and Jacob buries them beneath the oak near Shechem.");
    t.note(
        5,
        "Fear from God falls on the surrounding cities, and they do not pursue Jacob's sons.",
    );
    let mut household = vec!["Jacob", "Leah", "Rachel", "Bilhah", "Zilpah"];
    household.extend(w.children_of("Jacob"));
    w.relocate(&household, "Bethel");
    t.note(
        6,
        "Jacob and his people come to Luz, now Bethel, in Canaan.",
    );
    w.build("Bethel", "El Beth El", Structure::Altar);
    t.note(7,"He builds the altar and calls the place El Beth El for the revelation there when he fled his brother.");
    w.born("Deborah (nurse)", "Deborah", &[]);
    w.die("Deborah (nurse)");
    w.move_to("Deborah (nurse)", "Allon Bacuth");
    t.note(8,"Deborah, Rebekah's nurse, dies and is buried under the oak below Bethel called Allon Bacuth.");
    t.note(
        9,
        "God appears again after Jacob's return from Paddan Aram and blesses him.",
    );
    // Bethel repeats the name change at Peniel; the same stable person keeps it.
    w.rename("Jacob", "Israel");
    t.note(10, "God declares again that Jacob is to be named Israel.");
    t.note(
        11,
        "God Almighty promises nations, a company of peoples, and kings from him.",
    );
    t.note(
        12,
        "The land given to Abraham and Isaac is promised to him and his offspring.",
    );
    t.note(13, "God goes up from the place where he spoke.");
    w.build(
        "Bethel",
        "Pillar at the renewed blessing",
        Structure::Pillar,
    );
    t.note(
        14,
        "Jacob raises a stone pillar and pours out a drink offering and oil.",
    );
    t.note(15, "He calls the place Bethel.");
    w.relocate(&household, "Road to Ephrath");
    t.note(
        16,
        "On the way from Bethel to Ephrath, Rachel goes into hard labor.",
    );
    t.note(
        17,
        "The midwife tells her not to fear, for this is another son.",
    );
    w.born("Benjamin", "Benoni", &["Jacob", "Rachel"]);
    w.move_to("Benjamin", "Road to Ephrath");
    w.rename("Benjamin", "Benjamin");
    w.die("Rachel");
    t.note(
        18,
        "Dying, Rachel calls the child Benoni; his father calls him Benjamin.",
    );
    t.note(
        19,
        "Rachel is buried on the road to Ephrath, also called Bethlehem.",
    );
    w.build(
        "Road to Ephrath",
        "Rachel’s grave pillar",
        Structure::Pillar,
    );
    t.note(
        20,
        "Jacob puts a pillar on her grave, where the account says it remains.",
    );
    w.move_to("Jacob", "Beyond the tower of Eder");
    t.note(21, "Israel sets up his tent beyond the tower of Eder.");
    let sons = w.children_of("Jacob").filter(|id| *id != "Dinah").count();
    t.note(
        22,
        format!("Israel hears that Reuben lay with Bilhah. The genealogy now counts {sons} sons."),
    );
    t.note(
        23,
        "Leah's sons are Reuben the firstborn, Simeon, Levi, Judah, Issachar, and Zebulun.",
    );
    t.note(24, "Rachel's sons are Joseph and Benjamin.");
    t.note(25, "Bilhah's sons are Dan and Naphtali.");
    t.note(
        26,
        "Zilpah's sons are Gad and Asher. The family list closes with the Paddan Aram heading.",
    );
    w.relocate(&["Jacob", "Isaac"], "Mamre");
    t.note(27,"Jacob comes to Isaac at Mamre near Kiriath Arba, Hebron, the place of their fathers' sojourn.");
    w.person_mut("Isaac").lifespan = Some(180);
    t.note(28, "Isaac's lifespan is a hundred and eighty years.");
    // The genealogy reports Isaac's death here without dating Joseph's later opening scene.
    w.die("Isaac");
    t.note(
        29,
        "Isaac dies at a good old age and is buried by Esau and Jacob.",
    );
}
