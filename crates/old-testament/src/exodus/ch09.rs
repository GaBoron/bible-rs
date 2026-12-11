use crate::world::Plague;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "The LORD sends Moses to demand that Pharaoh release the Hebrews to worship.",
    );
    t.note(
        2,
        "If Pharaoh refuses and keeps holding them, a judgment will follow.",
    );
    t.note(
        3,
        "A terrible disease will strike the livestock in Egypt's fields.",
    );
    t.note(
        4,
        "The LORD distinguishes Israel's livestock from Egypt's; Israel's will be spared.",
    );
    t.note(5, "The LORD sets tomorrow as the time.");
    w.exodus.plagues_seen.push(Plague::LivestockDisease);
    t.note(
        6,
        "On the appointed day Egypt's field stock dies, while Israel's survives.",
    );
    t.note(
        7,
        "Pharaoh checks and finds no Israelite livestock dead. He still refuses release.",
    );
    t.note(
        8,
        "The LORD tells Moses and Aaron to show Pharaoh a sign using furnace ashes.",
    );
    t.note(
        9,
        "The sign will bring boils on people and animals in Egypt.",
    );
    w.exodus.plagues_seen.push(Plague::Boils);
    t.note(10, "The sign comes to pass before Pharaoh.");
    t.note(
        11,
        "Even the magicians suffer boils and cannot stand before Moses.",
    );
    t.note(
        12,
        "The LORD hardens Pharaoh's heart and he does not listen.",
    );
    t.note(
        13,
        "Moses must return early to Pharaoh with the same demand to free the people.",
    );
    t.note(14,"The LORD warns that Pharaoh and his household will feel the plagues and learn that no one is like him.");
    t.note(
        15,
        "He says that had he already struck them fully they could have been cut off.",
    );
    t.note(
        16,
        "Pharaoh has been left standing so that the LORD's power and name will be known.",
    );
    t.note(
        17,
        "Still Pharaoh exalts himself against the people and will not release them.",
    );
    t.note(18, "Unprecedented hail is announced for the following day.");
    t.note(
        19,
        "Those in the fields are warned to bring people and animals into shelter.",
    );
    t.note(
        20,
        "Some of Pharaoh's servants heed the warning and bring their people and livestock inside.",
    );
    t.note(21, "Others ignore it and leave them in the fields.");
    t.note(
        22,
        "The LORD commands the sign of hail over Egypt's fields.",
    );
    w.exodus.plagues_seen.push(Plague::Hail);
    t.note(23, "Thunder, lightning, and hail come down on Egypt.");
    t.note(
        24,
        "The storm is more severe than any the land has known as a nation.",
    );
    t.note(25,"It strikes what remains exposed in the fields, including people, animals, plants, and trees.");
    t.note(26, "There is no hail in Goshen, where the Israelites live.");
    t.note(
        27,
        "Pharaoh calls Moses and Aaron and admits this time that the LORD is righteous.",
    );
    t.note(
        28,
        "He asks them to pray for the storm to stop and offers release.",
    );
    t.note(29,"Moses says he will pray outside the city so Pharaoh may know the earth belongs to the LORD.");
    t.note(30, "He says Pharaoh and his servants do not yet fear God.");
    w.exodus.struck_crops.extend(["flax", "barley"]);
    t.note(
        31,
        "The flax is in flower and the barley ripe, so both are struck.",
    );
    w.exodus.surviving_crops.extend(["wheat", "spelt"]);
    t.note(
        32,
        "The late wheat and spelt survive because they have not grown up yet.",
    );
    t.note(
        33,
        "Moses leaves the city and prays; the thunder, hail, and rain stop.",
    );
    t.note(
        34,
        "Pharaoh and his servants harden themselves again after the respite.",
    );
    t.note(35, "Pharaoh does not let Israel go, as the LORD had said.");
}
