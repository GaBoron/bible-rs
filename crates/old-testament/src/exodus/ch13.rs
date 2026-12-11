use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD speaks to Moses after the departure.");
    w.exodus.firstborn_consecration_established = true;
    t.note(
        2,
        "Israel is to set apart its firstborn, both people and animals, to the LORD.",
    );
    t.note(
        3,
        "Moses tells Israel to remember its release from bondage and eat nothing leavened.",
    );
    t.note(4, "The departure takes place in the month Abib.");
    t.note(
        5,
        "Israel is to keep the service in that month after entering the promised land.",
    );
    t.note(
        6,
        "They are to eat unleavened bread for seven days, with a feast on the seventh.",
    );
    t.note(
        7,
        "No leaven is to be seen within their borders during those days.",
    );
    t.note(
        8,
        "Parents are to explain what the LORD did for them when they came out of Egypt.",
    );
    t.note(
        9,
        "The observance is a sign and reminder to keep the LORD's teaching in their mouths.",
    );
    t.note(10, "Keep this ordinance at its appointed season each year.");
    t.note(
        11,
        "Moses returns to what Israel is to do after receiving the land of Canaan.",
    );
    t.note(
        12,
        "Firstborn male animals are to be set apart to the LORD.",
    );
    t.note(
        13,
        "The firstborn donkey is subject to redemption, as are all firstborn sons.",
    );
    t.note(
        14,
        "A child's question about the rite is answered with the story of release from slavery.",
    );
    t.note(
        15,
        "The fate of Egypt's firstborn explains the distinction between offering and redemption.",
    );
    t.note(
        16,
        "The sign recalls the strong hand that brought Israel out.",
    );
    t.note(17, "After Pharaoh lets the people go, God avoids the shorter Philistine road lest war turn them back.");
    t.note(
        18,
        "Israel takes the wilderness route by the sea and leaves Egypt armed.",
    );
    // The company carries Joseph because of the oath already taken in Genesis 50.
    if w.joseph_bones_oath {
        w.exodus.joseph_bones_carried = true;
        t.note(
            19,
            "Moses carries Joseph's bones, honoring the oath Joseph took from Israel.",
        );
    } else {
        t.note(
            19,
            "Joseph's request is recalled, but the prior oath is not present in this world.",
        );
    }
    let previous = w.exodus.camp.replace("Etham").unwrap_or("their last camp");
    t.note(
        20,
        format!("They leave {previous} and camp at Etham at the wilderness edge."),
    );
    w.exodus.pillar_guidance = true;
    t.note(21, "The LORD leads them by a pillar of cloud by day and gives light by a pillar of fire by night.");
    t.note(
        22,
        "Neither pillar departs from its place before the people.",
    );
}
