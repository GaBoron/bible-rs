use crate::world::{DepartureOffer, Plague};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The LORD sends Moses back to demand release so the people can worship.",
    );
    t.note(2, "Refusal will bring frogs across Egypt.");
    t.note(
        3,
        "The river will teem with them and they will invade houses, beds, and kitchens.",
    );
    t.note(4, "They will reach Pharaoh, his people, and his servants.");
    t.note(
        5,
        "Aaron receives the command to bring the frogs out of the waters.",
    );
    w.exodus.plagues_seen.push(Plague::Frogs);
    t.note(6, "Frogs rise and cover the land.");
    t.note(7, "The magicians imitate the sign.");
    t.note(8,"Pharaoh asks Moses and Aaron to pray for their removal and promises to let the people sacrifice.");
    t.note(
        9,
        "Moses gives Pharaoh the choice of when to ask that only the river frogs remain.",
    );
    t.note(
        10,
        "Pharaoh says tomorrow, and Moses agrees so Pharaoh may know no one is like the LORD.",
    );
    t.note(
        11,
        "The frogs will depart from people and homes and remain only in the river.",
    );
    t.note(12, "Moses and Aaron leave and Moses prays.");
    t.note(13, "The frogs in houses, courts, and fields die.");
    t.note(14, "They are gathered in heaps, and the land stinks.");
    t.note(
        15,
        "Once granted relief, Pharaoh hardens his heart and does not listen.",
    );
    t.note(16, "The next sign is announced against Egypt's dust.");
    w.exodus.plagues_seen.push(Plague::Lice);
    t.note(
        17,
        "Lice rise from the dust and spread on people and animals.",
    );
    t.note(18, "The magicians cannot reproduce this sign.");
    t.note(
        19,
        "They call it the finger of God, but Pharaoh still ignores the demand.",
    );
    t.note(
        20,
        "Moses must meet Pharaoh by the water another morning and demand release.",
    );
    t.note(
        21,
        "The LORD warns of swarms covering Egyptians, their houses, and the ground.",
    );
    if w.goshen_granted {
        t.note(
            22,
            "Goshen, where Israel has lived since Joseph's time, is singled out for protection.",
        );
    }
    t.note(
        23,
        "The distinction between the peoples will be visible tomorrow.",
    );
    w.exodus.plagues_seen.push(Plague::Flies);
    t.note(
        24,
        "Swarms invade Pharaoh's and his servants' houses and ruin the land.",
    );
    w.exodus.departure_offer = Some(DepartureOffer::SacrificeInEgypt);
    t.note(25, "Pharaoh suggests they sacrifice without leaving Egypt.");
    t.note(
        26,
        "Moses says doing what Egyptians abhor in front of them would put Israel in danger.",
    );
    t.note(
        27,
        "He insists on a three-day journey to worship as God directs.",
    );
    w.exodus.departure_offer = Some(DepartureOffer::NearWilderness);
    t.note(
        28,
        "Pharaoh offers a short wilderness journey and asks for prayer.",
    );
    t.note(
        29,
        "Moses promises to ask for relief and warns Pharaoh not to break his word again.",
    );
    t.note(30, "Moses goes out and prays.");
    t.note(
        31,
        "The LORD removes every swarm from Pharaoh, the servants, and the people.",
    );
    w.exodus.departure_offer = None;
    t.note(
        32,
        "Pharaoh hardens his heart again and retracts his permission before Israel departs.",
    );
}
