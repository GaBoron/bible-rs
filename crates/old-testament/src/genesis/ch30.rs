use crate::{Trace, World};

#[derive(Clone, Copy)]
enum Flock {
    Sheep,
    Goats,
}
#[derive(Clone, Copy)]
enum Coat {
    Dark,
    Spotted,
    Plain,
}

fn eligible(flock: Flock, coat: Coat) -> bool {
    matches!(
        (flock, coat),
        (Flock::Sheep, Coat::Dark) | (Flock::Goats, Coat::Spotted)
    )
}

pub fn run(w: &mut World, t: &mut Trace) {
    let rachel_childless = w.children_of("Rachel").next().is_none();
    if rachel_childless {
        t.note(1,"Rachel envies her sister for bearing children and tells Jacob she cannot bear to remain childless.");
    } else {
        t.note(1, "Rachel speaks urgently to Jacob about having children.");
    }
    t.note(
        2,
        "Jacob answers in anger: it is not he but God who has withheld children.",
    );
    let bilhah = w
        .servants_of
        .iter()
        .find(|(_, owner)| **owner == "Rachel")
        .map(|(&id, _)| id)
        .unwrap();
    t.note(
        3,
        format!("Rachel offers her servant {bilhah} so that she may have children through her."),
    );
    w.marry("Jacob", bilhah);
    t.note(4, "Rachel gives Bilhah to Jacob as a wife.");
    w.born("Dan", "Dan", &["Jacob", bilhah]);
    t.note(5, "Bilhah conceives and bears Jacob a son.");
    t.note(
        6,
        "Rachel calls him Dan, saying God has judged her case and heard her.",
    );
    w.born("Naphtali", "Naphtali", &["Jacob", bilhah]);
    t.note(7, "Bilhah bears Jacob a second son.");
    t.note(
        8,
        "Rachel names him Naphtali in memory of her struggle with her sister.",
    );
    let zilpah = w
        .servants_of
        .iter()
        .find(|(_, owner)| **owner == "Leah")
        .map(|(&id, _)| id)
        .unwrap();
    w.marry("Jacob", zilpah);
    t.note(
        9,
        "Leah, seeing she has stopped bearing, gives Jacob her servant Zilpah as wife.",
    );
    w.born("Gad", "Gad", &["Jacob", zilpah]);
    t.note(10, "Zilpah bears Jacob a son.");
    t.note(
        11,
        "Leah exclaims about her good fortune and names him Gad.",
    );
    w.born("Asher", "Asher", &["Jacob", zilpah]);
    t.note(12, "Zilpah bears Jacob a second son.");
    t.note(
        13,
        "Leah says the women will call her happy and names him Asher.",
    );
    w.possessions("Leah", &["mandrakes"]);
    t.note(
        14,
        "At wheat harvest Reuben brings mandrakes to his mother Leah; Rachel asks for some.",
    );
    t.note(15,"Leah protests, and Rachel offers Leah that night with Jacob in exchange for the mandrakes.");
    if w.person_mut("Leah").assets.remove("mandrakes") {
        w.possessions("Rachel", &["mandrakes"]);
    }
    t.note(
        16,
        "Leah meets Jacob that evening and tells him she has hired his company with the mandrakes.",
    );
    w.born("Issachar", "Issachar", &["Jacob", "Leah"]);
    t.note(17, "God hears Leah, and she bears her fifth son by Jacob.");
    t.note(
        18,
        "She calls him Issachar and says God has given her wages.",
    );
    w.born("Zebulun", "Zebulun", &["Jacob", "Leah"]);
    t.note(19, "Leah bears a sixth son by Jacob.");
    t.note(
        20,
        "She names him Zebulun, hoping her husband will now live with her after six sons.",
    );
    w.born("Dinah", "Dinah", &["Jacob", "Leah"]);
    t.note(21, "Afterward Leah bears a daughter, Dinah.");
    t.note(22, "God remembers and hears Rachel, allowing her to bear.");
    w.born("Joseph", "Joseph", &["Jacob", "Rachel"]);
    t.note(
        23,
        "Rachel bears a son and says God has taken away her reproach.",
    );
    t.note(
        24,
        "She calls him Joseph, asking the LORD to add another son.",
    );
    t.note(
        25,
        "After Joseph is born, Jacob asks Laban to release him to return to his own country.",
    );
    t.note(26,format!("Jacob asks to leave with the wives and children for whom he has served; the marriage terms account for {} years.",w.jacob_service_years));
    t.note(
        27,
        "Laban asks him to stay, believing the LORD has blessed him on Jacob's account.",
    );
    t.note(28, "He offers to pay whatever wages Jacob names.");
    t.note(
        29,
        "Jacob reminds him how he has served and cared for Laban's flock.",
    );
    t.note(30,"Laban's small holdings have become a multitude; Jacob asks when he can provide for his own household.");
    t.note(
        31,
        "Jacob declines an immediate gift and offers to tend the flock under a new condition.",
    );
    w.flock_terms = Some(("dark sheep", "speckled or spotted goats"));
    let (sheep, goats) = w.flock_terms.unwrap();
    t.note(
        32,
        format!("The wage is the {sheep} and {goats}, sorted out from the rest."),
    );
    t.note(33,"The coats serve as evidence: animals that lack the agreed marks in Jacob's flock count as stolen.");
    t.note(34, "Laban agrees to the terms.");
    t.note(
        35,
        "Laban gives the marked goats and dark sheep already present to his own sons.",
    );
    t.note(
        36,
        "Laban puts three days between the two parties. Jacob tends the remaining flocks.",
    );
    t.note(
        37,
        "Jacob peels streaks into branches of poplar, almond, and plane.",
    );
    t.note(
        38,
        "He places the branches near the watering troughs when the flocks come to drink and breed.",
    );
    t.note(
        39,
        "The account says the flocks produce streaked, speckled, and spotted young.",
    );
    // This classifies the narrative's reported stock; no invented offspring
    // counts or genetic simulation are derived from the branches.
    for (flock, coat) in [
        (Flock::Sheep, Coat::Dark),
        (Flock::Goats, Coat::Spotted),
        (Flock::Goats, Coat::Plain),
    ] {
        let owner = if eligible(flock, coat) {
            "Jacob"
        } else {
            "Laban"
        };
        let stock = match (flock, coat) {
            (Flock::Sheep, _) => "dark sheep",
            (Flock::Goats, Coat::Spotted) => "spotted goats",
            _ => "unmarked goats",
        };
        w.possessions(owner, &[stock]);
    }
    t.note(
        40,
        "Jacob separates the flocks and keeps his own droves apart from Laban's.",
    );
    t.note(
        41,
        "He puts the branches before the stronger animals when they breed.",
    );
    t.note(42,"He does not do so for the feebler animals; the narrative assigns the feebler to Laban and stronger to Jacob.");
    w.possessions("Jacob", &["servants", "camels", "donkeys"]);
    t.note(
        43,
        "Jacob grows wealthy in flocks, servants, camels, and donkeys.",
    );
}

#[test]
fn unmarked_goats_do_not_count_as_jacobs_wages() {
    assert!(!eligible(Flock::Goats, Coat::Plain));
    assert!(eligible(Flock::Goats, Coat::Spotted));
    assert!(eligible(Flock::Sheep, Coat::Dark));
}
