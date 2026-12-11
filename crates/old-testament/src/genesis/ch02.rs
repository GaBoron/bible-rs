use crate::{Trace, Tree, World};

pub fn run(world: &mut World, trace: &mut Trace) {
    assert_eq!(world.creation.completed_days, 6);
    trace.note(1, "The heavens and earth and all their hosts are complete.");
    world.creation.seventh_day_rest = true;
    trace.note(2, "God finishes the work and rests on the seventh day.");
    trace.note(
        3,
        "God blesses the seventh day and sets it apart because he rested.",
    );
    // 2:4 begins a recounted scene; it does not clear the creation recorded in chapter 1.
    trace.note(
        4,
        "The account turns to the generations of heaven and earth when the LORD God made them.",
    );
    trace.note(
        5,
        "No field plants have sprung up: there is no rain, and no one to work the soil.",
    );
    trace.note(6, "Mist rises from the earth and waters the ground.");
    world.born("Adam", "Adam", &[]);
    trace.note(7, "The LORD God forms a man from dust and breathes life into his nostrils; the man becomes a living being.");

    trace.note(
        8,
        "The LORD God plants a garden eastward in Eden and places the man there.",
    );
    world.eden.planted = true;
    world.move_to("Adam", "Eden");
    trace.note(9, "The ground grows beautiful trees good for food, including the tree of life at the center and the tree of knowledge of good and evil.");

    // 2:10–14 change the geography, not the order of the scenes.
    world
        .eden
        .rivers
        .extend(["Pishon", "Gihon", "Hiddekel", "Euphrates"]);
    let rivers = &world.eden.rivers;
    trace.note(
        10,
        format!(
            "One river waters Eden and divides into {} branches.",
            rivers.len()
        ),
    );
    trace.note(
        11,
        format!("{} winds through Havilah, where there is gold.", rivers[0]),
    );
    trace.note(12, "Havilah has good gold, bdellium, and onyx.");
    trace.note(13, format!("{} flows through Cush.", rivers[1]));
    trace.note(
        14,
        format!(
            "{} flows east of Assyria; the fourth is {}.",
            rivers[2], rivers[3]
        ),
    );
    world.eden.gardener = Some("Adam");
    trace.note(
        15,
        "The man's work in Eden is to cultivate and keep the garden.",
    );

    // 2:16–17 grants permission before naming its exception.
    world.eden.prohibition_given = true;
    assert!(world.eden.allows(Tree::OrdinaryFruit) && !world.eden.allows(Tree::Knowledge));
    trace.note(
        16,
        "The LORD God gives the man permission to eat freely from the trees.",
    );
    trace.note(17, "Exception: do not eat from the tree of knowledge of good and evil; on eating from it you will surely die.");
    trace.note(18, "The LORD God says that the man should not be alone and promises a companion corresponding to him.");
    trace.note(19, "The LORD God forms the field animals and birds from the ground and brings them to the man, whose names for them stand.");
    trace.note(20, "The man names livestock, birds, and wild animals, but among them finds no corresponding companion.");
    trace.note(
        21,
        "The LORD God makes the man sleep deeply, takes a rib, then closes the flesh.",
    );
    world.born("Eve", "Woman", &[]);
    world.move_to("Eve", "Eden");
    world.marry("Adam", "Eve");
    trace.note(
        22,
        "The LORD God makes a woman from the rib and brings her to the man.",
    );
    trace.note(
        23,
        "The man calls her woman: bone of his bones and flesh of his flesh, taken from man.",
    );
    trace.note(
        24,
        "This is why a man leaves his parents, joins his wife, and the two become one flesh.",
    );
    trace.note(25, "Both are naked, and neither is ashamed.");
}
