use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD gives Moses a new direction.");
    w.exodus.camp = Some("Pihahiroth");
    t.note(
        2,
        "Israel turns and camps by the sea, between Migdol and the sea opposite Baal Zephon.",
    );
    t.note(
        3,
        "Pharaoh will take their route as a sign that the wilderness has trapped them.",
    );
    t.note(
        4,
        "The LORD foretells the pursuit and says Egypt will know who he is.",
    );
    t.note(
        5,
        "Pharaoh and his servants regret releasing Israel from its service.",
    );
    t.note(6, "He readies his chariot and takes his army.");
    t.note(7, "With the army go six hundred chosen chariots, the other chariots of Egypt and their captains.");
    w.exodus.egyptian_pursuit = true;
    t.note(8, "Pharaoh pursues Israel, which had left boldly.");
    t.note(9, "The Egyptian army overtakes the camp beside Pihahiroth.");
    t.note(
        10,
        "Israel sees the army, is afraid, and cries out to the LORD.",
    );
    t.note(
        11,
        "The people ask Moses why he brought them into the wilderness to die.",
    );
    t.note(
        12,
        "They recall preferring servitude to death in the wilderness.",
    );
    t.note(
        13,
        "Moses tells them to stand firm and see the LORD's deliverance.",
    );
    t.note(14, "He says the LORD will fight for them.");
    t.note(15, "The LORD instructs the camp to move forward.");
    t.note(
        16,
        "Moses is to raise the rod and stretch his hand over the sea so Israel may cross.",
    );
    t.note(
        17,
        "Egypt will follow, and the LORD will be honored over Pharaoh and his army.",
    );
    t.note(
        18,
        "Egypt will know the LORD through what happens to the pursuing force.",
    );
    t.note(
        19,
        "The angel and pillar of cloud move from in front of Israel to its rear.",
    );
    t.note(20, "The pillar keeps the camps apart through the night.");
    t.note(
        21,
        "Moses stretches out his hand and the LORD opens dry ground through the sea.",
    );
    // The crossing changes the company's position. Verse 29 recalls this passage.
    w.exodus.crossed_sea = true;
    w.exodus.camp = None;
    t.note(22, "Israel walks between the waters on dry ground.");
    t.note(
        23,
        "The Egyptian horses, chariots and horsemen follow them into the sea.",
    );
    t.note(
        24,
        "At the morning watch the LORD throws the pursuing army into confusion.",
    );
    t.note(
        25,
        "Their chariots are impeded, and they recognize that the LORD fights for Israel.",
    );
    t.note(
        26,
        "The LORD tells Moses to stretch out his hand so the waters return.",
    );
    t.note(
        27,
        "The sea returns in the morning and overtakes the fleeing Egyptians.",
    );
    // The account describes the pursuing force; do not infer Pharaoh's personal fate.
    w.exodus.egyptian_pursuit = false;
    t.note(
        28,
        "The waters cover all of the pursuing force that entered.",
    );
    t.note(
        29,
        "The account contrasts Egypt's fate with Israel's earlier crossing of the dry ground.",
    );
    t.note(
        30,
        "Israel is safe from the pursuers and sees the aftermath on the shore.",
    );
    t.note(
        31,
        "Seeing what happened, Israel fears the LORD and trusts him and Moses.",
    );
}
