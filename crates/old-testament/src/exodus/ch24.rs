use crate::world::Structure;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD calls Moses, Aaron, Nadab, Abihu and seventy elders to worship, the others from a distance.");

    t.note(
        2,
        "Only Moses is to approach closely; the people are not to ascend with him.",
    );

    t.note(3, "Moses tells the people the words and ordinances, and they answer together that they will obey.");
    w.exodus.sinai_book_written = true;
    w.build("Sinai", "Covenant altar", Structure::Altar);
    // The twelve pillars stand for Israel’s tribes, not twelve unrelated structures elsewhere.
    w.exodus.sinai_tribal_pillars = Some(12);
    t.note(
        4,
        "He writes the LORD's words and builds an altar and twelve pillars for the tribes.",
    );

    t.note(
        5,
        "Young Israelites offer burnt offerings and peace offerings of cattle.",
    );

    t.note(
        6,
        "Moses reserves half the sacrificial blood and applies half to the altar.",
    );

    t.note(
        7,
        "He reads the covenant document to Israel; the people affirm obedience.",
    );
    // The earlier pledge and the written covenant are now formally joined.
    w.exodus.sinai_covenant_ratified = w.exodus.sinai_pledge && w.exodus.sinai_book_written;
    t.note(8, "Moses ratifies the covenant with the people and declares its basis in the words they heard.");

    t.note(9, "Moses, Aaron, Nadab, Abihu and seventy elders go up.");

    t.note(
        10,
        "They see the God of Israel, with a pavement like clear sapphire beneath him.",
    );

    t.note(
        11,
        "The leaders are spared and eat and drink in his presence.",
    );

    t.note(
        12,
        "The LORD calls Moses up to receive written stone tablets for teaching Israel.",
    );
    w.relocate(&["Moses", "Joshua"], "Mount Sinai");
    t.note(
        13,
        "Moses sets out for the mountain with Joshua, his attendant.",
    );
    w.exodus.moses_deputies.extend(["Aaron", "Hur"]);
    t.note(
        14,
        "The elders are to wait; Moses assigns Aaron and Hur to hear disputes in his absence.",
    );

    t.note(15, "The cloud covers Sinai as Moses ascends.");

    t.note(
        16,
        "The cloud remains six days, and the LORD calls Moses from it on the seventh.",
    );

    t.note(
        17,
        "Israel sees the glory like a consuming fire at the summit.",
    );
    w.exodus.moses_on_sinai = true;
    t.note(
        18,
        "Moses enters the cloud and remains on the mountain forty days and nights.",
    );
}
