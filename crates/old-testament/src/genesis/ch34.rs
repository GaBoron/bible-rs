use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    // The person Shechem and the city Shechem are separate keys and types of record.
    let place = w.person("Dinah").unwrap().place.unwrap();
    t.note(
        1,
        format!("Dinah, Leah's daughter by Jacob, goes to see the women of the land near {place}."),
    );
    w.parentage("Hamor", "Shechem (son of Hamor)", "Shechem");
    w.move_to("Dinah", "Shechem’s house");
    t.note(
        2,
        "Shechem, son of Hamor the Hivite prince, takes and sexually violates Dinah.",
    );
    t.note(3, "He becomes attached to her and speaks tenderly to her.");
    t.note(4, "He asks his father to get Dinah for him as a wife.");
    t.note(5,"Jacob hears of the violation and holds his peace until his sons come in from the livestock.");
    t.note(6, "Hamor comes out to speak with Jacob.");
    t.note(7,"Jacob's sons hear the news and return in grief and anger at what Shechem has done to Dinah.");
    t.note(
        8,
        "Hamor asks them to give Dinah to his son, who longs for her.",
    );
    t.note(
        9,
        "Hamor proposes wider intermarriage between the two families and peoples.",
    );
    t.note(
        10,
        "He proposes that they live, trade, and acquire land together.",
    );
    t.note(
        11,
        "Shechem asks the family for favor, offering whatever they demand.",
    );
    t.note(
        12,
        "He offers any bride-price and gift they name if Dinah is given to him.",
    );
    t.note(
        13,
        "Dinah's brothers answer deceitfully because of the violation against her.",
    );
    t.note(
        14,
        "They say giving her to a man who lacks the sign would be a disgrace.",
    );
    t.note(
        15,
        "Their stated condition is circumcision for every male in the city.",
    );
    t.note(
        16,
        "They promise intermarriage and becoming one people if that condition is met.",
    );
    t.note(
        17,
        "Otherwise, they say, they will take their sister and leave.",
    );
    t.note(18, "Hamor and Shechem approve the terms.");
    t.note(
        19,
        "Shechem acts at once, being prominent in his father's household and desiring Dinah.",
    );
    t.note(
        20,
        "Hamor and Shechem address the men of their city at the gate.",
    );
    t.note(21,"They call Jacob's family peaceful and urge the city to permit trade, settlement, and intermarriage.");
    t.note(
        22,
        "They repeat the condition that every male receive the sign.",
    );
    t.note(
        23,
        "They suggest Jacob's livestock and property would then become available to the city.",
    );
    t.note(24, "The men at the gate agree and receive the sign.");
    // The chapter reports a citywide killing but provides no figures or full roster.
    t.note(
        25,
        "Simeon and Levi attack the city on the third day and kill its men.",
    );
    w.die("Hamor");
    w.die("Shechem (son of Hamor)");
    w.move_to("Dinah", "Shechem");
    t.note(
        26,
        "They kill Hamor and Shechem and take Dinah away from Shechem's house.",
    );
    t.note(
        27,
        "Jacob's sons plunder the city in retaliation for the violation.",
    );
    for id in ["Simeon", "Levi"] {
        w.possessions(id, &["share of Shechem plunder"]);
    }
    t.note(
        28,
        "They seize flocks, herds, donkeys, and property in the city and fields.",
    );
    t.note(
        29,
        "The account reports the seizure of wealth and the captivity of women and children.",
    );
    t.note(30,"Jacob tells Simeon and Levi that neighboring peoples may unite against his small household because of them.");
    t.note(
        31,
        "The brothers ask whether he should have treated their sister as a prostitute.",
    );
}
