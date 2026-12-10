use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    w.exodus.priests_designated = w.exodus.lamp_caretakers.clone();
    t.note(
        1,
        "Aaron and his sons Nadab, Abihu, Eleazar and Ithamar are designated for priestly service.",
    );

    t.note(
        2,
        "Holy garments for Aaron mark the dignity and beauty of his office.",
    );

    t.note(
        3,
        "Skilled workers are called to make the garments for his consecration.",
    );
    w.exodus
        .sanctuary_plan
        .as_mut()
        .unwrap()
        .components
        .insert("priestly garments");
    t.note(
        4,
        "The set includes breastpiece, ephod, robe, tunic, turban and sash.",
    );

    t.note(
        5,
        "Gold and threads of blue, purple, red and fine linen are used.",
    );

    t.note(6, "Work the ephod in those materials with skill.");

    t.note(7, "Join its two ends with shoulder straps.");

    t.note(
        8,
        "Make the band in one piece with the ephod, of matching material.",
    );

    t.note(9, "Engrave the names of Israel's sons on two onyx stones.");
    w.exodus.ephod_memorial_group_sizes = Some((6, 6));
    t.note(10, "Put six names on each, in birth order.");

    t.note(11, "Engrave them like seals and mount them in gold.");

    t.note(12, "Aaron wears the stones on his shoulders as a memorial.");

    t.note(13, "Provide settings of gold.");

    t.note(
        14,
        "Braid two pure gold chains and fasten them to the settings.",
    );

    t.note(
        15,
        "Work the breastpiece of judgment in the same colors and materials as the ephod.",
    );

    t.note(16, "Fold it into a square one span each way.");

    t.note(17, "Set ruby, topaz and beryl in its first row.");

    t.note(18, "The next row is turquoise, sapphire and emerald.");

    t.note(19, "The third row is jacinth, agate and amethyst.");

    t.note(
        20,
        "The last is chrysolite, onyx and jasper, all set in gold.",
    );

    t.note(
        21,
        "The twelve stones are engraved for the twelve tribes of Israel.",
    );

    t.note(22, "Braid its chains from pure gold.");

    t.note(23, "Put two gold rings at the breastpiece's ends.");

    t.note(24, "Fasten the braided chains through its rings.");

    t.note(
        25,
        "Fasten the other ends to gold settings on the ephod's shoulders.",
    );

    t.note(
        26,
        "Put two more gold rings on the inner edge of the breastpiece.",
    );

    t.note(
        27,
        "Put matching rings on the lower part of the shoulder straps, above the band.",
    );

    t.note(
        28,
        "A blue cord binds the rings so the breastpiece stays in place.",
    );

    t.note(
        29,
        "Aaron carries Israel's names over his heart as a memorial in the holy place.",
    );

    t.note(30, "The Urim and Thummim are to lie in the breastpiece over his heart when he goes before the LORD.");

    t.note(31, "Make the ephod's robe all in blue.");

    t.note(
        32,
        "Reinforce its head opening with woven binding so it will not tear.",
    );

    t.note(
        33,
        "Work colored pomegranates around the hem with gold bells between them.",
    );

    t.note(34, "Bells and pomegranates alternate around the hem.");

    t.note(
        35,
        "The sound is heard as Aaron enters and leaves the holy place.",
    );

    t.note(36, "Engrave a gold plate with Holy to the LORD.");

    t.note(37, "Fasten it in front with blue cord.");

    t.note(
        38,
        "On Aaron's forehead it signifies his responsibility for the holy gifts.",
    );

    t.note(
        39,
        "Weave a fine linen tunic and turban and embroider the sash.",
    );

    t.note(40, "Provide tunics, sashes and headbands for Aaron's sons.");

    t.note(
        41,
        "The garments are for their future anointing and consecration.",
    );

    t.note(42, "Linen undergarments cover from waist to thighs.");

    t.note(
        43,
        "They are worn when entering the Tent or serving at its altar.",
    );
}
