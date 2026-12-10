use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The ordination requires a young bull and two sound rams.",
    );

    t.note(
        2,
        "Prepare unleavened fine-flour bread, oiled cakes and wafers.",
    );

    t.note(3, "Bring the bread in one basket alongside the livestock.");

    t.note(
        4,
        "Bring Aaron and his sons to the entrance and wash them there.",
    );

    t.note(
        5,
        "Dress Aaron in the tunic, robe, ephod, breastpiece and woven band.",
    );

    t.note(6, "Place the turban and sacred crown on his head.");

    t.note(7, "Anoint Aaron with the sacred oil.");

    t.note(8, "Bring his sons and give them tunics.");

    t.note(
        9,
        "Fasten belts and headwear; the priestly service belongs to this household by ordinance.",
    );

    t.note(
        10,
        "Aaron and his sons lay their hands on the bull at the Tent.",
    );

    t.note(11, "The bull is offered before the LORD at its entrance.");

    t.note(
        12,
        "Apply its blood to the altar and pour the remainder at its base.",
    );

    t.note(13, "Offer the designated fat and parts at the altar.");

    t.note(
        14,
        "Burn the remaining material outside the camp; this is a sin offering.",
    );

    t.note(15, "Aaron and his sons lay their hands on the first ram.");

    t.note(16, "Its blood goes round the altar.");

    t.note(17, "The pieces and washed parts are prepared together.");

    t.note(18, "The whole first ram is a burnt offering.");

    t.note(
        19,
        "Aaron and his sons likewise lay their hands on the other ram.",
    );

    t.note(
        20,
        "Its blood marks their right ears, hands and feet as well as the altar.",
    );

    t.note(
        21,
        "The altar blood and oil signify consecration of the priests and their garments.",
    );

    t.note(
        22,
        "Select the designated portions from the ordination ram.",
    );

    t.note(
        23,
        "Take one loaf, one oiled cake and one wafer from the basket.",
    );

    t.note(24, "Aaron and his sons present these as an offering.");

    t.note(25, "They are burned on the altar with the burnt offering.");

    t.note(
        26,
        "Moses is assigned the presented breast of the consecration ram.",
    );

    t.note(
        27,
        "The breast and thigh are set apart from the consecration offering.",
    );

    t.note(
        28,
        "These cuts are the priests' allotted portion from Israel's peace offerings.",
    );

    t.note(
        29,
        "Aaron's garments pass to his successors for their ordination.",
    );

    t.note(
        30,
        "The successor wears them for seven days in his service.",
    );

    t.note(31, "The ordination portion is prepared in a holy place.");

    t.note(
        32,
        "Aaron and his sons eat it with the bread at the Tent entrance.",
    );

    t.note(
        33,
        "They eat the consecrated food; an outsider may not share it.",
    );

    t.note(
        34,
        "Any portion remaining by morning is burned rather than eaten.",
    );
    // A prescribed duration is not the performance of an ordination on Sinai.
    w.exodus.consecration_days_prescribed = Some(7);
    t.note(35, "The consecration extends over seven days.");

    t.note(
        36,
        "A daily sin offering is prescribed, and the altar is cleansed and anointed.",
    );

    t.note(
        37,
        "The altar is consecrated over those seven days and is to be most holy.",
    );
    w.exodus.daily_lamb_offerings_prescribed = Some(2);
    t.note(
        38,
        "The continuing offering is two yearling lambs each day.",
    );

    t.note(39, "One is prescribed for morning and one for evening.");

    t.note(
        40,
        "The morning portion is accompanied by measured flour, oil and wine.",
    );

    t.note(41, "The evening portion follows the same arrangement.");

    t.note(
        42,
        "The continuing offering is at the Tent entrance, where the LORD will meet Moses.",
    );

    t.note(
        43,
        "The LORD promises to meet Israel there and sanctify the place by his glory.",
    );

    t.note(
        44,
        "He will sanctify the Tent, altar and Aaron's household for priestly service.",
    );

    t.note(45, "He promises to dwell among Israel and be their God.");

    t.note(
        46,
        "The purpose of bringing them from Egypt is again linked to dwelling among them.",
    );
}
