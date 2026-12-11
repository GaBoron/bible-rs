use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The workers make service garments and Aaron's holy clothing from the colored materials.",
    );

    t.note(
        2,
        "The ephod is made of gold and colored threads with fine linen.",
    );

    t.note(
        3,
        "The metal is beaten thin and cut into threads to weave into the cloth.",
    );

    t.note(4, "Shoulder straps join its two ends.");

    t.note(
        5,
        "A fastener band of the same materials is woven into one piece with it.",
    );

    t.note(
        6,
        "Onyx stones are set in gold and engraved with Israel's names like seals.",
    );

    t.note(
        7,
        "They are fastened on the ephod's shoulders as a memorial.",
    );

    t.note(
        8,
        "The breastpiece is worked in the same colors and fabric with gold.",
    );

    t.note(9, "It is doubled into a square one span each way.");

    t.note(10, "Ruby, topaz and beryl form its first row.");

    t.note(11, "Turquoise, sapphire and emerald form the second.");

    t.note(12, "Jacinth, agate and amethyst form the third.");

    t.note(
        13,
        "Chrysolite, onyx and jasper form the fourth; gold holds them.",
    );

    t.note(
        14,
        "Each of the twelve stones bears an engraved tribal name.",
    );

    t.note(
        15,
        "The workers braid the breastpiece chains from pure gold.",
    );

    t.note(
        16,
        "They make two settings and two rings, one ring at each end.",
    );

    t.note(17, "The chains pass through those rings.");

    t.note(
        18,
        "Their other ends fasten to the settings on the front of the shoulder straps.",
    );

    t.note(19, "Two other rings are fitted along the inside edge.");

    t.note(
        20,
        "They set the matching rings low on the ephod's straps above the woven band.",
    );

    t.note(
        21,
        "A blue cord binds the breastpiece to the ephod to hold it in place.",
    );

    t.note(22, "They make the robe entirely in woven blue.");

    t.note(23, "Its head opening is reinforced so it will not tear.");

    t.note(24, "Colored linen pomegranates go around the hem.");

    t.note(25, "Gold bells go between the pomegranates.");

    t.note(
        26,
        "The bells and pomegranates alternate around the hem of the service robe.",
    );

    t.note(
        27,
        "The workers weave fine linen tunics for Aaron and his sons.",
    );

    t.note(
        28,
        "They provide the fine linen turban, headbands and undergarments.",
    );

    t.note(29, "They embroider the colored linen sash.");

    t.note(
        30,
        "The sacred gold crown plate is engraved Holy to the LORD.",
    );

    t.note(31, "A blue cord fastens it above the turban.");
    w.exodus
        .sanctuary_components_made
        .insert("priestly garments");
    t.note(
        32,
        "The assembly of artisans completes the work prescribed through Moses.",
    );

    t.note(
        33,
        "They bring him the tent and its fittings, clasps, frames, bars, pillars and sockets.",
    );

    t.note(
        34,
        "They bring the coverings of skins and hides and the screening veil.",
    );

    t.note(35, "They bring the ark, poles and mercy seat.");

    t.note(36, "They bring the table with its vessels and bread.");

    t.note(
        37,
        "They bring the golden lampstand, lamps, vessels and oil.",
    );

    t.note(
        38,
        "They bring the incense altar, anointing oil, incense and entrance screen.",
    );

    t.note(
        39,
        "They bring the bronze altar with its fittings and the basin with its stand.",
    );

    t.note(
        40,
        "They bring the courtyard hangings, supports and all service equipment.",
    );

    t.note(
        41,
        "They bring the service garments for Aaron and his sons.",
    );

    t.note(42, "The work follows the commands given to Moses.");
    // Approval compares actual workmanship with earlier instructions, before erection.
    w.exodus.sanctuary_inspected = w.exodus.sanctuary_plan.as_ref().is_some_and(|plan| {
        plan.components
            .is_subset(&w.exodus.sanctuary_components_made)
            && plan.curtain_groups == w.exodus.made_curtain_groups
            && plan.lamp_count == w.exodus.made_lamp_count
            && plan.court_dimensions_cubits == w.exodus.made_court_dimensions_cubits
    });
    t.note(43, "Moses sees the completed work and blesses the people.");
}
