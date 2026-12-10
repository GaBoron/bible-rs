use crate::Trace;

#[derive(PartialEq, Eq)]
enum Custody {
    WithAbraham,
    WithAbimelech,
}
struct Gerar {
    sarah: Custody,
    household_healed: bool,
}

impl Gerar {
    /// 20:7 and 17: restoration comes before the promised prayer and healing.
    fn restore(&mut self) {
        assert!(self.sarah == Custody::WithAbimelech);
        self.sarah = Custody::WithAbraham;
    }

    fn heal_after_prayer(&mut self) {
        assert!(self.sarah == Custody::WithAbraham);
        self.household_healed = true;
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut gerar = Gerar {
        sarah: Custody::WithAbraham,
        household_healed: false,
    };
    t.note(
        1,
        "Abraham goes toward the Negev, between Kadesh and Shur, and sojourns in Gerar.",
    );
    gerar.sarah = Custody::WithAbimelech;
    t.note(
        2,
        "Abraham calls Sarah his sister; Abimelech king of Gerar takes her.",
    );
    t.note(
        3,
        "God comes in a dream to warn Abimelech that the woman he took is already married.",
    );
    t.note(
        4,
        "Abimelech has not touched her and asks whether God would kill a righteous nation.",
    );
    t.note(
        5,
        "He says both had presented themselves as siblings; he took Sarah without guilty intent.",
    );
    t.note(
        6,
        "God acknowledges his innocence of intent and says he prevented him from touching her.",
    );
    t.note(7,"The king must return Sarah; Abraham is a prophet and will pray for him. Refusal will mean death for the king and his people.");
    t.note(
        8,
        "Early the next morning Abimelech tells the household, and they are afraid.",
    );
    t.note(
        9,
        "He summons Abraham and asks why he did what could bring such guilt upon the kingdom.",
    );
    t.note(
        10,
        "Abimelech asks what Abraham saw in Gerar that prompted it.",
    );
    t.note(11,"Abraham says he feared there was no fear of God there and that he would be killed for his wife.");
    t.note(
        12,
        "He says Sarah shares his father, but not his mother, and became his wife.",
    );
    t.note(13,"He explains that since leaving his father's house, he had asked Sarah to call him her brother wherever they traveled.");
    gerar.restore();
    t.note(
        14,
        "Abimelech gives Abraham livestock and servants and returns Sarah to him.",
    );
    t.note(15, "Abimelech tells him to settle anywhere in his land.");
    t.note(
        16,
        "He tells Sarah that a thousand pieces of silver are given as a public vindication.",
    );
    gerar.heal_after_prayer();
    t.note(17,"Abraham prays, and God heals Abimelech, his wife, and his servants so they can bear children.");
    t.note(
        18,
        "The LORD had closed the wombs of Abimelech's house because of Sarah.",
    );
    assert!(gerar.household_healed);
    t
}
