use crate::world::GrainReserve;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    const PHARAOH: &str = "Pharaoh (Joseph)";
    w.record(PHARAOH, "Pharaoh");
    t.note(
        1,
        "After two full years Pharaoh dreams that he stands beside the river.",
    );
    let good = 7;
    let lean = 7;
    t.note(
        2,
        format!("{good} healthy cattle come from the river and graze in the marsh."),
    );
    t.note(
        3,
        format!("{lean} thin, ugly cattle emerge and stand beside them."),
    );
    t.note(
        4,
        "The thin cattle eat the healthy ones, and Pharaoh wakes.",
    );
    t.note(
        5,
        "He sleeps again and sees seven good heads of grain on one stalk.",
    );
    t.note(
        6,
        "Seven thin ears blasted by the east wind spring up after them.",
    );
    t.note(
        7,
        "The thin ears swallow the healthy grain. Pharaoh wakes and realizes it was a dream.",
    );
    t.note(
        8,
        "Egypt's magicians and wise men cannot interpret either dream.",
    );
    if w.cupbearer_restored && w.cupbearer_recall_pending {
        w.cupbearer_recall_pending = false;
        t.note(
            9,
            "The restored cupbearer finally remembers his fault and speaks to Pharaoh.",
        );
    } else {
        t.note(9, "The cupbearer speaks to Pharaoh about his fault.");
    }
    t.note(
        10,
        "He recalls the time he and the chief baker were confined under the captain of the guard.",
    );
    t.note(11, "Both dreamed different dreams on the same night.");
    t.note(
        12,
        "A young Hebrew in the prison gave each a fitting interpretation.",
    );
    t.note(
        13,
        "The interpretations came to pass: the cupbearer was restored and the baker executed.",
    );
    // 41:14 ends the custody that outlasted the cupbearer's release in chapter 40.
    w.captives.remove("Joseph");
    w.move_to("Joseph", "Pharaoh’s court");
    w.joseph_oversees = None;
    t.note(
        14,
        "Pharaoh summons Joseph from the dungeon. Joseph shaves, changes, and comes before him.",
    );
    t.note(
        15,
        "Pharaoh has heard he can interpret what no one else could explain.",
    );
    t.note(
        16,
        "Joseph says the answer is not his own; God will give Pharaoh an answer of peace.",
    );
    t.note(17, "Pharaoh recounts standing on the riverbank.");
    t.note(18, "He describes the fat cattle feeding in the marsh.");
    t.note(
        19,
        "He recalls thin, ugly cattle worse than any he had seen in Egypt.",
    );
    t.note(20, "They swallowed the healthy cattle.");
    t.note(
        21,
        "They remained as ugly as before, with no sign of what they had eaten.",
    );
    t.note(
        22,
        "He recounts the seven full ears of grain from a single stalk.",
    );
    t.note(23, "Seven withered ears blasted by the east wind followed.");
    t.note(
        24,
        "They swallowed the good ears, and no magician could explain it.",
    );
    t.note(
        25,
        "Joseph says the two dreams are one revelation of what God is about to do.",
    );
    t.note(
        26,
        format!("The healthy cattle and grain each stand for {good} years."),
    );
    t.note(
        27,
        format!("The thin cattle and grain each stand for {lean} years of famine."),
    );
    t.note(
        28,
        "Joseph repeats that God has shown Pharaoh what is coming.",
    );
    t.note(29, "Egypt will first have seven years of great abundance.");
    t.note(
        30,
        "Seven years of famine will follow and consume the land, making the plenty forgotten.",
    );
    t.note(
        31,
        "The later famine will be too severe for anyone to remember the abundance.",
    );
    t.note(
        32,
        "The repeated dream shows the matter is settled by God and will happen soon.",
    );
    t.note(
        33,
        "Joseph advises appointing a discerning and wise man over Egypt.",
    );
    let levy = 5;
    t.note(
        34,
        format!(
            "He advises overseers to collect a {levy}th of the produce in the years of plenty."
        ),
    );
    t.note(
        35,
        "They are to store food under Pharaoh's authority in the cities.",
    );
    t.note(
        36,
        "These reserves are to keep Egypt alive during the famine.",
    );
    t.note(37, "The plan pleases Pharaoh and his servants.");
    t.note(
        38,
        "Pharaoh asks where they could find another man with God's Spirit.",
    );
    t.note(
        39,
        "He tells Joseph that since God showed him these things, no one is wiser.",
    );
    w.joseph_under_authority_of = Some(PHARAOH);
    t.note(
        40,
        "He makes Joseph ruler of his house and people, reserving only the throne above him.",
    );
    w.joseph_oversees = Some("Egypt");
    w.egyptian_grain = Some(GrainReserve {
        years_of_plenty: good,
        years_of_famine: lean,
        levy_denominator: levy,
        stores_filled: false,
        open_for_sale: false,
        famine_years_elapsed: None,
    });
    t.note(41, "Pharaoh appoints Joseph over all Egypt.");
    w.possessions("Joseph", &["Pharaoh’s signet", "fine linen", "gold chain"]);
    t.note(
        42,
        "Pharaoh gives Joseph his signet, fine linen, and a gold chain.",
    );
    t.note(
        43,
        "Joseph rides in Pharaoh's second chariot while people are called to bow.",
    );
    t.note(
        44,
        "Pharaoh declares no one in Egypt is to act without Joseph's authority.",
    );
    // The new Egyptian name is on the same person born to Rachel in Genesis 30.
    w.rename("Joseph", "Zaphenath-Paneah");
    w.record("Potiphera", "Potiphera");
    w.born("Asenath", "Asenath", &["Potiphera"]);
    w.marry("Joseph", "Asenath");
    t.note(45,"Pharaoh gives him an Egyptian name, Zaphenath-Paneah, and Asenath daughter of the priest Potiphera as his wife.");
    w.age("Joseph", "stood before Pharaoh", 30);
    w.move_to("Joseph", "Egypt");
    t.note(
        46,
        "Joseph is thirty when he stands before Pharaoh. He now goes throughout Egypt.",
    );
    t.note(47, "The land produces abundantly for the seven good years.");
    w.egyptian_grain.as_mut().unwrap().stores_filled = true;
    t.note(
        48,
        "Joseph fills the city stores from the surrounding fields in those years.",
    );
    t.note(
        49,
        "The stock eventually exceeds counting; no invented total is needed for the reserve.",
    );
    t.note(50, "Asenath bears Joseph two sons before the famine.");
    w.born("Manasseh", "Manasseh", &["Joseph", "Asenath"]);
    t.note(51,"Joseph names his firstborn Manasseh because God has made him forget his toil and his father's house.");
    w.born("Ephraim", "Ephraim", &["Joseph", "Asenath"]);
    t.note(52,"He names the second Ephraim because God has made him fruitful in the land of his suffering.");
    t.note(53, "The seven years of plenty end.");
    w.egyptian_grain.as_mut().unwrap().famine_years_elapsed = Some(0);
    t.note(54, "Famine begins as predicted, but Egypt has bread.");
    t.note(
        55,
        "When Egypt cries for bread, Pharaoh sends the people to Joseph.",
    );
    let reserve = w.egyptian_grain.as_mut().unwrap();
    reserve.open_for_sale = reserve.stores_filled;
    t.note(
        56,
        "Joseph opens the stocked storehouses and sells to the Egyptians in the severe famine.",
    );
    t.note(
        57,
        "People from other countries come to Egypt to buy grain from Joseph.",
    );
}
