use crate::{Structure, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1,"Jacob sees Esau approaching with four hundred men, and groups the children with their mothers.");
    let parent_groups = ["Bilhah", "Zilpah", "Leah", "Rachel"];
    let family: Vec<_> = parent_groups
        .iter()
        .flat_map(|parent| std::iter::once(*parent).chain(w.children_of(parent)))
        .collect();
    t.note(2,"The servants and their children go first, then Leah's family, and finally Rachel and Joseph.");
    t.note(
        3,
        "Jacob goes ahead of them and bows seven times as he approaches Esau.",
    );
    // The threat from 27 survives the journey but not this encounter.
    w.estranged_brothers.remove(&("Esau", "Jacob"));
    t.note(4, "Esau runs to embrace and kiss Jacob, and both weep.");
    t.note(
        5,
        "Esau asks about the women and children; Jacob calls them God's gracious gift.",
    );
    t.note(6, "The servants and their children approach and bow.");
    t.note(7, "Leah's family bows, and then Joseph and Rachel bow.");
    let loaded = w.esau_gift.len();
    t.note(8,format!("Asked about the caravan he met, Jacob says the gift of {loaded} kinds of stock was to find favor with Esau."));
    t.note(
        9,
        "Esau says he has enough and tells Jacob to keep what he has.",
    );
    t.note(
        10,
        "Jacob urges him to accept, likening a friendly meeting with Esau to seeing God's face.",
    );
    // The gift sent in chapter 32 is marked accepted only when Esau takes it.
    w.esau_gift_accepted = true;
    w.possessions("Esau", &["Jacob’s reconciliation gift"]);
    t.note(
        11,
        "Jacob says God has dealt graciously with him and presses the gift until Esau accepts it.",
    );
    t.note(12, "Esau proposes they travel together, with him leading.");
    t.note(
        13,
        "Jacob explains that the young children and nursing animals cannot travel at a hard pace.",
    );
    t.note(
        14,
        "He asks Esau to go ahead while he travels gently at their pace.",
    );
    t.note(
        15,
        "Esau offers to leave some of his people; Jacob declines and asks only for favor.",
    );
    w.move_to("Esau", "Seir");
    t.note(16, "Esau returns that day toward Seir.");
    w.relocate(&family, "Succoth");
    w.move_to("Jacob", "Succoth");
    w.build("Succoth", "Jacob’s house", Structure::House);
    w.build(
        "Succoth",
        "Jacob’s livestock shelters",
        Structure::LivestockShelter,
    );
    t.note(
        17,
        "Jacob builds a house and shelters for his livestock at the place named Succoth.",
    );
    w.relocate(&family, "Shechem");
    w.move_to("Jacob", "Shechem");
    t.note(
        18,
        "Returning safely from Paddan Aram into Canaan, Jacob camps before Shechem.",
    );
    w.record("Hamor", "Hamor");
    // 33:19 gives the purchase amount, not a silver denomination or a balance.
    let price = 100;
    w.shechem_parcel = Some(("Jacob", price));
    t.note(19,format!("Jacob buys the parcel where he pitched his tent from Hamor's family for {price} pieces of money."));
    w.build("Shechem", "El Elohe Israel", Structure::Altar);
    t.note(20, "He raises an altar called El Elohe Israel.");
}
