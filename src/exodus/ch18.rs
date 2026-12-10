use super::ch02::MIDIAN_PRIEST;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "Jethro, Moses' father-in-law and the priest of Midian, hears that the LORD brought Israel out of Egypt.");
    t.note(2, "Jethro had received Zipporah when Moses sent her away.");
    t.note(
        3,
        "Her first son is the already recorded Gershom, named for Moses' life abroad.",
    );
    w.born("Eliezer (Moses)", "Eliezer", &["Moses", "Zipporah"]);
    t.note(
        4,
        "The other son is Eliezer, named for God's help against Pharaoh.",
    );
    // The family is reunited; do not replace the existing identities of Zipporah or Gershom.
    w.relocate(
        &[
            "Moses",
            MIDIAN_PRIEST,
            "Zipporah",
            "Gershom (Moses)",
            "Eliezer (Moses)",
        ],
        "Horeb",
    );
    t.note(
        5,
        "Jethro comes with Moses' wife and sons to the camp at God's mountain.",
    );
    t.note(6, "He sends word to Moses of their arrival.");
    t.note(
        7,
        "Moses welcomes him, they greet one another, and they enter the tent.",
    );
    t.note(
        8,
        "Moses recounts the deliverance, and the hardships on the way.",
    );
    t.note(9, "Jethro rejoices over Israel's deliverance.");
    t.note(
        10,
        "He blesses the LORD who rescued Israel from Egypt and Pharaoh.",
    );
    t.note(
        11,
        "Jethro recognizes the LORD as greater than all gods despite Egypt's pride.",
    );
    t.note(
        12,
        "Jethro brings sacrifices and eats before God with Aaron and the elders.",
    );
    t.note(
        13,
        "The next day Moses hears disputes from morning to evening.",
    );
    t.note(
        14,
        "Jethro asks why the people must stand all day while Moses judges alone.",
    );
    t.note(15, "Moses says they come to him to inquire of God.");
    t.note(16, "He settles disputes and teaches God's statutes.");
    t.note(17, "Jethro says the arrangement is not good.");
    t.note(18, "The burden will wear out Moses and the people alike.");
    t.note(
        19,
        "Jethro advises Moses to represent the people before God.",
    );
    t.note(
        20,
        "Moses should teach the statutes and the way they ought to live.",
    );
    t.note(
        21,
        "He should appoint able and trustworthy leaders who refuse dishonest gain.",
    );
    t.note(
        22,
        "The appointed leaders should judge ordinary disputes and refer hard cases to Moses.",
    );
    t.note(23, "With God's approval the shared burden will let Moses endure and the people leave in peace.");
    t.note(24, "Moses listens and follows the counsel.");
    w.exodus.judicial_group_sizes.extend([10, 50, 100, 1000]);
    t.note(
        25,
        "He appoints leaders of thousands, hundreds, fifties and tens.",
    );
    w.exodus.hard_cases_referred_to = Some("Moses");
    t.note(
        26,
        "The leaders hear ordinary cases and send the difficult ones to Moses.",
    );
    w.relocate(&[MIDIAN_PRIEST], "Midian");
    t.note(
        27,
        "Moses sees Jethro off, and Jethro returns to his own land.",
    );
}
