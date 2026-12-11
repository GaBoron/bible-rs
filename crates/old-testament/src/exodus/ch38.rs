use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The builders make the square acacia burnt-offering altar, five cubits a side and three high.");

    t.note(
        2,
        "The four integral horns and the altar are overlaid in bronze.",
    );

    t.note(
        3,
        "They make the offering implements and ash vessels in bronze.",
    );

    t.note(
        4,
        "They fit a grating below the ledge, halfway up the altar.",
    );

    t.note(
        5,
        "They cast four bronze rings at the grating's corners for the carrying poles.",
    );

    t.note(6, "They overlay acacia poles in bronze.");
    w.exodus.sanctuary_components_made.insert("bronze altar");
    t.note(
        7,
        "The poles pass through the rings, and the altar is hollow and built of planks.",
    );
    w.exodus.sanctuary_components_made.insert("basin");
    t.note(8, "They make the bronze basin and stand from the mirrors of the women serving at the entrance.");

    t.note(
        9,
        "The south court has one hundred cubits of linen hangings.",
    );

    t.note(
        10,
        "Twenty pillars in bronze sockets carry the hangings on silver hooks and bands.",
    );

    t.note(
        11,
        "The north side matches the south, including its twenty pillars.",
    );

    t.note(12, "The west has fifty cubits of hangings on ten pillars.");

    t.note(13, "The east also measures fifty cubits.");

    t.note(14, "One gate flank has fifteen cubits on three pillars.");

    t.note(15, "The other flank has the same dimensions and support.");

    t.note(16, "The court hangings are fine twisted linen.");

    t.note(
        17,
        "Its supports have bronze sockets and silver fittings and caps.",
    );

    t.note(
        18,
        "The gate screen is embroidered, twenty cubits long and five cubits high.",
    );

    t.note(
        19,
        "Four pillars in bronze sockets carry it with silver fittings.",
    );
    w.exodus.sanctuary_components_made.insert("courtyard");
    w.exodus.made_court_dimensions_cubits = Some((100, 50, 5));
    t.note(20, "The tabernacle and courtyard pegs are bronze.");
    w.exodus.sanctuary_accountant = Some("Ithamar");
    t.note(
        21,
        "Ithamar son of Aaron oversees the account of materials for the Levites at Moses' command.",
    );

    t.note(
        22,
        "Bezalel of Judah oversees the work prescribed to Moses.",
    );

    t.note(
        23,
        "Oholiab of Dan works with him as engraver, craftsman and embroiderer.",
    );
    w.exodus.sanctuary_metal_account.insert("gold", (29, 730));
    t.note(
        24,
        "Gold used totals twenty-nine talents and seven hundred thirty shekels.",
    );
    w.exodus
        .sanctuary_metal_account
        .insert("silver", (100, 1775));
    t.note(25, "Census silver totals one hundred talents and one thousand seven hundred seventy-five shekels.");
    // Keep the stated count and compute its total at the earlier prescribed rate.
    w.exodus.sanctuary_census_count = Some(603_550);
    w.exodus.census_silver_gerahs = w
        .exodus
        .census_offering_gerahs
        .map(|rate| 603_550 * u64::from(rate));
    t.note(
        26,
        "The account counts 603,550 men at the half-shekel rate for those twenty and older.",
    );

    t.note(
        27,
        "One hundred talents of silver cast one hundred sockets, one talent each.",
    );

    t.note(
        28,
        "The remaining silver goes toward the pillar hooks, caps and bands.",
    );
    w.exodus
        .sanctuary_metal_account
        .insert("bronze", (70, 2400));
    t.note(
        29,
        "Bronze contributed totals seventy talents and two thousand four hundred shekels.",
    );

    t.note(
        30,
        "This supplies entrance sockets and the bronze altar, grating and implements.",
    );

    t.note(
        31,
        "It also supplies court and gate sockets and the various pegs.",
    );
}
