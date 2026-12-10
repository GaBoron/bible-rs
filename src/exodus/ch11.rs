use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    // The announcement does not apply the plague or grant release.
    w.exodus.final_plague_announced = true;
    t.note(
        1,
        "The LORD announces one final plague, after which Pharaoh will drive the people out.",
    );
    w.exodus
        .departure_gifts_requested
        .extend(["silver", "gold"]);
    t.note(
        2,
        "Israel is to ask its neighbors for articles of silver and gold.",
    );
    t.note(
        3,
        "Israel finds favor with the Egyptians, and Moses is held in high regard.",
    );
    t.note(
        4,
        "Moses relays the LORD's announcement of his passage through Egypt about midnight.",
    );
    t.note(
        5,
        "The warning reaches firstborn throughout Egyptian society and among the livestock.",
    );
    t.note(6, "Egypt will cry out as never before.");
    t.note(
        7,
        "Israel will be spared, making the distinction between the two peoples known.",
    );
    t.note(8, "Moses foretells that Pharaoh's servants will beg the people to leave, then leaves in anger.");
    t.note(
        9,
        "The LORD says Pharaoh will not listen, so the signs in Egypt will multiply.",
    );
    t.note(
        10,
        "The signs before Pharaoh have not yet won Israel's release.",
    );
}
