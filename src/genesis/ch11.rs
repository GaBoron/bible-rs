use crate::Trace;

struct City {
    shared_speech: bool,
    construction: bool,
    scattered: bool,
}

impl City {
    /// 11:7–8 connects divided speech with the end of their shared work.
    fn divide_and_scatter(&mut self) {
        self.shared_speech = false;
        self.construction = false;
        self.scattered = true;
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut city = City {
        shared_speech: true,
        construction: false,
        scattered: false,
    };
    t.note(1, "The whole earth shares one speech and one language.");
    t.note(2, "Traveling east, the people settle a plain in Shinar.");
    t.note(
        3,
        "They fire bricks to stand for stone and use tar instead of mortar.",
    );
    city.construction = city.shared_speech;
    t.note(4, "They begin a city and a tower reaching skyward to make themselves a name and avoid scattering.");
    t.note(5, "The LORD comes down to see what they build.");
    assert!(city.shared_speech && city.construction);
    t.note(6, "The LORD observes that one people with one language has begun this work and could do what they plan.");
    t.note(
        7,
        "The LORD resolves to confuse their language so they no longer understand one another.",
    );
    city.divide_and_scatter();
    if city.scattered && !city.construction {
        t.note(
            8,
            "The workers scatter across the earth and stop building the city.",
        );
    }
    t.note(9, "The place is called Babel because their language was confused and they scattered from there.");
    t.note(
        10,
        "Shem fathers Arpachshad at one hundred, two years after the flood.",
    );
    t.note(
        11,
        "Shem lives five hundred years after the birth and has other sons and daughters.",
    );
    // 11:12–25 records the age at each named birth and the time afterward separately.
    for (i, (parent, child, birth_age, later)) in [
        ("Arpachshad", "Shelah", 35, 403),
        ("Shelah", "Eber", 30, 403),
        ("Eber", "Peleg", 34, 430),
        ("Peleg", "Reu", 30, 209),
        ("Reu", "Serug", 32, 207),
        ("Serug", "Nahor", 30, 200),
        ("Nahor", "Terah", 29, 119),
    ]
    .into_iter()
    .enumerate()
    {
        let verse = 12 + 2 * i as u16;
        t.note(verse, format!("{parent} fathers {child} at {birth_age}."));
        t.note(
            verse + 1,
            format!("{parent} lives {later} more years and has other sons and daughters."),
        );
    }
    t.note(
        26,
        "Terah is seventy when the account names his sons Abram, Nahor, and Haran.",
    );
    t.note(
        27,
        "Terah's family account begins with those three sons; Haran fathers Lot.",
    );
    t.note(
        28,
        "Haran dies during Terah's lifetime in his native Ur of the Chaldees.",
    );
    t.note(
        29,
        "Abram marries Sarai; Nahor marries Milcah, the daughter of Haran, who also fathers Iscah.",
    );
    t.note(30, "Sarai has no child.");
    let (origin, intended, settlement) = ("Ur of the Chaldees", "Canaan", "Haran");
    t.note(31, format!("Terah takes Abram, Lot, and Sarai out of {origin} toward {intended}. They settle instead at {settlement}."));
    t.note(
        32,
        format!("Terah lives two hundred and five years and dies in {settlement}."),
    );
    t
}
