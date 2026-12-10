use crate::world::{Structure, TabletState};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The LORD speaks to Moses.");

    t.note(
        2,
        "The Tent of Meeting is to be raised on the first day of the first month.",
    );

    t.note(
        3,
        "The ark is to be placed inside and screened with the veil.",
    );

    t.note(4, "The table is to be arranged and the lampstand lit.");

    t.note(
        5,
        "The golden altar is to stand before the ark and the door screen is to be hung.",
    );

    t.note(6, "The bronze altar is to stand in front of the entrance.");

    t.note(
        7,
        "The basin with water belongs between the Tent and the altar.",
    );

    t.note(
        8,
        "The courtyard and gate screen are to enclose the sanctuary.",
    );

    t.note(
        9,
        "The anointing oil is to consecrate the Tent and all its contents.",
    );

    t.note(
        10,
        "The altar of burnt offering and its vessels are also to be sanctified.",
    );

    t.note(11, "The basin and its stand are to be anointed.");

    t.note(
        12,
        "Aaron and his sons are to be washed at the Tent entrance.",
    );

    t.note(
        13,
        "Aaron is to be vested, anointed and set apart for service.",
    );

    t.note(14, "His sons are to put on the tunics made for them.");

    t.note(
        15,
        "They are to be anointed for continuing priestly service.",
    );
    if w.exodus.sanctuary_inspected
        && w.exodus
            .sanctuary_components_made
            .contains("priestly garments")
    {
        w.exodus.priests_anointed = w.exodus.priests_designated.clone();
        w.exodus.sanctuary_consecrated = true;
    }
    t.note(16, "Moses puts the received commands into effect.");
    w.exodus.sanctuary_erection_date = Some((2, 1, 1));
    t.note(
        17,
        "The tabernacle is raised on day one of month one in year two.",
    );
    if w.exodus.sanctuary_inspected {
        w.build("Sinai camp", "Tabernacle of the Testimony", Structure::Tent);
        w.exodus.sanctuary_erected = true;
    }
    t.note(
        18,
        "Moses sets out the sockets, erects the frames and pillars and inserts the bars.",
    );

    t.note(
        19,
        "He spreads the tent and its outer coverings across the structure.",
    );
    if w.exodus.sanctuary_erected && w.exodus.testimony_tablets == TabletState::RenewedPairWithMoses
    {
        w.exodus.testimony_tablets = TabletState::InTheArk;
    }
    t.note(
        20,
        "He installs the testimony in the ark, with carrying poles and the mercy seat.",
    );

    t.note(21, "Moses brings in the ark and screens it with the veil.");

    t.note(
        22,
        "He places the table on the north side outside the veil.",
    );

    t.note(23, "He arranges the bread of the presence on the table.");

    t.note(
        24,
        "He places the lampstand opposite the table on the south side.",
    );
    w.exodus.sanctuary_lamps_lit = w.exodus.sanctuary_erected && w.exodus.made_lamp_count.is_some();
    t.note(25, "Moses lights the lamps before the LORD.");

    t.note(26, "He puts the golden altar before the veil.");

    t.note(27, "He burns the prescribed incense on it.");

    t.note(28, "He hangs the entrance screen.");

    t.note(
        29,
        "The bronze altar stands at the entrance where Moses makes burnt and grain offerings.",
    );

    t.note(
        30,
        "The basin is put between the Tent and the altar and filled with water.",
    );

    t.note(
        31,
        "Moses, Aaron and Aaron's sons wash their hands and feet there.",
    );

    t.note(
        32,
        "They wash whenever they enter the Tent or approach the altar.",
    );
    if w.exodus.sanctuary_erected {
        for &(part, place) in &[
            ("ark", "Most Holy Place"),
            ("table", "north of the Holy Place"),
            ("lampstand", "south of the Holy Place"),
            ("incense altar", "before the veil"),
            ("basin", "between Tent and bronze altar"),
            ("bronze altar", "Tent entrance"),
            ("courtyard", "around the Tent and altar"),
        ] {
            if w.exodus.sanctuary_components_made.contains(part) {
                w.exodus.sanctuary_placements.insert(part, place);
            }
        }
    }
    t.note(33, "Moses raises the court around the tent and altar, hangs the gate screen and finishes the work.");
    w.exodus.cloud_over_sanctuary = Some(true);
    t.note(
        34,
        "The cloud covers the Tent and the LORD's glory fills it.",
    );

    t.note(
        35,
        "Moses cannot enter while the cloud rests on it and glory fills it.",
    );
    // Verses 36–38 describe the rule for later journeys, not a departure on this day.
    t.note(
        36,
        "In Israel's subsequent journeys, the people go onward when the cloud lifts.",
    );

    t.note(37, "Until it lifts, they remain encamped.");

    t.note(
        38,
        "The cloud with fire by night remains visible to all Israel throughout their journeys.",
    );
}
