use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD speaks to Moses on the mountain.");
    // The inventory is a request only. Chapter 35 records what actually arrives.
    w.exodus.sanctuary_willing_offering_requested = true;
    t.note(
        2,
        "Each person whose heart is willing may bring an offering.",
    );

    t.note(3, "The metals requested are gold, silver and bronze.");

    t.note(
        4,
        "The textiles include blue, purple, scarlet, fine linen and goats' hair.",
    );

    t.note(
        5,
        "The list includes dyed ram skins, durable hides and acacia wood.",
    );

    t.note(
        6,
        "Oil is for light and spices for anointing oil and incense.",
    );

    t.note(
        7,
        "Onyx and other stones are for the ephod and breastpiece.",
    );
    w.exodus.sanctuary_plan = Some(Default::default());
    t.note(
        8,
        "The offering supports a sanctuary in which the LORD may dwell among Israel.",
    );

    t.note(
        9,
        "The sanctuary and its furniture are to follow the pattern shown to Moses.",
    );
    let plan = w.exodus.sanctuary_plan.as_mut().unwrap();
    plan.components
        .extend(["ark", "mercy seat", "table", "lampstand"]);
    t.note(
        10,
        "The acacia ark is two and a half cubits long and one and a half cubits wide and high.",
    );

    t.note(
        11,
        "It is overlaid with gold inside and out and bordered with gold molding.",
    );

    t.note(12, "Four gold rings go at its feet, two on each side.");

    t.note(13, "Make gold-covered acacia carrying poles.");

    t.note(14, "Put the poles through rings on the sides.");

    t.note(15, "The poles are to remain in place.");

    t.note(16, "The testimony to be given will go inside the ark.");

    t.note(
        17,
        "The pure gold mercy seat matches the ark in length and width.",
    );

    t.note(18, "Two hammered gold cherubim stand at the ends.");

    t.note(
        19,
        "The cherubim are made in one piece with the mercy seat.",
    );

    t.note(
        20,
        "They face one another and the mercy seat, their wings spreading above it.",
    );

    t.note(
        21,
        "The mercy seat covers the ark that holds the testimony.",
    );

    t.note(
        22,
        "From above the cover between the cherubim, the LORD will speak to Moses.",
    );

    t.note(
        23,
        "The acacia table measures two by one cubits and stands one and a half cubits high.",
    );

    t.note(24, "Overlay it with gold and put molding around it.");

    t.note(25, "Surround it with a handbreadth rim and gold molding.");

    t.note(26, "Put gold rings at the corners by the legs.");

    t.note(27, "The rings hold the carrying poles close to the rim.");

    t.note(28, "The table poles are acacia overlaid with gold.");

    t.note(29, "Its dishes and pouring vessels are pure gold.");

    t.note(
        30,
        "Keep bread of the presence on the table before the LORD.",
    );

    t.note(
        31,
        "Hammer the lampstand, base and ornament together in one gold piece.",
    );

    t.note(32, "Make three branches on each side.");

    t.note(
        33,
        "Use three almond-blossom cups with buds and flowers on each branch.",
    );

    t.note(
        34,
        "The central shaft has four cups with their buds and flowers.",
    );

    t.note(35, "Place a bud beneath each pair of branches.");

    t.note(36, "Branches and ornament are one hammered piece of gold.");
    plan.lamp_count = Some(7);
    t.note(37, "Seven lamps cast light in front of the stand.");

    t.note(38, "The snuffers and trays are pure gold.");

    t.note(
        39,
        "A talent of pure gold goes into the lampstand and its accessories.",
    );

    t.note(40, "Follow the pattern shown on the mountain.");
}
