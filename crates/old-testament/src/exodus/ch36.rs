use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Bezalel, Oholiab and the other skilled people are to do the sanctuary work.",
    );

    t.note(2, "Moses calls the workers with wisdom and willingness.");

    t.note(
        3,
        "The artisans receive the offerings; Israel continues bringing gifts each morning.",
    );

    t.note(4, "The workers leave their tasks to report to Moses.");
    w.exodus.sanctuary_material_surplus = true;
    t.note(
        5,
        "They report that the offerings exceed the needs of the work.",
    );
    if w.exodus.sanctuary_material_surplus {
        w.exodus.sanctuary_offering_open = false;
    }
    t.note(
        6,
        "Moses issues an order to stop bringing gifts, and the people stop.",
    );

    t.note(
        7,
        "The materials already received are sufficient, with a surplus.",
    );

    t.note(
        8,
        "The workers make ten patterned linen curtains for the sanctuary.",
    );

    t.note(9, "Each curtain is twenty-eight cubits by four.");
    w.exodus.made_curtain_groups.insert("linen", (5, 5));
    t.note(10, "They couple the curtains into two groups of five.");

    t.note(11, "They make blue loops along the meeting edges.");

    t.note(12, "They provide fifty opposing loops for each group.");

    t.note(
        13,
        "Fifty gold clasps couple the curtains into a single covering.",
    );

    t.note(
        14,
        "They make eleven goats' hair curtains for the outer covering.",
    );

    t.note(15, "The goat-hair curtains measure thirty cubits by four.");
    w.exodus.made_curtain_groups.insert("goats’ hair", (5, 6));
    t.note(16, "They join them in groups of five and six.");

    t.note(17, "They make fifty loops along each joining edge.");

    t.note(18, "Fifty bronze clasps join the outer tent.");

    t.note(
        19,
        "They make coverings of red-dyed ram skins and outer hides.",
    );

    t.note(20, "They make the upright frames from acacia.");

    t.note(
        21,
        "Each measures ten cubits long by a cubit and a half wide.",
    );

    t.note(22, "They give each frame two corresponding tenons.");

    t.note(23, "They fit twenty frames for the south.");

    t.note(24, "They make forty silver sockets for those frames.");

    t.note(25, "They make twenty frames for the north.");

    t.note(26, "They also make forty silver sockets for that side.");

    t.note(27, "They make six frames for the far western end.");

    t.note(28, "They add two frames at its corners.");

    t.note(
        29,
        "The corner work is joined from below to the top ring on each side.",
    );

    t.note(30, "Eight western frames have sixteen silver sockets.");

    t.note(31, "The workers make five acacia bars for one long side.");

    t.note(
        32,
        "They make another five each for the other long side and the west.",
    );

    t.note(33, "The middle bar passes end to end inside the frames.");

    t.note(
        34,
        "They overlay frames and bars with gold and make gold rings for the bars.",
    );

    t.note(
        35,
        "They weave the linen and colored veil with embroidered cherubim.",
    );

    t.note(
        36,
        "Four gold-covered acacia pillars hold it with gold hooks and silver sockets.",
    );

    t.note(
        37,
        "They embroider the linen entrance screen with colored thread.",
    );
    // The pieces exist now; inspection and assembly are separate later events.
    w.exodus
        .sanctuary_components_made
        .extend(["tent", "veil", "entrance screen"]);
    t.note(
        38,
        "Its five pillars have gold-covered capitals and bands, and sockets of bronze.",
    );
}
