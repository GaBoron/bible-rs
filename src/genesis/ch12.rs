use crate::Trace;

#[derive(Debug, PartialEq, Eq)]
enum Place {
    Haran,
    Shechem,
    BethelAndAi,
    Negev,
    Egypt,
    EscortedOut,
}

struct Journey {
    place: Place,
    sarai_in_palace: bool,
    altars: Vec<Place>,
}

impl Journey {
    fn altar(&mut self) {
        self.altars.push(match self.place {
            Place::Shechem => Place::Shechem,
            Place::BethelAndAi => Place::BethelAndAi,
            _ => unreachable!("12:7–8 locates the two altars in the Canaan journey"),
        });
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut journey = Journey {
        place: Place::Haran,
        sarai_in_palace: false,
        altars: Vec::new(),
    };
    t.note(1, "The LORD calls Abram away from country, kin, and his father's house to a land he will show him.");
    t.note(
        2,
        "God promises a great nation, a blessing, and a great name; Abram is to become a blessing.",
    );
    t.note(3, "God will bless those who bless Abram and curse the one who despises him; all families on earth will be blessed through him.");
    assert_eq!(journey.place, Place::Haran);
    t.note(
        4,
        "Abram leaves Haran at seventy-five as the LORD directs, with Lot beside him.",
    );
    t.note(
        5,
        "Abram, Sarai, Lot, their possessions, and their household enter Canaan.",
    );
    journey.place = Place::Shechem;
    t.note(
        6,
        "They reach the oak of Moreh near Shechem; the Canaanites already inhabit the land.",
    );
    journey.altar();
    t.note(
        7,
        "The LORD appears, promising this land to Abram's offspring; Abram builds an altar.",
    );
    journey.place = Place::BethelAndAi;
    journey.altar();
    t.note(8, "Abram makes camp east of Bethel with Ai to the east. He builds another altar and calls on the LORD.");
    journey.place = Place::Negev;
    t.note(9, "Abram travels farther south.");
    journey.place = Place::Egypt;
    t.note(
        10,
        "Severe famine drives Abram to live as a foreigner in Egypt.",
    );
    t.note(
        11,
        "On approaching Egypt, Abram tells Sarai he knows she is beautiful.",
    );
    t.note(
        12,
        "He fears the Egyptians will kill him as her husband and spare her.",
    );
    t.note(
        13,
        "He asks Sarai to say she is his sister so he will be treated well and survive.",
    );
    t.note(14, "In Egypt her beauty is noticed.");
    journey.sarai_in_palace = true;
    t.note(
        15,
        "Pharaoh's officials praise her to him; she is taken into his house.",
    );
    t.note(
        16,
        "For her sake Abram receives livestock, donkeys, servants, and camels.",
    );
    if journey.sarai_in_palace {
        t.note(17, "The LORD afflicts Pharaoh and his household with plagues because of Sarai, Abram's wife.");
    }
    t.note(
        18,
        "Pharaoh summons Abram and asks why he did not disclose that she was his wife.",
    );
    // 12:19–20 ends the palace episode by reuniting the pair, then expelling them.
    journey.sarai_in_palace = false;
    t.note(19, "Pharaoh asks why Abram claimed she was his sister, then tells him to take his wife and leave.");
    journey.place = Place::EscortedOut;
    t.note(
        20,
        "Pharaoh orders an escort for Abram, Sarai, and all their possessions.",
    );
    assert!(!journey.sarai_in_palace && journey.altars.len() == 2);
    t
}
