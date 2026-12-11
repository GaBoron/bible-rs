use crate::{Structure, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    w.move_to("Jacob", "Well near Haran");
    t.note(
        1,
        "Jacob continues east into the land of the eastern people.",
    );
    w.build("Well near Haran", "Covered pasture well", Structure::Well);
    t.note(
        2,
        "He sees three flocks resting at a well covered by a large stone.",
    );
    t.note(
        3,
        "The shepherds gather the flocks, uncover the well to water them, then replace the stone.",
    );
    t.note(4, "Jacob asks where they are from; they tell him Haran.");
    t.note(
        5,
        "He asks whether they know Laban of Nahor's family, and they do.",
    );
    t.note(
        6,
        "They tell him Laban is well and his daughter Rachel is coming.",
    );
    t.note(
        7,
        "Jacob says it is still early enough to water the sheep and graze them.",
    );
    t.note(8,"The shepherds say they cannot water before the flocks gather and the stone can be rolled away.");
    w.born("Rachel", "Rachel", &["Laban"]);
    w.move_to("Rachel", "Well near Haran");
    t.note(
        9,
        "Rachel arrives with her father's flock, which she tends.",
    );
    t.note(10,"Recognizing his mother's brother's household, Jacob uncovers the well and waters Laban's flock.");
    t.note(11, "Jacob kisses Rachel and weeps aloud.");
    t.note(
        12,
        "He explains that he is Rebekah's son and related to her father; she runs to tell Laban.",
    );
    w.move_to("Jacob", "Laban’s household");
    t.note(13,"Laban runs out to embrace Jacob and brings him home, where Jacob tells him what has happened.");
    t.note(
        14,
        "Laban acknowledges him as kin, and Jacob stays a month.",
    );
    t.note(15,"Laban asks what pay Jacob wants rather than serving without wages because they are relatives.");
    w.born("Leah", "Leah", &["Laban"]);
    t.note(
        16,
        "Laban's elder daughter is Leah, and his younger daughter is Rachel.",
    );
    t.note(
        17,
        "Leah's eyes are described as weak; Rachel is beautiful and attractive.",
    );
    let term = 7;
    t.note(
        18,
        format!("Jacob loves Rachel and offers {term} years of service for her."),
    );
    t.note(
        19,
        "Laban prefers giving her to Jacob rather than another man and invites him to stay.",
    );
    w.jacob_service_years += term;
    t.note(
        20,
        "Jacob serves the seven years, which seem like a few days because he loves her.",
    );
    t.note(21, "His service complete, Jacob asks for his wife.");
    t.note(22, "Laban assembles the people for a feast.");
    w.marry("Jacob", "Leah");
    t.note(
        23,
        "In the evening Laban brings Leah rather than Rachel to Jacob.",
    );
    w.born("Zilpah", "Zilpah", &[]);
    w.servants_of.insert("Zilpah", "Leah");
    t.note(24, "Laban gives Zilpah to Leah as her servant.");
    t.note(25,"In the morning Jacob discovers Leah and asks why Laban deceived him after he served for Rachel.");
    t.note(
        26,
        "Laban appeals to the custom of giving the elder daughter first.",
    );
    t.note(
        27,
        "He offers Rachel after Leah's wedding week, in return for another seven years.",
    );
    w.marry("Jacob", "Rachel");
    t.note(
        28,
        "Jacob fulfills the week and Laban gives him Rachel as wife.",
    );
    w.born("Bilhah", "Bilhah", &[]);
    w.servants_of.insert("Bilhah", "Rachel");
    t.note(29, "Laban gives Bilhah to Rachel as her servant.");
    w.jacob_service_years += term;
    t.note(
        30,
        "Jacob loves Rachel more than Leah and serves Laban another seven years.",
    );
    t.note(
        31,
        "The LORD sees Leah is unloved and lets her bear children, while Rachel remains childless.",
    );
    for (verse, child, reason) in [
        (
            32,
            "Reuben",
            "the LORD has seen her suffering, and she hopes Jacob will love her",
        ),
        (
            33,
            "Simeon",
            "the LORD has heard she is unloved and given her another son",
        ),
        (
            34,
            "Levi",
            "she hopes Jacob will be joined to her after three sons",
        ),
        (
            35,
            "Judah",
            "she will praise the LORD this time, after which she stops bearing",
        ),
    ] {
        w.born(child, child, &["Jacob", "Leah"]);
        t.note(verse, format!("Leah bears {child}; {reason}."));
    }
}
