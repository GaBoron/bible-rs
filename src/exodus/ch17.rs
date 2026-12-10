use super::ch04::STAFF;
use crate::world::Structure;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let previous = w.exodus.camp.replace("Rephidim").unwrap_or("the last camp");
    w.exodus.wilderness_water_drinkable = Some(false);
    t.note(1, format!("The congregation leaves {previous} in stages and camps without drinking water at Rephidim."));
    t.note(
        2,
        "The people demand water; Moses asks why they quarrel with him and test the LORD.",
    );
    t.note(
        3,
        "Israel fears that people and animals will die of thirst.",
    );
    t.note(
        4,
        "Moses appeals to the LORD, fearing that the people will stone him.",
    );
    t.note(
        5,
        "The LORD sends Moses with the elders and the same rod used at the Nile.",
    );
    if w.person("Moses")
        .is_some_and(|moses| moses.assets.contains(STAFF))
    {
        w.exodus.wilderness_water_drinkable = Some(true);
        t.note(6, "At Horeb, Moses uses the inherited rod before the elders, and the people receive water from the rock.");
    } else {
        t.note(
            6,
            "The commanded sign awaits the rod from the earlier Nile episode.",
        );
    }
    t.note(
        7,
        "Moses calls the place Massah and Meribah because Israel tested the LORD and quarreled.",
    );
    t.note(8, "Amalek attacks Israel at Rephidim.");
    t.note(
        9,
        "Moses tasks Joshua with choosing men and plans to stand on the hill with God's rod.",
    );
    w.record("Joshua", "Joshua");
    w.record("Hur", "Hur");
    w.relocate(&["Joshua"], "Rephidim");
    t.note(
        10,
        "Joshua meets Amalek while Moses, Aaron and Hur go to the hill.",
    );
    t.note(
        11,
        "The initiative shifts depending on whether Moses' hands are raised.",
    );
    t.note(
        12,
        "Aaron and Hur steady Moses' tired hands while he sits on a stone, until sunset.",
    );
    w.exodus.amalek_defeated_at_rephidim = true;
    t.note(13, "Joshua overcomes Amalek and his people.");
    t.note(
        14,
        "The LORD instructs Moses to record the memorial and recite it to Joshua.",
    );
    w.build("Rephidim", "The LORD our Banner", Structure::Altar);
    t.note(
        15,
        "Moses builds an altar and names it The LORD our Banner.",
    );
    t.note(
        16,
        "Moses describes the LORD's ongoing opposition to Amalek across generations.",
    );
}
