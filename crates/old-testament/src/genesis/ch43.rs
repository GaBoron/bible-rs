use super::ch42::ten_brothers;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The famine remains severe in Canaan.");
    let travelers = ten_brothers(w);
    for brother in &travelers {
        w.person_mut(brother).assets.remove("Egyptian grain");
    }
    t.note(
        2,
        "When the grain is used up, Jacob asks the brothers to buy more.",
    );
    let requires = w.egypt_requires_benjamin;
    t.note(
        3,
        "Judah reminds him the ruler will not receive them without Benjamin.",
    );
    t.note(4, "They can go for food if Jacob sends their brother.");
    t.note(
        5,
        "If he refuses, they will not make a journey on which the ruler will not see them.",
    );
    t.note(
        6,
        "Israel asks why they told the man they have another brother.",
    );
    t.note(7,"They answer that he asked directly about their father and kin and they could not foresee his demand.");
    t.note(
        8,
        "Judah asks Israel to send Benjamin with him to save both households from starvation.",
    );
    w.benjamin_guarantor = Some("Judah");
    t.note(
        9,
        "Judah makes himself surety and takes lasting blame if the boy is not restored.",
    );
    t.note(
        10,
        "He says their delay has already cost the time for a second journey.",
    );
    t.note(
        11,
        "Israel tells them to take choice produce: balm, honey, spices, myrrh, nuts, and almonds.",
    );
    let returned = w.grain_sack_refunds.len();
    t.note(12,format!("He also orders fresh money and the return of the silver found in {returned} sacks, perhaps put there by mistake."));
    t.note(13, "He tells them to take Benjamin and go.");
    t.note(14,"He asks God for mercy, that both Simeon and Benjamin may return, accepting the risk of bereavement.");
    let mut arrival: Vec<_> = travelers
        .into_iter()
        .filter(|id| !w.captives.contains(id))
        .collect();
    arrival.push("Benjamin");
    w.relocate(&arrival, "Joseph’s Egyptian household");
    t.note(
        15,
        "They take the gift, double money, and Benjamin before Joseph in Egypt.",
    );
    if requires && arrival.contains(&"Benjamin") {
        w.egypt_requires_benjamin = false;
        t.note(
            16,
            "Seeing Benjamin, Joseph orders his steward to prepare a noon meal at the house.",
        );
    } else {
        t.note(16, "Joseph orders a meal at the house.");
    }
    t.note(17, "The steward admits them to the house as ordered.");
    t.note(
        18,
        "They fear being seized with their donkeys because of the returned silver.",
    );
    t.note(19, "They approach the steward at the entrance.");
    t.note(
        20,
        "They explain that the first time they came only to buy food.",
    );
    t.note(
        21,
        "They describe discovering the money in full in their sacks and offer it back.",
    );
    t.note(
        22,
        "They have brought other money too and do not know who placed the silver there.",
    );
    if !w.egypt_requires_benjamin && w.captives.remove("Simeon") {
        w.move_to("Simeon", "Joseph’s Egyptian household");
    }
    w.grain_sack_refunds.clear();
    t.note(
        23,
        "The steward reassures them, says he received their money, and brings Simeon out.",
    );
    t.note(
        24,
        "They receive water to wash and fodder for their donkeys.",
    );
    t.note(25, "They arrange their gift before Joseph comes at noon.");
    t.note(
        26,
        "They bow to the ground and present their gift when he comes.",
    );
    t.note(
        27,
        "Joseph asks whether they and their old father are well.",
    );
    t.note(28, "They say their father is alive and well and bow again.");
    t.note(
        29,
        "Joseph sees his brother Benjamin, Rachel's son, and blesses him.",
    );
    t.note(
        30,
        "Overcome at the sight of his brother, Joseph withdraws to weep.",
    );
    t.note(
        31,
        "He washes, returns composed, and orders the meal served.",
    );
    t.note(
        32,
        "Joseph, the Egyptians, and the Hebrews are served separately.",
    );
    t.note(
        33,
        "The brothers marvel that their seats are in birth order.",
    );
    t.note(
        34,
        "Benjamin receives five times the portion of the others. They drink and make merry.",
    );
}
