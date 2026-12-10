use crate::world::BirthEdict;
use crate::{Life, Structure, Trace, World};

pub(super) const OLD_KING: &str = "Pharaoh (oppression)";

pub fn run(w: &mut World, t: &mut Trace) {
    // Exodus 1 names the migrant brothers of Joseph again; they are not new records.
    let brothers = [
        "Reuben", "Simeon", "Levi", "Judah", "Issachar", "Zebulun", "Benjamin", "Dan", "Naphtali",
        "Gad", "Asher",
    ];
    t.note(
        1,
        "The account names Israel's sons who came to Egypt with Jacob and their households.",
    );
    for (verse, set) in [
        (2, &brothers[..4]),
        (3, &brothers[4..7]),
        (4, &brothers[7..]),
    ] {
        let names = set
            .iter()
            .map(|id| w.person(id).expect("the Genesis household").name)
            .collect::<Vec<_>>();
        t.note(verse, names.join(", "));
    }
    t.note(
        5,
        "The household is reckoned as seventy; Joseph was already in Egypt.",
    );
    // Genesis has already recorded Joseph's death and the unresolved oath about his bones.
    // Exodus closes the immigrant brothers' generation without replaying his death.
    for id in brothers {
        if w.person(id).unwrap().life != Life::Dead {
            w.die(id);
        }
    }
    t.note(6, "Joseph, his brothers, and that generation have died.");
    t.note(7, "The Israelites increase greatly and fill the land.");
    w.born(OLD_KING, "Pharaoh", &[]);
    w.exodus.ruler = Some(OLD_KING);
    t.note(8, "A new king rises over Egypt who does not know Joseph.");
    t.note(
        9,
        "He regards the Israelites as more numerous and stronger than his own people.",
    );
    t.note(
        10,
        "He proposes controlling them, afraid they might side with enemies and then leave.",
    );
    w.exodus.forced_labor = true;
    w.build("Pithom", "Pharaoh’s store city", Structure::City);
    w.build("Raamses", "Pharaoh’s store city", Structure::City);
    t.note(
        11,
        "Overseers impose burdens, and the people build Pithom and Raamses as storage cities.",
    );
    t.note(
        12,
        "The more they are oppressed, the more they spread, to the Egyptians' alarm.",
    );
    t.note(
        13,
        "The Egyptians ruthlessly force the Israelites to serve.",
    );
    t.note(
        14,
        "Their labor in brick, mortar, and fields makes life bitter.",
    );
    for id in ["Shiphrah", "Puah"] {
        w.born(id, id, &[]);
    }
    t.note(
        15,
        "The king speaks to the Hebrew midwives Shiphrah and Puah.",
    );
    w.exodus.birth_edict = Some(BirthEdict::Midwives);
    t.note(
        16,
        "He orders them to kill newborn sons but spare daughters.",
    );
    t.note(17, "They fear God and disobey, keeping the boys alive.");
    t.note(
        18,
        "The king summons them and asks why the boys have lived.",
    );
    t.note(
        19,
        "They tell him the Hebrew women give birth before they arrive.",
    );
    t.note(
        20,
        "God deals well with the midwives, and the people continue to multiply.",
    );
    t.note(
        21,
        "Because the midwives fear God, he gives them households.",
    );
    w.exodus.birth_edict = Some(BirthEdict::Public);
    t.note(22,"Pharaoh broadens the order to all his people, directing that newborn sons be cast into the river and daughters spared.");
}
