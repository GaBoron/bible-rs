use crate::world::{Structure, TabletState};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "As Moses remains away, the people ask Aaron for gods to lead them.",
    );

    t.note(
        2,
        "Aaron asks their households to bring their gold earrings.",
    );

    t.note(3, "The people bring the rings they are wearing.");
    w.exodus.golden_calf_present = true;
    w.exodus.sinai_covenant_violated = true;
    t.note(
        4,
        "Aaron fashions the rings into a calf, and the people credit it with the Exodus.",
    );
    w.build("Sinai", "Calf altar", Structure::Altar);
    t.note(
        5,
        "Aaron builds an altar before the calf and announces a feast.",
    );

    t.note(
        6,
        "The people bring offerings, eat, drink and rise to revel.",
    );

    t.note(
        7,
        "The LORD sends Moses down because the people have acted corruptly.",
    );

    t.note(
        8,
        "He recounts their departure from the command and their worship of the calf.",
    );

    t.note(9, "The LORD calls them stiff-necked.");

    t.note(
        10,
        "He threatens to consume the people and make a nation from Moses.",
    );

    t.note(
        11,
        "Moses appeals to the LORD concerning those he brought out of Egypt.",
    );

    t.note(12, "He asks the LORD to turn away from judgment and not give Egypt reason to malign the deliverance.");

    t.note(
        13,
        "He invokes the oath to Abraham, Isaac and Israel about descendants and land.",
    );

    t.note(14, "The LORD relents from the threatened destruction.");
    w.exodus.moses_on_sinai = false;
    w.relocate(&["Moses", "Joshua"], "Sinai camp");
    t.note(
        15,
        "Moses goes down with both tablets, inscribed on both faces.",
    );

    t.note(16, "Both the tablets and their writing are God's work.");

    t.note(
        17,
        "Joshua hears the shouting and thinks it sounds like battle.",
    );

    t.note(18, "Moses hears singing rather than victory or defeat.");
    if w.exodus.testimony_tablets == TabletState::FirstPairWithMoses {
        w.exodus.testimony_tablets = TabletState::Broken;
    }
    t.note(
        19,
        "Seeing the calf and dancing, Moses shatters the tablets beneath Sinai.",
    );
    w.exodus.golden_calf_present = false;
    t.note(
        20,
        "Moses destroys the calf and makes the people drink water mixed with its remains.",
    );

    t.note(
        21,
        "He asks Aaron what the people did that led him to bring this offense upon them.",
    );

    t.note(
        22,
        "Aaron asks Moses to restrain his anger and blames the people's disposition.",
    );

    t.note(23, "He recounts their demand when Moses did not return.");

    t.note(24, "Aaron claims the calf emerged from the fire, unlike the earlier account of his workmanship.");

    t.note(
        25,
        "Moses finds the camp in disorder after Aaron let the people run loose.",
    );

    t.note(
        26,
        "At the camp gate Moses calls those loyal to the LORD; the Levites gather.",
    );

    t.note(27, "Moses delivers judgment against the camp's rebellion.");

    t.note(
        28,
        "The Levites act on Moses' word and about three thousand fall.",
    );

    t.note(
        29,
        "Moses calls them to consecration after the judgment divided households.",
    );

    t.note(
        30,
        "The following day Moses admits the people's grave offense and seeks atonement.",
    );

    t.note(31, "Moses tells the LORD that Israel made gods of gold.");

    t.note(
        32,
        "He asks for forgiveness, offering even to be erased from the book himself.",
    );

    t.note(
        33,
        "The LORD says those who have sinned are answerable for their own offense.",
    );

    t.note(
        34,
        "Moses is to lead onward under the angel's guidance, but punishment is not dismissed.",
    );

    t.note(35, "The LORD strikes the people for the calf Aaron made.");
}
