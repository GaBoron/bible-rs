use crate::{Trace, World};

const CUP: &str = "Joseph’s silver cup";

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Joseph orders the steward to fill the sacks with food and put each man's money back.",
    );
    w.possessions("Benjamin", &[CUP]); // Concealed among his effects; not a theft by Benjamin.
    t.note(
        2,
        "He orders his silver cup placed in the youngest brother's sack with the grain money.",
    );
    t.note(3, "At daylight the men leave with their donkeys.");
    t.note(
        4,
        "Joseph sends the steward after them as soon as they are outside the city.",
    );
    t.note(
        5,
        "He orders him to accuse them concerning his master's drinking cup.",
    );
    t.note(6, "The steward catches them and delivers the charge.");
    t.note(7, "They deny doing what he alleges.");
    t.note(
        8,
        "They say they returned the silver from Canaan, so would not steal silver or gold.",
    );
    t.note(
        9,
        "They propose death for the one found with the cup and servitude for the others.",
    );
    t.note(
        10,
        "The steward narrows the terms: only the one with the cup will be held.",
    );
    t.note(11, "They unload and open their sacks.");
    let discovered = w
        .children_of("Jacob")
        .find(|id| w.person(id).unwrap().assets.contains(CUP))
        .unwrap();
    w.person_mut(discovered).assets.remove(CUP);
    t.note(12,format!("After searching from oldest to youngest, the steward finds the cup in {discovered}'s sack."));
    t.note(
        13,
        "They tear their clothes, reload the donkeys, and return to the city.",
    );
    t.note(
        14,
        "Judah and his brothers fall before Joseph at his house.",
    );
    t.note(
        15,
        "Joseph confronts them with what he says he has discovered.",
    );
    t.note(
        16,
        "Judah says they cannot clear themselves and offers service from them all.",
    );
    w.captives.insert(discovered);
    t.note(
        17,
        "Joseph refuses to hold them all and says only the one found with the cup must stay.",
    );
    t.note(
        18,
        "Judah asks to speak without provoking the wrath of someone with Pharaoh's authority.",
    );
    t.note(
        19,
        "He recalls the ruler asking about their father and other brothers.",
    );
    t.note(
        20,
        "They told him of the old father, the loved youngest son, and the brother believed dead.",
    );
    t.note(
        21,
        "The ruler ordered them to bring the youngest for him to see.",
    );
    t.note(
        22,
        "They told him that separating father and son would kill their father.",
    );
    t.note(
        23,
        "But without their youngest brother they were forbidden to return.",
    );
    t.note(24, "They told their father the ruler's words at home.");
    t.note(25, "Their father ordered them to return and buy more food.");
    t.note(
        26,
        "They insisted they could go only with their youngest brother.",
    );
    t.note(
        27,
        "Judah quotes their father remembering his wife's two sons.",
    );
    t.note(
        28,
        "Their father believed one was torn to pieces and has never seen him since.",
    );
    t.note(
        29,
        "Their father says another loss would take him to Sheol in sorrow.",
    );
    t.note(
        30,
        "Judah tells Joseph that their father's life is bound up in the boy's.",
    );
    t.note(
        31,
        "Seeing the boy missing would bring their father to his grave in grief.",
    );
    let guarantor = w
        .benjamin_guarantor
        .expect("the surety given in Genesis 43");
    t.note(
        32,
        format!("{guarantor} recalls his lifelong pledge to his father to bring Benjamin home."),
    );
    // An offer to substitute is not an accepted transfer of custody.
    t.note(
        33,
        format!("{guarantor} offers to remain in {discovered}'s stead, so the boy can go home."),
    );
    t.note(34,"Judah asks how he could bear to return without Benjamin and see what grief would do to their father.");
}
