use crate::Trace;

pub(super) const NOAH_SONS: [&str; 3] = ["Shem", "Ham", "Japheth"];
pub(super) const FLOOD_DAYS: u16 = 150;

struct ArkPlan {
    cubits: [u16; 3],
    decks: u8,
    pitch_inside_and_out: bool,
}

impl ArkPlan {
    fn ready(&self) -> bool {
        self.cubits.iter().all(|n| *n > 0) && self.decks == 3 && self.pitch_inside_and_out
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    t.note(
        1,
        "Humanity multiplies over the ground, and daughters are born.",
    );
    t.note(2, "The sons of God see that the daughters of humanity are beautiful and take wives of their choosing.");
    t.note(3, "The LORD says that his Spirit will not strive with flesh forever and appoints one hundred and twenty years.");
    t.note(4, "The Nephilim are on the earth then and afterward; the unions produce the mighty people of old, people of renown.");
    t.note(
        5,
        "The LORD sees great wickedness and continually evil intentions.",
    );
    t.note(
        6,
        "The LORD regrets making humanity on earth and grieves in his heart.",
    );
    t.note(
        7,
        "The LORD declares judgment on humanity and on animals, creeping things, and birds.",
    );
    t.note(8, "Noah, however, finds favor with the LORD.");
    t.note(9, "Noah's account begins: he is righteous and blameless among his contemporaries and walks with God.");
    t.note(
        10,
        format!("The sons of Noah are {}.", NOAH_SONS.join(", ")),
    );
    t.note(
        11,
        "The earth is corrupt before God and filled with violence.",
    );
    t.note(12, "God sees that all flesh has corrupted its way.");
    t.note(13, "God tells Noah that the violence has brought an end for all flesh together with the earth.");

    // 6:14–16 is a specification in narrative units (cubits), not a conversion to modern dimensions.
    let plan = ArkPlan {
        cubits: [300, 50, 30],
        decks: 3,
        pitch_inside_and_out: true,
    };
    t.note(
        14,
        "Build a ship of gopher wood with rooms and pitch on the inside and outside.",
    );
    let [length, width, height] = plan.cubits;
    t.note(
        15,
        format!("Dimensions in cubits: length {length}, width {width}, height {height}."),
    );
    t.note(
        16,
        format!(
            "Finish the roof to a cubit upward; set a door in the side and provide {} decks.",
            plan.decks
        ),
    );
    t.note(
        17,
        "God declares that floodwaters will destroy life that breathes under the sky.",
    );
    t.note(18, "God promises a covenant with Noah, who is to embark with his wife, sons, and daughters-in-law.");
    t.note(
        19,
        "Two of each sort, male and female, are to be kept alive aboard.",
    );
    t.note(
        20,
        "Pairs of birds, livestock, and creeping things will come by their kinds.",
    );
    t.note(21, "Gather supplies for the people and the creatures.");
    assert!(plan.ready());
    t.note(22, "Noah carries out everything God commanded.");
    t
}
