use super::ch02::{MOSES_FATHER, MOSES_MOTHER};
use crate::{Trace, World};

fn line(w: &mut World, parent: &'static str, children: &[(&'static str, &'static str)]) -> String {
    for &(id, name) in children {
        w.parentage(parent, id, name);
    }
    children
        .iter()
        .map(|&(_, name)| name)
        .collect::<Vec<_>>()
        .join(", ")
}

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1,"The LORD answers Moses that a strong hand will make Pharaoh release and drive out the people.");
    t.note(2, "God identifies himself to Moses as the LORD.");
    t.note(3,"He recalls appearing to Abraham, Isaac, and Jacob as God Almighty and contrasts the name now disclosed.");
    t.note(4,"He established with them a covenant to give them Canaan, where they had dwelt as foreigners.");
    t.note(
        5,
        "He has heard the Israelites' groaning in slavery and remembers the covenant.",
    );
    t.note(
        6,
        "Moses is to announce release from Egypt's burdens and redemption through great judgments.",
    );
    t.note(
        7,
        "The LORD will take them as his people, and they will know who brought them out.",
    );
    t.note(
        8,
        "He will bring them into the land sworn to Abraham, Isaac, and Jacob and give it to them.",
    );
    w.exodus.israel_receptive = !w.exodus.forced_labor;
    t.note(
        9,
        "Moses tells Israel, but anguish and cruel slavery keep them from listening.",
    );
    t.note(10, "The LORD speaks again to Moses.");
    t.note(
        11,
        "He sends him to tell Pharaoh to release the Israelites.",
    );
    t.note(12,"Moses asks how Pharaoh will listen if Israel itself has not listened and his speech is inadequate.");
    t.note(
        13,
        "God commissions Moses and Aaron to bring Israel out of Egypt.",
    );
    // Reuben, Simeon, and Levi's lines are inherited from Genesis 46, not inserted twice.
    t.note(
        14,
        "Reuben's household is named again: Hanoch, Pallu, Hezron, and Carmi.",
    );
    t.note(15,"Simeon's lines are Jemuel, Jamin, Ohad, Jachin, Zohar, and Shaul, son of a Canaanite woman.");
    w.person_mut("Levi").lifespan = Some(137);
    t.note(16,"Levi's sons are Gershon, Kohath, and Merari. Levi's lifespan is a hundred and thirty-seven years.");
    t.note(
        17,
        format!(
            "Gershon's sons are {}.",
            line(
                w,
                "Gershon",
                &[("Libni", "Libni"), ("Shimei (Gershon)", "Shimei")]
            )
        ),
    );
    t.note(
        18,
        format!(
            "Kohath's sons are {}. Kohath lives a hundred and thirty-three years.",
            line(
                w,
                "Kohath",
                &[
                    (MOSES_FATHER, "Amram"),
                    ("Izhar", "Izhar"),
                    ("Hebron (Kohath)", "Hebron"),
                    ("Uzziel", "Uzziel")
                ]
            )
        ),
    );
    w.person_mut("Kohath").lifespan = Some(133);
    t.note(
        19,
        format!(
            "Merari's sons are {}. These are the Levite houses.",
            line(w, "Merari", &[("Mahli", "Mahli"), ("Mushi", "Mushi")])
        ),
    );
    // The genealogy supplies names for the parents already in the story; adoption stays distinct.
    w.rename(MOSES_FATHER, "Amram");
    w.rename(MOSES_MOTHER, "Jochebed");
    w.parentage("Levi", MOSES_MOTHER, "Jochebed");
    w.person_mut(MOSES_FATHER).lifespan = Some(137);
    t.note(20,"Amram married Jochebed, his father's sister. She bore Aaron and Moses. Amram lived a hundred and thirty-seven years.");
    t.note(
        21,
        format!(
            "Izhar's sons are {}.",
            line(
                w,
                "Izhar",
                &[
                    ("Korah (Izhar)", "Korah"),
                    ("Nepheg", "Nepheg"),
                    ("Zichri", "Zichri")
                ]
            )
        ),
    );
    t.note(
        22,
        format!(
            "Uzziel's sons are {}.",
            line(
                w,
                "Uzziel",
                &[
                    ("Mishael", "Mishael"),
                    ("Elzaphan", "Elzaphan"),
                    ("Sithri", "Sithri")
                ]
            )
        ),
    );
    w.record("Amminadab", "Amminadab");
    w.parentage("Amminadab", "Elisheba", "Elisheba");
    w.parentage("Amminadab", "Nahshon", "Nahshon");
    w.marry("Aaron", "Elisheba");
    for child in ["Nadab", "Abihu", "Eleazar", "Ithamar"] {
        w.born(child, child, &["Aaron", "Elisheba"]);
    }
    t.note(23,"Aaron's wife Elisheba, daughter of Amminadab and sister of Nahshon, bears Nadab, Abihu, Eleazar, and Ithamar.");
    t.note(
        24,
        format!(
            "Korah's sons are {}, the families of the Korahites.",
            line(
                w,
                "Korah (Izhar)",
                &[
                    ("Assir", "Assir"),
                    ("Elkanah (Korah)", "Elkanah"),
                    ("Abiasaph", "Abiasaph")
                ]
            )
        ),
    );
    w.record("Putiel", "Putiel");
    w.parentage("Putiel", "Putiel’s daughter", "Putiel’s daughter");
    w.marry("Eleazar", "Putiel’s daughter");
    w.born("Phinehas", "Phinehas", &["Eleazar", "Putiel’s daughter"]);
    t.note(25,"Eleazar marries a daughter of Putiel, who bears Phinehas. These are the heads of the Levite houses.");
    t.note(26,"The Aaron and Moses of this genealogy are those sent to lead Israel's people out in companies.");
    t.note(
        27,
        "They are the same two who spoke to Pharaoh for Israel's release.",
    );
    t.note(
        28,
        "The scene returns to the day the LORD spoke to Moses in Egypt.",
    );
    t.note(
        29,
        "The LORD says to tell Pharaoh everything he tells Moses.",
    );
    t.note(
        30,
        "Moses again protests that his lips are unfit for Pharaoh to hear.",
    );
}
