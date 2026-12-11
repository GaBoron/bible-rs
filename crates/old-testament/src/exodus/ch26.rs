use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let plan = w.exodus.sanctuary_plan.as_mut().unwrap();
    plan.components.extend(["tent", "veil", "entrance screen"]);
    t.note(
        1,
        "Make ten linen curtains with colored thread and worked cherubim.",
    );

    t.note(2, "Each curtain is twenty-eight cubits by four.");
    plan.curtain_groups.insert("linen", (5, 5));
    t.note(3, "Join them into two groups of five.");

    t.note(4, "Use blue loops along the mating edges of both groups.");

    t.note(5, "Place fifty loops on each edge, opposite one another.");

    t.note(6, "Use fifty gold clasps to make one tabernacle covering.");

    t.note(
        7,
        "Make eleven goats' hair curtains for a covering over it.",
    );

    t.note(8, "These curtains are thirty cubits by four.");
    plan.curtain_groups.insert("goats’ hair", (5, 6));
    t.note(
        9,
        "Join five as one group and six as another, folding the extra one at the front.",
    );

    t.note(10, "Use fifty loops on the edge of each group.");

    t.note(
        11,
        "Use fifty bronze clasps to fasten the outer tent together.",
    );

    t.note(12, "The half curtain remaining hangs down at the back.");

    t.note(13, "The extra cubit on either side covers the sides below.");

    t.note(14, "Add red ram-skin and outer hide covers.");

    t.note(
        15,
        "Make upright acacia boards for the tabernacle framework.",
    );

    t.note(
        16,
        "Each board stands ten cubits high and is a cubit and a half wide.",
    );

    t.note(17, "Each board has two fitting tenons.");

    t.note(18, "Twenty boards form the south side.");

    t.note(19, "Forty silver sockets hold their tenons, two per board.");

    t.note(20, "The north side has another twenty boards.");

    t.note(21, "It likewise has forty silver sockets.");

    t.note(22, "Six boards span the far western side.");

    t.note(23, "Two more boards form its corners.");

    t.note(
        24,
        "Each corner's two pieces are joined from below to the top ring.",
    );

    t.note(
        25,
        "The western end uses eight boards and sixteen silver sockets.",
    );

    t.note(26, "Make five acacia bars for one long side.");

    t.note(
        27,
        "Make five each for the other long side and the western end.",
    );

    t.note(28, "The middle bar is to go from one end to the other.");

    t.note(
        29,
        "The frames and bars are overlaid in gold; gold rings hold the bars.",
    );

    t.note(
        30,
        "The frame is to be raised according to the mountain pattern.",
    );

    t.note(
        31,
        "The interior veil is worked in linen and colored thread with cherubim.",
    );

    t.note(
        32,
        "Hang it on four gold-covered acacia pillars, silver sockets and gold hooks.",
    );
    plan.placement.insert("ark", "Most Holy Place");
    t.note(33, "The veil sets the ark apart in the Most Holy Place.");

    t.note(34, "Put the mercy seat on the ark inside.");
    plan.placement.extend([
        ("table", "north of the Holy Place"),
        ("lampstand", "south of the Holy Place"),
    ]);
    t.note(
        35,
        "The table stands north and the lampstand south outside the veil.",
    );

    t.note(36, "An embroidered linen screen closes the entrance.");

    t.note(
        37,
        "Five gold-covered acacia pillars on bronze sockets carry the screen.",
    );
}
