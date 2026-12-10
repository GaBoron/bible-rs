use crate::world::TabletState;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD addresses Moses.");
    w.record("Ahisamach", "Ahisamach");
    w.born("Uri", "Uri", &["Hur"]);
    w.born("Bezalel", "Bezalel", &["Uri"]);
    w.exodus.sanctuary_artisans.insert("Bezalel");
    t.note(2, "He names Bezalel son of Uri, grandson of Hur, of Judah.");

    t.note(
        3,
        "Bezalel is given wisdom, understanding and skill in workmanship.",
    );

    t.note(4, "His skills include work in gold, silver and bronze.");

    t.note(5, "They include cutting gemstones and carving wood.");
    w.born("Oholiab", "Oholiab", &["Ahisamach"]);
    w.exodus.sanctuary_artisans.insert("Oholiab");
    t.note(
        6,
        "Oholiab son of Ahisamach of Dan is appointed alongside him and other skilled workers.",
    );

    t.note(
        7,
        "Their commission includes the Tent, ark, mercy seat and furniture.",
    );

    t.note(
        8,
        "It includes the table, lampstand and incense altar with their vessels.",
    );

    t.note(
        9,
        "It also includes the bronze altar, basin and associated equipment.",
    );

    t.note(
        10,
        "They are to make the sacred garments for Aaron and his sons.",
    );

    t.note(
        11,
        "The commission includes the oil and incense according to the instructions.",
    );

    t.note(12, "The LORD turns to the Sabbath.");
    w.exodus.sabbath_covenant_sign = true;
    t.note(
        13,
        "It is a sign between the LORD and Israel for their generations.",
    );

    t.note(
        14,
        "The day is holy, with grave consequences for profaning it.",
    );

    t.note(
        15,
        "Six days are for work, and the seventh is a solemn rest.",
    );

    t.note(
        16,
        "Israel is to keep the Sabbath as a continuing covenant sign.",
    );

    t.note(
        17,
        "It recalls the Maker's six days of work and rest on the seventh.",
    );
    w.exodus.testimony_tablets = TabletState::FirstPairWithMoses;
    t.note(
        18,
        "When the speech ends, Moses receives two stone tablets written by God.",
    );
}
