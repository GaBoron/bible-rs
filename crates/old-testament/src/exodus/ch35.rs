use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "Moses assembles Israel to relay the LORD's commands.");

    t.note(
        2,
        "Work is for six days; the seventh is a holy Sabbath of rest.",
    );

    t.note(
        3,
        "No fire is to be kindled in their dwellings on the Sabbath.",
    );

    t.note(
        4,
        "Moses announces the LORD's instruction about the offering.",
    );

    t.note(
        5,
        "Those willing are asked to contribute gold, silver and bronze.",
    );

    t.note(
        6,
        "The request includes colored yarn, linen and goats' hair.",
    );

    t.note(
        7,
        "It also includes red-dyed ram skins, durable hides and acacia wood.",
    );

    t.note(
        8,
        "Oil and spices are needed for light, anointing and incense.",
    );

    t.note(
        9,
        "Bring onyx and other stones for the ephod and breastpiece.",
    );

    t.note(10, "Skilled people are invited to make what was commanded.");

    t.note(11, "The work includes the tent, coverings and framework.");

    t.note(
        12,
        "It includes the ark, its poles, the mercy seat and the veil.",
    );

    t.note(
        13,
        "It includes the table, its implements and the bread of the presence.",
    );

    t.note(
        14,
        "It includes the lampstand with its lamps, vessels and oil.",
    );

    t.note(
        15,
        "It includes the incense altar, oil and incense, and the entrance screen.",
    );

    t.note(
        16,
        "It includes the bronze altar and the basin with their equipment.",
    );

    t.note(17, "It includes the court hangings, poles and entrance.");

    t.note(18, "It includes tent and court pegs and their cords.");

    t.note(
        19,
        "It also includes Aaron's sacred clothing and that of his sons.",
    );

    t.note(20, "The congregation leaves Moses' presence.");

    t.note(
        21,
        "Those moved to give return with offerings for the Tent, service and garments.",
    );
    w.exodus.sanctuary_materials.insert("gold");
    t.note(
        22,
        "Men and women bring gold jewelry and other gold objects.",
    );
    w.exodus.sanctuary_materials.extend([
        "dyed yarn",
        "linen",
        "goats’ hair",
        "ram skins",
        "outer hides",
    ]);
    t.note(23, "Those with the required textiles and hides bring them.");
    w.exodus
        .sanctuary_materials
        .extend(["silver", "bronze", "acacia"]);
    t.note(24, "Others bring silver, bronze and acacia wood.");

    t.note(
        25,
        "Skilled women spin and bring the colored thread and linen.",
    );

    t.note(26, "Others spin the goats' hair.");
    w.exodus.sanctuary_materials.insert("gemstones");
    t.note(27, "The leaders bring the onyx and setting stones.");
    w.exodus.sanctuary_materials.extend(["oil", "spices"]);
    t.note(
        28,
        "They also bring oil and the spices for anointing and incense.",
    );
    w.exodus.sanctuary_offering_open = w.exodus.sanctuary_willing_offering_requested;
    t.note(
        29,
        "The congregation's contribution is freely given for the commanded work.",
    );

    t.note(
        30,
        "Moses announces Bezalel, son of Uri and grandson of Hur of Judah.",
    );

    t.note(
        31,
        "God has given Bezalel the wisdom and knowledge of a skilled worker.",
    );

    t.note(32, "He works in gold, silver and bronze.");

    t.note(33, "He cuts stones for settings and carves wood.");
    w.exodus.sanctuary_teachers = w.exodus.sanctuary_artisans.clone();
    t.note(34, "He and Oholiab of Dan are also able to teach.");

    t.note(
        35,
        "They receive skill for engraving, weaving, embroidery and other work.",
    );
}
