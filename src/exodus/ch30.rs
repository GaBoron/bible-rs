use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let plan = w.exodus.sanctuary_plan.as_mut().unwrap();
    plan.components.insert("incense altar");
    t.note(
        1,
        "Make an acacia incense altar distinct from the altar of burnt offering.",
    );

    t.note(
        2,
        "Its top is a cubit square and its height two cubits, with integral horns.",
    );

    t.note(
        3,
        "Cover the top, sides and horns in gold and add gold molding.",
    );

    t.note(4, "Two gold rings under the molding serve as pole holders.");

    t.note(5, "Cover the acacia poles in gold.");
    plan.placement.insert("incense altar", "before the veil");
    t.note(
        6,
        "The altar stands before the veil that screens the ark and mercy seat.",
    );

    t.note(
        7,
        "Aaron is to burn incense every morning when he tends the lamps.",
    );

    t.note(8, "He also burns it in the evening when lighting them.");

    t.note(
        9,
        "No other incense or burnt, grain or drink offering belongs on this altar.",
    );

    t.note(10, "Atonement is made on its horns annually.");

    t.note(11, "The LORD speaks again to Moses.");

    t.note(
        12,
        "Each person counted in a census is to give a ransom offering.",
    );
    w.exodus.census_offering_gerahs = Some(10);
    t.note(
        13,
        "The amount is half a sanctuary shekel, the whole unit being twenty gerahs.",
    );
    w.exodus.census_minimum_age = Some(20);
    t.note(
        14,
        "Anyone counted from age twenty upward gives the offering.",
    );

    t.note(15, "The rich and poor give the same half shekel.");

    t.note(
        16,
        "The receipt is for the Tent's service and is a memorial.",
    );

    t.note(17, "The LORD continues with the washing basin.");
    plan.components.insert("basin");
    plan.placement
        .insert("basin", "between Tent and bronze altar");
    t.note(
        18,
        "The bronze basin and stand are to hold water between the altar and Tent.",
    );

    t.note(19, "Aaron and his sons wash hands and feet there.");

    t.note(
        20,
        "They wash before entering the Tent or approaching the altar in service.",
    );

    t.note(21, "The ordinance continues for their descendants.");

    t.note(22, "The LORD speaks about the anointing oil.");

    t.note(
        23,
        "Select the specified weights of myrrh, cinnamon and fragrant cane.",
    );

    t.note(24, "Add the specified cassia and olive oil.");
    plan.components.insert("anointing oil");
    t.note(
        25,
        "Prepare a perfumer's compound set apart as holy anointing oil.",
    );

    t.note(26, "It is for anointing the Tent and ark.");

    t.note(
        27,
        "Also anoint the table and vessels, lampstand and incense altar.",
    );

    t.note(
        28,
        "Include the altar of burnt offering and the basin and its stand.",
    );

    t.note(
        29,
        "These are to be sanctified, with contact subject to holiness.",
    );

    t.note(30, "Anoint Aaron and his sons for their ministry.");

    t.note(31, "The oil remains holy through future generations.");

    t.note(32, "It is not for ordinary use or imitation.");

    t.note(
        33,
        "The code excludes unauthorized copies or use on an outsider.",
    );

    t.note(
        34,
        "The LORD prescribes four incense ingredients in equal weights.",
    );
    plan.components.insert("incense");
    t.note(
        35,
        "The incense is seasoned with salt and set apart as pure.",
    );

    t.note(
        36,
        "A portion is placed before the testimony at the meeting place.",
    );

    t.note(37, "It is not to be reproduced for personal use.");

    t.note(
        38,
        "The code excludes anyone who copies it for private enjoyment.",
    );
}
