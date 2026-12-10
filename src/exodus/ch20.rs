use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    w.exodus.sinai_words_given = true;
    t.note(1, "God speaks these words.");

    t.note(
        2,
        "He identifies himself as the LORD who freed Israel from bondage in Egypt.",
    );

    t.note(3, "Have no other gods before the LORD.");

    t.note(
        4,
        "Make no idol in the likeness of anything in the sky, on land or in the waters.",
    );

    t.note(
        5,
        "Do not bow to or serve these images; the LORD warns of consequences across generations.",
    );

    t.note(
        6,
        "He shows steadfast love to those who love him and keep his commands.",
    );

    t.note(7, "Do not misuse the LORD's name.");

    t.note(8, "Remember and keep the Sabbath holy.");

    t.note(9, "Do ordinary work during six days.");

    t.note(10, "On the seventh day, rest also extends to household, workers, animals and resident foreigners.");

    t.note(
        11,
        "The Sabbath recalls God's six days of creation and rest on the seventh day.",
    );

    t.note(12, "Honor father and mother in the land the LORD gives.");

    t.note(13, "Do not murder.");

    t.note(14, "Do not commit adultery.");

    t.note(15, "Do not steal.");

    t.note(16, "Do not give false evidence against your neighbor.");

    t.note(17, "Do not covet what belongs to your neighbor.");

    t.note(
        18,
        "Thunder, lightning, trumpet and smoke make Israel stand at a distance.",
    );
    w.exodus.sinai_mediator = Some("Moses");
    t.note(
        19,
        "The people ask Moses to speak for God lest direct speech overwhelm them.",
    );

    t.note(
        20,
        "Moses tells them not to fear and explains the test as a restraint on wrongdoing.",
    );

    t.note(
        21,
        "The people stay back while Moses approaches the darkness.",
    );

    t.note(
        22,
        "The LORD reminds Israel that they heard him from heaven.",
    );

    t.note(23, "Israel is not to make gods of silver or gold.");
    // This is an instruction, not another altar added to the world.
    w.exodus
        .altar_materials_prescribed
        .extend(["earth", "unhewn stone"]);
    t.note(
        24,
        "An earthen altar serves for burnt and peace offerings where the LORD appoints his name.",
    );

    t.note(
        25,
        "If the altar is built of stone, it is not to be made of hewn stones.",
    );

    t.note(
        26,
        "There are to be no steps exposing the worshiper's nakedness.",
    );
}
