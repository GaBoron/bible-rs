use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    w.joseph_identified_to_brothers = true;
    t.note(1,"Unable to hold back any longer, Joseph clears the room and reveals himself to his brothers.");
    t.note(
        2,
        "He weeps aloud, and the Egyptians and Pharaoh's house hear him.",
    );
    t.note(3,"Joseph gives his name and asks if his father is alive. His brothers are too afraid to answer.");
    t.note(
        4,
        "He calls them closer and says he is the brother they sold into Egypt.",
    );
    t.note(
        5,
        "Joseph tells them not to reproach themselves: God sent him ahead to preserve life.",
    );
    let reserve = w
        .egyptian_grain
        .as_mut()
        .expect("the reserve established in Genesis 41");
    let elapsed = 2;
    reserve.famine_years_elapsed = Some(elapsed);
    let remaining = reserve.years_of_famine - elapsed;
    t.note(6,format!("Famine has already lasted {elapsed} years, with {remaining} still to come without plowing or harvest."));
    t.note(
        7,
        "God sent him ahead to preserve their remnant and save their lives.",
    );
    t.note(8,"He sees God, not the brothers, as the one who sent him to become Pharaoh's adviser and ruler throughout Egypt.");
    t.note(
        9,
        "He tells them to hurry to his father and invite him to Egypt without delay.",
    );
    w.goshen_offer = true;
    t.note(10,"Joseph offers Goshen nearby for their children, grandchildren, flocks, herds, and possessions.");
    t.note(11,format!("He will provide for the household there so it does not fall into poverty during the remaining {remaining} famine years."));
    t.note(
        12,
        "He appeals to their own eyes and Benjamin's: it is Joseph speaking.",
    );
    t.note(13,"They are to tell Jacob what they have seen of Joseph's place in Egypt and bring him quickly.");
    w.captives.remove("Benjamin");
    t.note(
        14,
        "Joseph and Benjamin fall on each other's necks and weep.",
    );
    t.note(
        15,
        "Joseph embraces the others and weeps; afterward his brothers speak with him.",
    );
    t.note(
        16,
        "News reaches Pharaoh, and he and his servants welcome it.",
    );
    t.note(
        17,
        "Pharaoh tells Joseph to send the brothers with loaded animals back to Canaan.",
    );
    t.note(
        18,
        "They are to bring their father and households to enjoy the best of Egypt.",
    );
    t.note(
        19,
        "He orders wagons for the women and children and for their father.",
    );
    t.note(
        20,
        "They need not worry about their goods because the best of Egypt is offered to them.",
    );
    w.possessions("Jacob", &["Egyptian wagons for relocation"]);
    t.note(
        21,
        "Joseph supplies wagons under Pharaoh's order and provisions for the road.",
    );
    t.note(22,"He gives each brother clothing but gives Benjamin three hundred pieces of silver and five changes.");
    t.note(23,"He sends ten donkeys bearing goods and ten female donkeys carrying grain, bread, and provisions for Jacob.");
    t.note(
        24,
        "Joseph dismisses his brothers and urges them not to quarrel on the way.",
    );
    let brothers: Vec<_> = w
        .children_of("Jacob")
        .filter(|id| !matches!(*id, "Joseph" | "Dinah"))
        .collect();
    w.relocate(&brothers, "Canaan");
    t.note(25, "They go from Egypt to their father in Canaan.");
    t.note(26,"They say Joseph lives and rules Egypt. Jacob is stunned and does not believe them at first.");
    if w.person("Jacob")
        .unwrap()
        .assets
        .contains("Egyptian wagons for relocation")
    {
        w.jacob_believes_joseph_dead = false;
    }
    t.note(
        27,
        "They repeat Joseph's words, and Jacob revives when he sees the wagons Joseph sent.",
    );
    t.note(
        28,
        "Israel says it is enough: Joseph is alive, and he will go to see him before he dies.",
    );
}
