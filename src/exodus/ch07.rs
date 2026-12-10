use super::ch04::{NEW_KING, STAFF};
use crate::world::Plague;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let spokesman = w.exodus.spokesman.unwrap();
    t.note(
        1,
        format!(
            "God sets Moses before Pharaoh with authority and names {spokesman} his spokesman."
        ),
    );
    t.note(
        2,
        "Moses must give the LORD's words to Aaron, who will demand release.",
    );
    t.note(
        3,
        "God warns of Pharaoh's hardened heart and says signs will multiply throughout Egypt.",
    );
    t.note(
        4,
        "Pharaoh will not listen, and judgment will precede Israel's departure.",
    );
    t.note(
        5,
        "The Egyptians will know the LORD when he reaches out and leads Israel away.",
    );
    t.note(6, "Moses and Aaron do as instructed.");
    w.age("Moses", "first signs before Pharaoh", 80);
    w.age(spokesman, "first signs before Pharaoh", 83);
    t.note(
        7,
        "Moses is eighty and Aaron eighty-three when they speak to Pharaoh.",
    );
    t.note(8, "The LORD gives both the instructions for a sign.");
    t.note(
        9,
        "When Pharaoh asks for a sign, Aaron is to show the staff becoming a serpent.",
    );
    if w.person("Moses").unwrap().assets.contains(STAFF) {
        t.note(
            10,
            "Before Pharaoh the staff Aaron casts down becomes a serpent.",
        );
    } else {
        t.note(
            10,
            "Moses and Aaron come before Pharaoh to perform the sign.",
        );
    }
    t.note(
        11,
        "Pharaoh summons the Egyptian wise men and magicians, who imitate it.",
    );
    t.note(12, "Aaron's staff swallows theirs.");
    t.note(13, "Pharaoh remains hardhearted and ignores them.");
    t.note(
        14,
        "The LORD points out that Pharaoh still refuses to release Israel.",
    );
    w.relocate(&["Moses", spokesman, NEW_KING], "Nile bank");
    t.note(
        15,
        "Moses is to meet Pharaoh at the river in the morning with the staff of the earlier sign.",
    );
    t.note(
        16,
        "He is to repeat that the LORD has demanded his people's release to worship.",
    );
    t.note(17, "The LORD announces that the waters will turn to blood.");
    t.note(
        18,
        "The fish will die, and the foul river will be undrinkable.",
    );
    t.note(
        19,
        "The warning extends to Egypt's waters and water vessels.",
    );
    w.exodus.plagues_seen.push(Plague::Blood);
    w.exodus.nile_water_drinkable = Some(false);
    t.note(
        20,
        "The Nile waters turn to blood before Pharaoh and his servants.",
    );
    t.note(
        21,
        "The fish die, the river stinks, and Egyptians cannot drink from it.",
    );
    t.note(
        22,
        "The magicians imitate the sign, and Pharaoh refuses to listen.",
    );
    t.note(23, "Pharaoh turns and goes home unmoved.");
    t.note(
        24,
        "Egyptians dig around the river to find water they can drink.",
    );
    t.note(25, "Seven days pass after the river is struck.");
}
