use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Israel reaches the wilderness of Sinai in the third month after leaving Egypt.",
    );
    let previous = w.exodus.camp.replace("Sinai");
    w.exodus.wilderness_water_drinkable = None;
    t.note(
        2,
        format!(
            "From {} Israel comes to encamp before Sinai.",
            previous.unwrap_or("the previous camp")
        ),
    );

    t.note(
        3,
        "Moses ascends, and the LORD speaks to the house of Jacob through him.",
    );

    t.note(
        4,
        "The LORD recalls carrying Israel like an eagle carries its young.",
    );
    w.exodus.sinai_covenant_offered = true;
    t.note(
        5,
        "The LORD offers Israel a treasured place among the nations if they keep his covenant.",
    );

    t.note(6, "They are to be a priestly kingdom and a holy nation.");

    t.note(7, "Moses relays the words to the elders.");
    // Agreement in principle is not the ratification that follows in chapter 24.
    w.exodus.sinai_pledge = true;
    t.note(
        8,
        "The people pledge to do all that the LORD says, and Moses reports their answer.",
    );

    t.note(
        9,
        "The LORD will speak in a thick cloud so the people hear him address Moses.",
    );

    t.note(
        10,
        "The people are to prepare over two days and wash their clothes.",
    );

    t.note(
        11,
        "The LORD will descend upon Sinai in their sight on the third day.",
    );
    w.exodus.sinai_boundary = true;
    t.note(12, "The LORD commands a boundary around the mountain.");

    t.note(
        13,
        "Neither people nor animals are to cross it before the appointed signal.",
    );

    t.note(
        14,
        "Moses consecrates the people, and they wash their clothes.",
    );

    t.note(15, "He reminds them to be ready for the third day.");

    t.note(
        16,
        "On the third morning thunder, lightning, cloud and loud trumpet frighten the camp.",
    );

    t.note(
        17,
        "Moses leads them out of the camp to the foot of the mountain.",
    );

    t.note(18, "Sinai smokes and quakes as the LORD descends in fire.");

    t.note(
        19,
        "The trumpet grows louder; Moses speaks and God answers him.",
    );

    t.note(20, "Called by the LORD, Moses goes to the summit.");

    t.note(
        21,
        "The LORD sends Moses down to warn against breaking through merely to look.",
    );

    t.note(
        22,
        "Even the priests are to prepare themselves before approaching.",
    );

    t.note(
        23,
        "Moses points out the boundary already set around the mountain.",
    );

    t.note(
        24,
        "The LORD tells Moses to bring Aaron up, not the priests and the people.",
    );

    t.note(25, "Moses goes down and relays the warning.");
}
