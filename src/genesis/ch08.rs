use super::ch06::FLOOD_DAYS;
use super::ch07::RAIN_DAYS;
use crate::Trace;

#[derive(Debug, PartialEq, Eq)]
enum DoveReport {
    NoRest,
    OliveLeaf,
    NoReturn,
}

#[derive(Default)]
struct Survey {
    waited_since_first_release: u8,
    receding_confirmed: bool,
}

impl Survey {
    fn observe(&mut self, display: DoveReport) {
        if display == DoveReport::OliveLeaf {
            self.receding_confirmed = true;
        }
    }

    fn wait_week(&mut self) -> u8 {
        self.waited_since_first_release += 7;
        self.waited_since_first_release
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    t.note(1, "God remembers Noah and the animals aboard; a wind passes over the earth and the water subsides.");
    t.note(
        2,
        "The fountains and sky windows close, and the rain is restrained.",
    );
    t.note(
        3,
        format!("The waters continue to recede; the account marks {FLOOD_DAYS} days."),
    );
    t.note(
        4,
        "On month 7, day 17, the ark rests on the mountains of Ararat.",
    );
    t.note(5, "By month 10, day 1, the mountain tops are visible.");
    t.note(
        6,
        format!("After a period of {RAIN_DAYS} days Noah opens the window he made in the ark."),
    );
    t.note(
        7,
        "Noah sends a raven, which goes back and forth until the water dries up.",
    );
    // 8:8–12: a fresh leaf is evidence of receding water, not permission to disembark.
    let mut survey = Survey::default();
    t.note(
        8,
        "Noah sends a dove to test whether the ground has emerged from the water.",
    );
    survey.observe(DoveReport::NoRest);
    t.note(
        9,
        "With nowhere to rest, the dove returns and Noah takes her back into the ark.",
    );
    t.note(
        10,
        format!(
            "Noah waits {} days from the first dove flight and sends her out again.",
            survey.wait_week()
        ),
    );
    survey.observe(DoveReport::OliveLeaf);
    if survey.receding_confirmed {
        t.note(
            11,
            "At evening the dove brings a fresh olive leaf; Noah knows the waters have receded.",
        );
    }
    let elapsed = survey.wait_week();
    survey.observe(DoveReport::NoReturn);
    t.note(
        12,
        format!("The third release is {elapsed} days after the first; the dove does not return."),
    );
    t.note(
        13,
        "In year 601, month 1, day 1, Noah lifts the cover and sees that the surface has dried.",
    );
    t.note(14, "By month 2, day 27, the earth is dry.");
    t.note(15, "God speaks to Noah.");
    t.note(
        16,
        "Noah, his wife, his sons, and their wives are told to leave the ark.",
    );
    t.note(
        17,
        "Bring out the birds, livestock, and moving things so they can multiply on the earth.",
    );
    t.note(18, "Noah and his household leave.");
    t.note(
        19,
        "The animals, creeping things, and birds go out by families.",
    );
    t.note(
        20,
        "Noah builds an altar and offers representatives of the clean animals and birds.",
    );
    t.note(21, "The LORD receives the aroma and resolves not to repeat this destruction or curse the ground because of humanity.");
    t.note(22, "While earth remains, sowing and harvest, cold and heat, summer and winter, day and night will not cease.");
    t
}
