use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Neither spread false reports nor join in malicious testimony.",
    );

    t.note(
        2,
        "Do not follow a crowd into wrongdoing or bend testimony to please it.",
    );

    t.note(3, "Poverty is no reason to favor a person in a dispute.");

    t.note(4, "Return even an enemy's wandering ox or donkey.");

    t.note(
        5,
        "Help even an enemy whose donkey has fallen under a burden.",
    );

    t.note(6, "Do not deny poor litigants justice.");

    t.note(
        7,
        "Avoid false charges and the condemnation of the innocent.",
    );

    t.note(8, "Do not take bribes, which distort judgment.");

    t.note(
        9,
        "Do not oppress a foreigner; Israel knows what it was like in Egypt.",
    );

    t.note(10, "Sow the land and gather its harvests for six years.");
    w.exodus.fallow_every_years = Some(7);
    t.note(11, "Let the land, vineyard and olive grove rest in year seven, leaving food for the poor and wild animals.");

    t.note(
        12,
        "Rest on day seven so animals, workers and foreigners can also rest.",
    );

    t.note(
        13,
        "Observe these instructions and do not invoke other gods.",
    );

    t.note(14, "There are to be three annual feasts.");
    if w.exodus.passover_memorial_established {
        w.exodus.annual_festivals.insert("Unleavened Bread");
    }
    t.note(
        15,
        "The first is Unleavened Bread in Abib, recalling release from Egypt.",
    );
    w.exodus.annual_festivals.extend(["Harvest", "Ingathering"]);
    t.note(
        16,
        "Harvest brings the first fruits, and Ingathering comes at year's end.",
    );

    t.note(
        17,
        "The men are to appear before the LORD three times a year.",
    );

    t.note(
        18,
        "Do not combine leaven with the sacrificial blood or leave the festival fat until morning.",
    );

    t.note(
        19,
        "Bring the first fruits to the LORD and do not boil a young goat in its mother's milk.",
    );
    // A promise to guide is not arrival or possession of the land.
    w.exodus.sinai_guide_promised = true;
    t.note(
        20,
        "The LORD promises an angel to guard and lead them on the road.",
    );

    t.note(
        21,
        "Israel is told to listen to him, since the LORD's name is in him.",
    );

    t.note(
        22,
        "The LORD promises opposition to Israel's enemies if Israel listens.",
    );

    t.note(
        23,
        "The angel will go before them into the lands of the named peoples.",
    );

    t.note(24, "They are not to adopt the worship there.");

    t.note(
        25,
        "The LORD promises bread, water and health if Israel serves him.",
    );

    t.note(
        26,
        "The promise includes fruitfulness and a full span of life.",
    );

    t.note(27, "He will send fear ahead and turn opposition back.");

    t.note(28, "The LORD promises to send the hornet ahead of Israel.");

    t.note(
        29,
        "Removal in one year would leave the land desolate and overrun.",
    );

    t.note(
        30,
        "Inheritance will instead come gradually as Israel grows.",
    );

    t.note(31, "The promised boundaries run from the sea to the Philistine sea and from the wilderness to the River.");

    t.note(
        32,
        "Israel is not to covenant with the peoples or their gods.",
    );

    t.note(
        33,
        "The reason given is the danger of being drawn into their worship.",
    );
}
