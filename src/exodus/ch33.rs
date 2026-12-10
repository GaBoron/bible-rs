use crate::world::Structure;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The LORD directs Moses to lead Israel toward the land sworn to Abraham, Isaac and Jacob.",
    );

    t.note(
        2,
        "An angel will go before them into the countries of the peoples named.",
    );
    w.exodus.presence_promised_for_journey = Some(false);
    t.note(
        3,
        "The LORD initially says he will not go among this stubborn people lest they be consumed.",
    );

    t.note(4, "They mourn and do not put on their ornaments.");

    t.note(
        5,
        "The LORD tells them to put away their ornaments while awaiting his decision.",
    );
    w.exodus.israel_put_away_ornaments = true;
    t.note(6, "Israel removes its ornaments at Horeb and thereafter.");
    // This tent is in use now; the planned sanctuary is not erected until chapter 40.
    w.build(
        "Outside Sinai camp",
        "Provisional Tent of Meeting",
        Structure::House,
    );
    w.exodus.provisional_meeting_tent = Some("Outside Sinai camp");
    t.note(
        7,
        "Moses habitually pitches a meeting tent outside the camp for those who seek the LORD.",
    );

    t.note(
        8,
        "The people watch from their own tent doors whenever Moses goes there.",
    );

    t.note(
        9,
        "The cloud descends to the entrance while the LORD speaks to Moses.",
    );

    t.note(
        10,
        "Israel sees the cloud and worships from the tent doors.",
    );
    w.record("Nun", "Nun");
    w.born("Joshua", "Joshua", &["Nun"]);
    w.relocate(&["Moses"], "Sinai camp");
    w.relocate(&["Joshua"], "Outside Sinai camp");
    t.note(11, "The LORD speaks with Moses as with a friend; Moses returns, but Joshua son of Nun stays at the tent.");

    t.note(
        12,
        "Moses asks who will accompany him, appealing to the favor shown him.",
    );

    t.note(
        13,
        "He asks to know the LORD's way and reminds him that Israel is his people.",
    );
    w.exodus.presence_promised_for_journey = Some(true);
    t.note(14, "The LORD promises his presence and rest.");

    t.note(
        15,
        "Moses insists they must not proceed without that presence.",
    );

    t.note(
        16,
        "It is what makes the relation between the LORD and Israel known.",
    );

    t.note(
        17,
        "The LORD grants the request and says he knows Moses by name.",
    );

    t.note(18, "Moses asks to see the LORD's glory.");

    t.note(
        19,
        "The LORD will make his goodness pass by and proclaim his name, granting grace and mercy.",
    );

    t.note(20, "Moses may not see the LORD's face and live.");

    t.note(21, "The LORD directs him to a place on the rock.");

    t.note(
        22,
        "The LORD will shelter Moses in a cleft while the glory passes.",
    );

    t.note(
        23,
        "He will see only after it passes; the face remains unseen.",
    );
}
