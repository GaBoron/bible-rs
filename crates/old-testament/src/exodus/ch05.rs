use super::ch04::NEW_KING;
use crate::world::BrickPolicy;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let spokesman = w.exodus.spokesman.expect("spokesman appointed at Horeb");
    w.born(NEW_KING, "Pharaoh", &[]);
    w.exodus.ruler = Some(NEW_KING);
    w.relocate(&["Moses", spokesman], "Pharaoh’s court (Exodus)");
    t.note(1,format!("Moses and {spokesman} tell Pharaoh that the LORD commands release so Israel can hold a wilderness feast."));
    w.exodus.release_granted = false;
    t.note(
        2,
        "Pharaoh says he does not recognize the LORD and will not let Israel go.",
    );
    t.note(3,"They ask for a three-day journey into the wilderness to sacrifice to the God of the Hebrews.");
    t.note(4,"Pharaoh accuses them of drawing the people from their work and orders them back to their burdens.");
    t.note(
        5,
        "He complains that a numerous people is being made to rest.",
    );
    t.note(
        6,
        "That day he issues a new order to the taskmasters and officers.",
    );
    w.exodus.brick_policy = Some(BrickPolicy {
        state_supplies_straw: false,
        existing_quota_retained: true,
    });
    t.note(
        7,
        "From now on the workers must gather their own straw rather than receive it.",
    );
    t.note(8,"The previous brick quota still stands. Pharaoh blames supposed idleness and their desire to sacrifice.");
    t.note(
        9,
        "He orders harder work so they will not heed words he calls false.",
    );
    t.note(
        10,
        "The officials relay the refusal of straw in Pharaoh's name.",
    );
    t.note(
        11,
        "The workers are to find straw wherever possible and still meet the quota.",
    );
    let policy = w.exodus.brick_policy.unwrap();
    if !policy.state_supplies_straw {
        t.note(
            12,
            "The people scatter through Egypt to gather stubble for straw.",
        );
    }
    if policy.existing_quota_retained {
        t.note(
            13,
            "The taskmasters urge them to deliver the daily quota as when straw was supplied.",
        );
    }
    t.note(
        14,
        "Israelite officers are beaten over the missing quotas for two days.",
    );
    t.note(
        15,
        "The officers appeal to Pharaoh against their treatment.",
    );
    t.note(
        16,
        "They explain that the lack of straw is not the workers' fault.",
    );
    t.note(
        17,
        "Pharaoh repeats his accusation of idleness and ridicules their request to sacrifice.",
    );
    t.note(
        18,
        "He repeats his order: no straw and the same number of bricks.",
    );
    t.note(
        19,
        "The officers see their trouble when the quota remains untouched.",
    );
    t.note(20, "They encounter Moses and Aaron as they leave Pharaoh.");
    t.note(
        21,
        "They blame the two men for making them hated by Pharaoh and his servants.",
    );
    t.note(
        22,
        "Moses asks the LORD why he sent him and why the people are suffering instead.",
    );
    t.note(
        23,
        "He says speaking in God's name has brought increased trouble without release.",
    );
}
