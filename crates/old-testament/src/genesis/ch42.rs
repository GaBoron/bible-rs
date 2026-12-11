use crate::{Trace, World};

pub(super) fn ten_brothers(w: &World) -> Vec<&'static str> {
    w.children_of("Jacob")
        .filter(|id| !matches!(*id, "Joseph" | "Benjamin" | "Dinah"))
        .collect()
}

pub fn run(w: &mut World, t: &mut Trace) {
    let open = w.egyptian_grain.as_ref().is_some_and(|r| r.open_for_sale);
    t.note(
        1,
        "Jacob hears there is grain in Egypt and asks why his sons look at one another.",
    );
    t.note(
        2,
        "He tells them to buy grain in Egypt so that the household will live.",
    );
    let travelers = ten_brothers(w);
    if open {
        w.relocate(&travelers, "Egyptian grain market");
    }
    t.note(
        3,
        format!(
            "{} brothers go down to Egypt to buy grain.",
            travelers.len()
        ),
    );
    t.note(
        4,
        "Jacob keeps Benjamin behind for fear that harm will come to him.",
    );
    t.note(
        5,
        "Israel's sons join the buyers because Canaan is in famine.",
    );
    t.note(
        6,
        "Joseph governs the grain sale. The brothers bow down before him.",
    );
    t.note(7,"Joseph recognizes them but presents himself as a stranger and asks sternly where they come from.");
    t.note(8, "They do not recognize him.");
    t.note(
        9,
        "Joseph remembers his dreams and accuses them of spying out the land.",
    );
    t.note(10, "They deny spying and say they have come to buy food.");
    t.note(11, "They describe themselves as honest sons of one man.");
    t.note(12, "Joseph repeats the accusation.");
    t.note(13,"They say they are twelve brothers: one is gone and the youngest is still with their father.");
    t.note(14, "Joseph holds to his accusation.");
    w.egypt_requires_benjamin = true;
    t.note(
        15,
        "Joseph demands that they produce their youngest brother as the test of their account.",
    );
    t.note(
        16,
        "He initially proposes that one fetch the boy while the rest stay bound.",
    );
    w.captives.extend(travelers.iter().copied());
    t.note(17, "He holds them together in custody for three days.");
    t.note(
        18,
        "On the third day he offers a way for them to live, saying he fears God.",
    );
    t.note(
        19,
        "One brother will remain in custody while the others carry grain home.",
    );
    t.note(
        20,
        "They must bring their youngest brother back to verify their words, and they agree.",
    );
    t.note(
        21,
        "They recall ignoring Joseph's distress and regard their trouble as the consequence.",
    );
    t.note(
        22,
        "Reuben reminds them that he warned against harming Joseph.",
    );
    t.note(
        23,
        "An interpreter stands between them; they do not know Joseph understands.",
    );
    for id in &travelers {
        if *id != "Simeon" {
            w.captives.remove(id);
        }
    }
    w.move_to("Simeon", "Held in Egypt");
    t.note(
        24,
        "Joseph turns aside to weep, then returns and binds Simeon in their sight.",
    );
    let released: Vec<_> = travelers
        .into_iter()
        .filter(|id| !w.captives.contains(id))
        .collect();
    for id in &released {
        w.possessions(id, &["Egyptian grain", "road provisions"]);
    }
    w.grain_sack_refunds.extend(released.iter().copied());
    t.note(
        25,
        "Joseph orders grain, provisions, and each buyer's silver returned in his own sack.",
    );
    w.relocate(&released, "Road to Canaan");
    t.note(26, "They load the donkeys and depart.");
    t.note(27,"At a lodging place one finds his silver in the mouth of his sack while feeding his donkey.");
    t.note(
        28,
        "They tremble at the return of his money and ask what God has done to them.",
    );
    w.relocate(&released, "Canaan");
    t.note(
        29,
        "They reach their father Jacob in Canaan and report what happened.",
    );
    t.note(
        30,
        "They tell him the ruler accused them harshly of spying.",
    );
    t.note(31, "They repeat their claim to be honest men, not spies.");
    t.note(
        32,
        "They reported twelve brothers, one gone and the youngest at home.",
    );
    t.note(
        33,
        "They tell Jacob that one brother must remain while the others take food home.",
    );
    t.note(
        34,
        "The ruler will release their brother and let them trade if they bring the youngest.",
    );
    t.note(35,"When all the sacks are emptied, the household sees the restored bundles of silver and is afraid.");
    t.note(
        36,
        "Jacob says Joseph is gone, Simeon is gone, and now they want to take Benjamin.",
    );
    t.note(
        37,
        "Reuben offers the lives of his two sons as security if he fails to return Benjamin.",
    );
    t.note(38,"Jacob refuses, fearing the loss of his remaining son by Rachel would bring him to Sheol in sorrow.");
}
