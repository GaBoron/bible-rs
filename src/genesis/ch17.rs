use crate::Trace;

struct Covenant {
    abram: &'static str,
    sarai: &'static str,
    covenant_heir: Option<&'static str>,
    sign_age_days: u8,
}

enum HouseholdStatus {
    Born,
    Purchased,
}

impl Covenant {
    /// 17:12–13 includes both household categories and specifies the eighth day for newborns.
    fn applies_to(&self, male: bool, age_days: u32, _status: HouseholdStatus) -> bool {
        male && age_days >= u32::from(self.sign_age_days)
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut c = Covenant {
        abram: "Abram",
        sarai: "Sarai",
        covenant_heir: None,
        sign_age_days: 8,
    };
    const ABRAM_AGE: u8 = 99;
    const ISHMAEL_AGE: u8 = 13;
    t.note(
        1,
        format!(
            "At {ABRAM_AGE}, {} meets the LORD, God Almighty, who calls him to walk blamelessly.",
            c.abram
        ),
    );
    t.note(
        2,
        "God declares a covenant and promises to multiply Abram greatly.",
    );
    t.note(3, "Abram falls on his face and God speaks.");
    t.note(4, "Abram is to father a multitude of nations.");
    let old = c.abram;
    c.abram = "Abraham";
    t.note(
        5,
        format!(
            "{old} is renamed {} because he is made father of many nations.",
            c.abram
        ),
    );
    t.note(6, "Many peoples and kings will come from Abraham.");
    t.note(
        7,
        "God makes the covenant enduring for Abraham and his descendants and will be their God.",
    );
    t.note(
        8,
        "God gives Canaan, the land of his sojourn, as an enduring possession.",
    );
    t.note(
        9,
        "Abraham and his descendants are told to keep the covenant across their generations.",
    );
    t.note(
        10,
        "Circumcision is required of the males of the household.",
    );
    t.note(11, "The mark in the flesh is a sign of the covenant.");
    t.note(12,format!("The sign is required at {} days for males in the family, whether born in the household or bought from foreigners.",c.sign_age_days));
    assert!(
        c.applies_to(true, 8, HouseholdStatus::Born)
            && c.applies_to(true, 365, HouseholdStatus::Purchased)
    );
    assert!(!c.applies_to(true, 7, HouseholdStatus::Born));
    t.note(
        13,
        "Those born or bought into the house both bear the covenant sign.",
    );
    t.note(
        14,
        "An uncircumcised male who breaks this covenant is to be cut off from his people.",
    );
    let old = c.sarai;
    c.sarai = "Sarah";
    t.note(15, format!("{old} is renamed {}.", c.sarai));
    t.note(
        16,
        "God promises to bless Sarah with a son, and to make her a mother of nations and kings.",
    );
    t.note(17,"Abraham falls on his face and laughs at the thought of a child to a man of one hundred and a woman of ninety.");
    t.note(18, "Abraham asks that Ishmael might live before God.");
    c.covenant_heir = Some("Isaac");
    t.note(
        19,
        format!(
            "God names Sarah's promised son {} and establishes the covenant with his descendants.",
            c.covenant_heir.unwrap()
        ),
    );
    t.note(20,"God hears the request for Ishmael: he will be fruitful, father twelve princes, and become a great nation.");
    t.note(21,"The specific covenant is with Isaac, whom Sarah is to bear at the appointed time next year.");
    t.note(22, "God finishes speaking and goes up from Abraham.");
    t.note(
        23,
        "Abraham marks Ishmael and the eligible men of the household that same day as God directs.",
    );
    t.note(
        24,
        format!("Abraham is {ABRAM_AGE} when he is circumcised."),
    );
    t.note(
        25,
        format!("Ishmael is {ISHMAEL_AGE} when he is circumcised."),
    );
    t.note(26, "Abraham and Ishmael receive the sign on the same day.");
    t.note(27,"The household's men, both those born in the house and those acquired from foreigners, receive it with him.");
    t
}
