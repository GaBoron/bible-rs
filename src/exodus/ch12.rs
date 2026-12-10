use crate::world::Plague;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD addresses Moses and Aaron in Egypt.");
    t.note(2, "This month is to begin Israel's year.");
    t.note(3, "On day ten each household is to select a lamb.");
    t.note(
        4,
        "A small household shares with its neighbor according to how much they can eat.",
    );
    t.note(
        5,
        "The animal is to be a healthy yearling male from the sheep or goats.",
    );
    t.note(
        6,
        "The assembly observes the sacrifice on the evening of day fourteen.",
    );
    t.note(7, "The households mark the entrances where they eat.");
    t.note(
        8,
        "That night they eat the roasted offering with unleavened bread and bitter herbs.",
    );
    t.note(
        9,
        "The whole offering is to be roasted, not eaten raw or boiled.",
    );
    t.note(10, "Any portion left in the morning is to be burned.");
    t.note(11, "They eat the LORD's Passover in haste, ready to leave.");
    t.note(
        12,
        "The LORD announces judgment against the firstborn and the gods of Egypt.",
    );
    t.note(
        13,
        "The marker identifies the households the LORD will pass over.",
    );
    w.exodus.passover_memorial_established = true;
    t.note(
        14,
        "The day becomes a memorial feast for future generations.",
    );
    t.note(
        15,
        "For seven days Israel is to eat unleavened bread and put away yeast.",
    );
    t.note(16, "There are assemblies on the first and seventh days, with work limited to food preparation.");
    t.note(
        17,
        "The Feast of Unleavened Bread recalls the day Israel is brought out.",
    );
    t.note(
        18,
        "It lasts from the evening of day fourteen to the evening of day twenty-one.",
    );
    t.note(
        19,
        "The ban on leaven applies to resident foreigners as well as the native-born.",
    );
    t.note(20, "Unleavened bread is to be eaten in every dwelling.");
    t.note(
        21,
        "Moses summons the elders and relays the Passover command.",
    );
    t.note(
        22,
        "He explains the doorway sign and directs each household to stay in until morning.",
    );
    t.note(
        23,
        "The LORD will spare marked homes when the destroyer passes through Egypt.",
    );
    t.note(24, "Israel and its children are to keep this ordinance.");
    t.note(25, "The observance is to continue in the promised land.");
    t.note(26, "The children will ask the meaning of the service.");
    t.note(
        27,
        "The answer remembers the homes the LORD spared; the people bow and worship.",
    );
    w.exodus.passover_observed_in_egypt = true;
    t.note(
        28,
        "Israel goes and observes what was commanded through Moses and Aaron.",
    );
    w.exodus.plagues_seen.push(Plague::Firstborn);
    t.note(29, "The last plague falls on Egypt's firstborn, from Pharaoh's household to the prisoners and the animals.");
    t.note(
        30,
        "Pharaoh and his servants rise in the night as Egypt cries out.",
    );
    w.exodus.release_granted = true;
    t.note(
        31,
        "Pharaoh summons Moses and Aaron and tells Israel to leave and serve the LORD.",
    );
    // Unlike the offers in chapters 8–10, this release includes the whole party.
    w.exodus.departure_offer = None;
    w.exodus.forced_labor = false;
    t.note(
        32,
        "He releases the flocks and herds too and asks for a blessing.",
    );
    t.note(
        33,
        "The Egyptians urge Israel to leave in haste, fearing further deaths.",
    );
    t.note(34, "Israel carries away dough that has not yet risen.");
    w.exodus.departure_gifts_requested.insert("clothing");
    t.note(35, "They ask for the promised articles, and for clothing.");
    // Only the kinds are specified; no invented inventory totals.
    w.exodus.departure_gifts_received = w.exodus.departure_gifts_requested.clone();
    t.note(36, "The Egyptians give Israel what it requested.");
    w.exodus.camp = Some("Succoth");
    t.note(37, "Israel goes from Rameses to Succoth, with about six hundred thousand men on foot, apart from children.");
    t.note(
        38,
        "A mixed company and large flocks and herds go with them.",
    );
    t.note(
        39,
        "They bake the unleavened dough they brought, forced to leave without time for provisions.",
    );
    t.note(40, "The recorded sojourn is four hundred thirty years.");
    t.note(
        41,
        "At the end of those years, to the day, the LORD's companies leave Egypt.",
    );
    t.note(
        42,
        "Israel is to remember this night of departure through the generations.",
    );
    t.note(
        43,
        "The LORD gives Moses and Aaron the terms for sharing the Passover.",
    );
    t.note(44, "A purchased servant may eat it after circumcision.");
    t.note(
        45,
        "A temporary foreign resident or hired servant is not eligible.",
    );
    t.note(
        46,
        "It is eaten in one house; none of it is carried out and no bone is broken.",
    );
    t.note(47, "The whole congregation is to keep it.");
    t.note(
        48,
        "A resident foreigner may join on the same terms as one born in the land.",
    );
    t.note(
        49,
        "The law applies alike to the native-born and the resident foreigner.",
    );
    t.note(50, "Israel does as the LORD commands Moses and Aaron.");
    t.note(
        51,
        "The chapter closes by recalling the same day's departure, not a second journey.",
    );
}
