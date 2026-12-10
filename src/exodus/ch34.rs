use crate::world::TabletState;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The LORD calls for two replacement stones for the words on the tablets Moses broke.",
    );

    t.note(
        2,
        "Moses is to present himself at Sinai's summit in the morning.",
    );

    t.note(
        3,
        "No one is to accompany him or graze livestock near the mountain.",
    );
    w.exodus.moses_on_sinai = true;
    w.relocate(&["Moses"], "Mount Sinai");
    t.note(4, "Moses cuts two stones and takes them up Sinai early.");

    t.note(5, "The LORD descends in the cloud and proclaims his name.");

    t.note(
        6,
        "He declares himself merciful, gracious, patient and abundant in steadfast love and truth.",
    );

    t.note(7, "He forgives wrongdoing without treating guilt as innocent, and names consequences across generations.");

    t.note(8, "Moses bows to the ground in worship.");

    t.note(
        9,
        "He asks for the LORD's presence, forgiveness and acceptance of Israel as his own.",
    );
    // Preserve the breach as a historical event, even after renewal.
    w.exodus.sinai_covenant_renewed = w.exodus.sinai_covenant_violated;
    t.note(
        10,
        "The LORD declares a covenant and promises wonders before the people.",
    );

    t.note(
        11,
        "The promise names the inhabitants who will be driven out.",
    );

    t.note(
        12,
        "Israel must not bind itself by treaty to the inhabitants.",
    );

    t.note(
        13,
        "Their altars, pillars and Asherah poles are to be torn down.",
    );

    t.note(14, "The reason is the LORD's exclusive claim to worship.");

    t.note(
        15,
        "Treaties might bring Israel into the other peoples' sacrifices.",
    );

    t.note(
        16,
        "Marriage alliances might likewise lead their sons into those practices.",
    );

    t.note(17, "Make no cast idols.");

    t.note(
        18,
        "Keep Unleavened Bread in Abib, the month Israel left Egypt.",
    );

    t.note(
        19,
        "Firstborn males of herds and flocks belong to the LORD.",
    );

    t.note(20, "Redeem firstborn donkeys and sons according to the ordinance and do not appear empty-handed.");

    t.note(
        21,
        "Rest on the seventh day even in plowing time and harvest.",
    );
    if w.exodus.annual_festivals.remove("Harvest") {
        w.exodus.annual_festivals.insert("Weeks (Harvest)");
    }
    t.note(
        22,
        "Observe Weeks at the wheat first fruits and Ingathering at the year's turn.",
    );

    t.note(
        23,
        "All males are to appear before the LORD three times yearly.",
    );

    t.note(
        24,
        "The LORD promises that when Israel goes to worship its land will be secure.",
    );

    t.note(
        25,
        "Keep leaven apart from sacrifice and leave none of the Passover offering until morning.",
    );

    t.note(26, "Bring the first of the first fruits to the LORD, and do not boil a young goat in its mother's milk.");

    t.note(
        27,
        "The LORD tells Moses to write the words in accordance with which the covenant is made.",
    );
    if w.exodus.testimony_tablets == TabletState::Broken {
        w.exodus.testimony_tablets = TabletState::RenewedPairWithMoses;
    }
    t.note(
        28,
        "Moses remains forty days and nights; the covenant words are written on the tablets.",
    );
    w.exodus.moses_on_sinai = false;
    w.relocate(&["Moses"], "Sinai camp");
    t.note(
        29,
        "Moses descends carrying the two tablets, unaware that his face is shining.",
    );

    t.note(
        30,
        "Aaron and Israel are afraid to draw near his radiant face.",
    );

    t.note(
        31,
        "Moses calls Aaron and the leaders back and talks with them.",
    );

    t.note(32, "The people then approach and hear all the commands.");

    t.note(33, "After speaking, Moses veils his face.");

    t.note(
        34,
        "He removes the veil when speaking with the LORD and delivers the words when he comes out.",
    );

    t.note(
        35,
        "Israel sees his face shine, and he replaces the veil until the next meeting.",
    );
}
