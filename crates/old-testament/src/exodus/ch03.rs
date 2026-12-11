use super::ch02::MIDIAN_PRIEST;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    // Keep the same Midian household as the narrative switches from Reuel to Jethro.
    let former = w.person(MIDIAN_PRIEST).expect("the Midian household").name;
    w.move_to("Moses", "Horeb");
    t.note(1,format!("Moses takes his father-in-law's flock beyond the wilderness to Horeb. The priest here is called Jethro; the previous scene called the host {former}."));
    t.note(
        2,
        "The LORD's angel appears in a flame within a bush that burns without being consumed.",
    );
    t.note(3, "Moses turns aside to see why the bush does not burn up.");
    t.note(4, "God calls Moses twice from the bush, and Moses answers.");
    t.note(
        5,
        "God tells him not to approach and to remove his sandals because the ground is holy.",
    );
    t.note(
        6,
        "God identifies himself with Abraham, Isaac, and Jacob. Moses covers his face in fear.",
    );
    t.note(7,"The LORD says he has seen his people's suffering in Egypt and heard their cries under the overseers.");
    t.note(8,"He has come to deliver them to a broad land flowing with milk and honey, among the peoples of Canaan.");
    t.note(
        9,
        "The cry of Israel has reached God and he has seen their oppression.",
    );
    w.exodus.moses_commissioned = w.exodus.forced_labor && w.exodus.covenant_remembered;
    t.note(
        10,
        "God commissions Moses to go to Pharaoh and lead Israel out of Egypt.",
    );
    t.note(
        11,
        "Moses asks who he is to go to Pharaoh and lead a people out.",
    );
    t.note(12,"God promises to be with him and names a sign: they will worship on this mountain after leaving Egypt.");
    t.note(
        13,
        "Moses asks what name he should give if Israel asks who sent him.",
    );
    t.note(
        14,
        "God answers I AM WHO I AM and tells Moses to say I AM sent him.",
    );
    t.note(
        15,
        "The LORD, God of Abraham, Isaac, and Jacob, is the name to remember across generations.",
    );
    t.note(16,"Moses is to assemble Israel's elders and tell them that the God of their ancestors has seen their suffering.");
    t.note(17,"He is to promise release from Egypt to the land of the Canaanites and their neighbors, rich in milk and honey.");
    t.note(18,"The elders will listen. Together they are to ask the king for a three-day journey to sacrifice in the wilderness.");
    t.note(19, "God says the king will not readily give permission.");
    t.note(
        20,
        "God will bring wonders against Egypt; afterward the king will let them go.",
    );
    t.note(
        21,
        "Israel will find favor with the Egyptians and will not depart empty-handed.",
    );
    t.note(22,"They are to ask neighbors for silver, gold, and clothing to put on their children before departure.");
}
