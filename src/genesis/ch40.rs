use crate::{Trace, World};

const CUP: &str = "Pharaoh’s cupbearer";
const BAKER: &str = "Pharaoh’s baker";

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The Egyptian king's cupbearer and baker offend their lord.",
    );
    w.born(CUP, CUP, &[]);
    w.born(BAKER, BAKER, &[]);
    t.note(2, "Pharaoh is angry with the two officers.");
    let prison = w
        .person("Joseph")
        .unwrap()
        .place
        .expect("Joseph imprisoned in the previous chapter");
    for officer in [CUP, BAKER] {
        w.captives.insert(officer);
        w.move_to(officer, prison);
    }
    t.note(
        3,
        "They are confined in the prison under the captain of the guard, where Joseph is held.",
    );
    t.note(
        4,
        "The captain assigns the officers to Joseph's care there for many days.",
    );
    t.note(
        5,
        "One night each officer has a separate dream with its own meaning.",
    );
    t.note(6, "In the morning Joseph sees their distress.");
    t.note(7, "He asks the two prisoners why they look so downcast.");
    t.note(8,"They have no interpreter. Joseph says interpretations belong to God and asks them to tell him.");
    t.note(9, "The cupbearer describes a vine standing before him.");
    let branches = 3;
    t.note(
        10,
        format!("The vine's {branches} branches bud and blossom and produce ripe clusters."),
    );
    t.note(
        11,
        "He presses the grapes into Pharaoh's cup and gives it to Pharaoh.",
    );
    t.note(
        12,
        format!("Joseph interprets the {branches} branches as {branches} days."),
    );
    t.note(13,"Pharaoh will restore the cupbearer to his position, and he will again serve Pharaoh's cup.");
    w.cupbearer_recall_pending = true;
    t.note(
        14,
        "Joseph asks to be remembered before Pharaoh and brought out of confinement.",
    );
    t.note(15,"Joseph says he was taken from the Hebrews' land and has done nothing to deserve the dungeon.");
    let baskets = 3;
    t.note(16,format!("Hearing the favorable reading, the baker tells of {baskets} baskets of white bread on his head."));
    t.note(
        17,
        "The birds eat Pharaoh's baked food from the top basket.",
    );
    t.note(
        18,
        format!("Joseph interprets the {baskets} baskets as {baskets} days."),
    );
    t.note(
        19,
        "In that time Pharaoh will put the baker to death, and birds will feed on him.",
    );
    t.note(20,"On the third day, his birthday, Pharaoh gives a feast and calls both officers before his servants.");
    w.captives.remove(CUP);
    w.move_to(CUP, "Pharaoh’s court");
    w.cupbearer_restored = true;
    t.note(
        21,
        "Pharaoh restores the cupbearer, who again hands him the cup.",
    );
    w.captives.remove(BAKER);
    w.die(BAKER);
    t.note(
        22,
        "Pharaoh executes the baker, fulfilling Joseph's interpretation.",
    );
    t.note(
        23,
        "The restored cupbearer forgets Joseph; his request goes unmentioned.",
    );
}
