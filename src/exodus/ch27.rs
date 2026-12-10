use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let plan = w.exodus.sanctuary_plan.as_mut().unwrap();
    plan.components.extend(["bronze altar", "courtyard"]);
    t.note(
        1,
        "Make a square acacia altar, five cubits each side and three high.",
    );

    t.note(
        2,
        "Form its horns at the four corners and overlay the altar with bronze.",
    );

    t.note(3, "Make bronze utensils for the ashes, offerings and fire.");

    t.note(4, "Make a bronze grating with four rings.");

    t.note(5, "Fit it below the ledge, halfway up the altar.");

    t.note(6, "Use bronze-covered acacia poles.");

    t.note(
        7,
        "Place the poles through the rings so the altar can be carried.",
    );

    t.note(
        8,
        "The altar is hollow and made of planks as shown to Moses.",
    );

    t.note(
        9,
        "Fine linen hangings run a hundred cubits along the south court.",
    );

    t.note(
        10,
        "They hang by silver hooks and bands on twenty pillars on bronze sockets.",
    );

    t.note(
        11,
        "The north side has the same length, pillar count and materials.",
    );

    t.note(
        12,
        "The fifty cubits of the west use ten pillars and sockets.",
    );

    t.note(13, "The east side likewise spans fifty cubits.");

    t.note(
        14,
        "One side of the gate has fifteen cubits on three pillars.",
    );

    t.note(15, "The other side mirrors it.");

    t.note(
        16,
        "The entrance screen is embroidered and spans twenty cubits on four pillars.",
    );

    t.note(
        17,
        "The court pillars have silver bands and hooks, with bronze sockets.",
    );
    plan.court_dimensions_cubits = Some((100, 50, 5));
    t.note(
        18,
        "The courtyard is a hundred cubits long, fifty wide and five high.",
    );

    t.note(
        19,
        "Its pins and the tabernacle service implements are bronze.",
    );

    t.note(
        20,
        "Israel is to supply clear pressed olive oil for continual light.",
    );
    w.exodus
        .lamp_caretakers
        .extend(["Aaron", "Nadab", "Abihu", "Eleazar", "Ithamar"]);
    t.note(21, "Aaron and his sons are charged with tending the light from evening to morning outside the veil.");
}
