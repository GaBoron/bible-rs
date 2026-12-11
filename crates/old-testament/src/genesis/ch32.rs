use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "Jacob goes on and is met by angels of God.");
    w.move_to("Jacob", "Mahanaim");
    t.note(2, "Seeing them, he calls the place Mahanaim, God's camp.");
    t.note(
        3,
        "He sends messengers ahead to his brother Esau in Seir, in the country of Edom.",
    );
    t.note(
        4,
        "He tells them to say that he has lived with Laban as a foreigner until now.",
    );
    t.note(
        5,
        "He reports his livestock and servants to Esau and asks for favor.",
    );
    let esau_party = 400;
    t.note(
        6,
        format!("His messengers report that Esau is coming to meet him with {esau_party} men."),
    );
    if w.estranged_brothers.contains(&("Esau", "Jacob")) {
        t.note(
            7,
            "Distressed by the meeting, Jacob divides the people and livestock into two companies.",
        );
    } else {
        t.note(
            7,
            "Jacob divides his people, flocks, herds, and camels into two companies.",
        );
    }
    t.note(
        8,
        "He hopes that if one group is struck, the other can escape.",
    );
    t.note(9,"Jacob appeals to the God of Abraham and Isaac, who told him to return to his family and promised to prosper him.");
    t.note(10,"He remembers crossing the Jordan with only a staff, unworthy of the kindness that has now made him two companies.");
    t.note(
        11,
        "He fears for the mothers and children and asks to be delivered from Esau.",
    );
    t.note(
        12,
        "He recalls the promise of descendants as numerous as the sand.",
    );
    t.note(
        13,
        "Jacob selects a gift from the possessions he has with him.",
    );
    // 32:14–15 supplies exact quantities except for the milk camels' colts.
    // The parent herds are never assumed to have a known total.
    for (kind, count) in [
        ("female goats", Some(200)),
        ("male goats", Some(20)),
        ("ewes", Some(200)),
        ("rams", Some(20)),
        ("milk camels", Some(30)),
        ("camel colts", None),
        ("cows", Some(40)),
        ("bulls", Some(10)),
        ("female donkeys", Some(20)),
        ("donkey foals", Some(10)),
    ] {
        w.esau_gift.insert(kind, count);
    }
    t.note(14,"The gift includes two hundred female goats, twenty males, two hundred ewes, and twenty rams.");
    t.note(15,"It also includes thirty milk camels with their colts, forty cows, ten bulls, twenty female donkeys, and ten foals.");
    t.note(
        16,
        "He entrusts the separated herds to servants and sends them on ahead.",
    );
    t.note(
        17,
        "He tells the leading servant how to answer when Esau asks about them.",
    );
    t.note(
        18,
        "The servant is to say these are Jacob's, given to Esau, and Jacob is following.",
    );
    t.note(
        19,
        "Jacob tells the same to the servants of the following herds.",
    );
    t.note(
        20,
        "He hopes the gift will soften his brother before they meet face to face.",
    );
    t.note(
        21,
        "The gift goes ahead while Jacob remains in camp that night.",
    );
    let mut family = vec!["Leah", "Rachel", "Zilpah", "Bilhah"];
    family.extend(w.children_of("Jacob").filter(|id| *id != "Dinah"));
    w.relocate(&family, "Across the Jabbok");
    t.note(22,"He rises that night with his two wives, two servants, and eleven sons and crosses the Jabbok.");
    t.note(
        23,
        "He sends the household and possessions across the stream.",
    );
    w.move_to("Jacob", "Jabbok");
    t.note(
        24,
        "Jacob remains alone, and a man wrestles with him until daybreak.",
    );
    t.note(
        25,
        "Unable to prevail, the man touches Jacob's hip, which is strained in the struggle.",
    );
    t.note(
        26,
        "The man asks to be released at dawn, but Jacob asks for his blessing first.",
    );
    let previous = w.person("Jacob").unwrap().name;
    t.note(27, format!("Asked his name, he answers {previous}."));
    w.rename("Jacob", "Israel");
    t.note(
        28,
        "He is named Israel because he has struggled with God and with people and prevailed.",
    );
    t.note(29, "The man does not disclose his name, but blesses Jacob.");
    w.move_to("Jacob", "Peniel");
    t.note(
        30,
        "Jacob names the place Peniel because he has seen God face to face and survived.",
    );
    t.note(
        31,
        "The sun rises as he passes Peniel, limping from his hip.",
    );
    t.note(32,"The account connects the injury with Israel's descendants not eating the sinew of the hip.");
}
