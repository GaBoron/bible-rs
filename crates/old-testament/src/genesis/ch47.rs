use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Joseph tells Pharaoh that his family and livestock have arrived from Canaan in Goshen.",
    );
    t.note(
        2,
        "Joseph presents five brothers before Pharaoh; the account does not identify which five.",
    );
    t.note(
        3,
        "They describe themselves and their fathers as shepherds.",
    );
    t.note(
        4,
        "They ask to sojourn in Goshen because Canaan has no pasture in the famine.",
    );
    t.note(5, "Pharaoh acknowledges that Joseph's family has arrived.");
    w.goshen_granted = w.goshen_offer && w.person("Jacob").unwrap().place == Some("Goshen");
    t.note(6,"Pharaoh grants the best land in Goshen and invites Joseph to choose capable men for his royal stock.");
    w.move_to("Jacob", "Pharaoh’s court");
    t.note(7, "Joseph presents Jacob, who blesses Pharaoh.");
    t.note(8, "Pharaoh asks his age.");
    let arrival_age = 130;
    w.age("Jacob", "met Pharaoh", arrival_age);
    t.note(9,format!("Jacob calls his pilgrimage {arrival_age} years, few and hard compared with his ancestors'."));
    t.note(10, "Jacob blesses Pharaoh and leaves.");
    w.move_to("Jacob", "Goshen");
    w.possessions("Jacob", &["Rameses holding"]);
    t.note(11,"Joseph grants the family a holding in the district of Rameses in the best of Egypt, as Pharaoh ordered.");
    t.note(
        12,
        "He supplies bread to the household in proportion to its families.",
    );
    t.note(
        13,
        "A severe famine exhausts Egypt and Canaan, and bread fails.",
    );
    let pharaoh = w.joseph_under_authority_of.unwrap();
    w.possessions(pharaoh, &["Proceeds of Egyptian grain sales"]);
    t.note(
        14,
        "Joseph brings the money from grain purchases in Egypt and Canaan into Pharaoh's house.",
    );
    t.note(
        15,
        "When the money is spent, Egyptians ask for bread rather than die.",
    );
    t.note(
        16,
        "Joseph offers them food against their livestock if they have no money.",
    );
    w.possessions(pharaoh, &["Livestock exchanged for grain"]);
    t.note(
        17,
        "For that year Joseph exchanges food for horses, flocks, herds, and donkeys.",
    );
    t.note(18,"At their next appeal, the people say their money and herds are gone and only they and the land remain.");
    t.note(
        19,
        "They ask for bread and seed, even at the cost of themselves and their fields.",
    );
    w.possessions(pharaoh, &["Egyptian fields bought during famine"]);
    t.note(
        20,
        "Driven by the famine, Egyptians sell their fields and that land becomes Pharaoh's.",
    );
    t.note(
        21,
        "Joseph transfers the people to cities throughout Egypt.",
    );
    w.priests_land_excepted = true;
    t.note(
        22,
        "The priests do not sell; they already receive an allowance from Pharaoh.",
    );
    t.note(
        23,
        "Joseph states what was bought for Pharaoh and gives the people seed to sow.",
    );
    t.note(24,"At harvest one fifth will go to Pharaoh, while four parts provide seed and food for the households.");
    t.note(
        25,
        "They say Joseph has saved their lives and accept service to Pharaoh.",
    );
    // This durable statute is distinct from the earlier emergency collection.
    w.egypt_harvest_fifth = true;
    t.note(
        26,
        "Joseph makes the fifth a lasting statute; priestly land remains the exception.",
    );
    t.note(
        27,
        "Israel's descendants settle, acquire possessions, and multiply in Goshen.",
    );
    let years_in_egypt = 17;
    w.person_mut("Jacob").lifespan = Some(arrival_age + years_in_egypt);
    t.note(
        28,
        format!(
            "Jacob lives {years_in_egypt} years in Egypt, reaching {} years.",
            arrival_age + years_in_egypt
        ),
    );
    t.note(
        29,
        "Nearing death, Israel asks Joseph for loyalty and not to bury him in Egypt.",
    );
    t.note(
        30,
        "He asks to be carried out and buried with his fathers; Joseph promises.",
    );
    w.jacob_burial_oath = true;
    t.note(
        31,
        "Joseph swears the oath and Israel bows at the head of the bed.",
    );
}
