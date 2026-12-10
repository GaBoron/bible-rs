use crate::Trace;

#[derive(PartialEq, Eq)]
enum Location {
    Household,
    RoadToShur,
    Returned,
}

struct Hagar {
    location: Location,
    with_child: bool,
    promised_name: Option<&'static str>,
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut hagar = Hagar {
        location: Location::Household,
        with_child: false,
        promised_name: None,
    };
    t.note(
        1,
        "Sarai has borne Abram no child; Hagar is her Egyptian servant.",
    );
    t.note(2,"Sarai says the LORD has kept her from bearing and asks Abram to have a child through Hagar; he agrees.");
    t.note(
        3,
        "After ten years in Canaan, Sarai gives her servant Hagar to Abram as wife.",
    );
    hagar.with_child = true;
    t.note(
        4,
        "Hagar conceives and begins to regard Sarai with contempt.",
    );
    t.note(
        5,
        "Sarai blames Abram and calls on the LORD to judge between them.",
    );
    assert!(hagar.location == Location::Household);
    hagar.location = Location::RoadToShur;
    t.note(
        6,
        "Abram leaves Hagar in Sarai's power. Sarai deals harshly with her, and Hagar flees.",
    );
    t.note(
        7,
        "The LORD's angel finds Hagar at a wilderness spring on the road to Shur.",
    );
    t.note(
        8,
        "Asked where she came from and where she is going, Hagar says she is fleeing Sarai.",
    );
    t.note(
        9,
        "The angel tells Hagar to return and submit to her mistress.",
    );
    t.note(
        10,
        "The angel promises that Hagar's descendants will be too numerous to count.",
    );
    // 16:11 supplies the child's name before the birth recorded in verse 15.
    hagar.promised_name = Some("Ishmael");
    t.note(
        11,
        format!(
            "The angel says her son will be named {} because the LORD has heard her suffering.",
            hagar.promised_name.unwrap()
        ),
    );
    t.note(12,"He will be like a wild donkey among people, in conflict with others and opposed to his brothers.");
    t.note(
        13,
        "Hagar calls the LORD the God who sees, marveling that she has seen him and stayed alive.",
    );
    t.note(
        14,
        "The well is named Beer Lahai Roi, between Kadesh and Bered.",
    );
    assert!(hagar.with_child && hagar.location == Location::RoadToShur);
    hagar.location = Location::Returned;
    hagar.with_child = false;
    t.note(
        15,
        format!(
            "Hagar bears Abram a son, and Abram names him {}.",
            hagar.promised_name.unwrap()
        ),
    );
    t.note(16, "Abram is eighty-six when Hagar bears Ishmael.");
    assert!(hagar.location == Location::Returned && !hagar.with_child);
    t
}
