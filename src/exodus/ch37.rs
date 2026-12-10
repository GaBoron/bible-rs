use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Bezalel makes the acacia ark two and a half cubits by one and a half by one and a half.",
    );

    t.note(
        2,
        "He overlays it inside and out in gold and surrounds it with molding.",
    );

    t.note(
        3,
        "He casts four gold rings, two on each side near its feet.",
    );

    t.note(4, "He overlays acacia poles with gold.");
    w.exodus.sanctuary_components_made.insert("ark");
    t.note(5, "He sets the carrying poles through the rings.");

    t.note(
        6,
        "He makes the gold mercy seat the same length and width as the ark.",
    );

    t.note(7, "He hammers out two gold cherubim for its ends.");

    t.note(
        8,
        "Each cherub is of one piece with an end of the mercy seat.",
    );
    w.exodus.sanctuary_components_made.insert("mercy seat");
    t.note(
        9,
        "Their raised wings cover the seat and their faces turn toward it and one another.",
    );

    t.note(
        10,
        "The acacia table is two cubits long, one wide and one and a half high.",
    );

    t.note(11, "He overlays it in pure gold with gold molding.");

    t.note(12, "A handbreadth rim surrounds it, also with molding.");

    t.note(13, "Four gold rings are placed at the corners by its feet.");

    t.note(14, "The rings sit near the rim to hold the poles.");

    t.note(15, "The poles are gold-covered acacia.");
    w.exodus.sanctuary_components_made.insert("table");
    t.note(16, "He makes the table vessels in pure gold.");

    t.note(
        17,
        "The shaft, base and ornaments of the golden stand are hammered from one piece.",
    );

    t.note(18, "Six branches extend from the shaft, three per side.");

    t.note(
        19,
        "The branches carry cups like almond blossoms with buds and flowers.",
    );

    t.note(
        20,
        "The shaft has four almond-blossom cups with ornamental buds and flowers.",
    );

    t.note(21, "A bud forms below each pair of branches.");

    t.note(22, "All branches and buds are one piece with the stand.");
    w.exodus.made_lamp_count = Some(7);
    t.note(
        23,
        "He makes seven lamps and the pure gold tools and trays.",
    );
    w.exodus.sanctuary_components_made.insert("lampstand");
    t.note(24, "The stand and its accessories use one talent of gold.");

    t.note(
        25,
        "He makes the acacia incense altar a cubit square and two cubits high.",
    );

    t.note(
        26,
        "He overlays the top, sides and horns in gold and adds molding.",
    );

    t.note(
        27,
        "Two gold rings under the molding hold the carrying poles.",
    );
    w.exodus.sanctuary_components_made.insert("incense altar");
    t.note(28, "He overlays the acacia poles with gold.");
    w.exodus
        .sanctuary_components_made
        .extend(["anointing oil", "incense"]);
    t.note(
        29,
        "He compounds the sacred anointing oil and incense as a perfumer.",
    );
}
