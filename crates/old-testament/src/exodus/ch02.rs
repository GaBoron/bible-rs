use crate::world::BirthEdict;
use crate::{Life, Trace, World};

pub(super) const MOSES_MOTHER: &str = "Moses’s mother";
pub(super) const MOSES_FATHER: &str = "Moses’s father";
pub(super) const MOSES_SISTER: &str = "Moses’s sister";
pub(super) const MIDIAN_PRIEST: &str = "Moses’s father-in-law";
const PRINCESS: &str = "Pharaoh’s daughter (Moses)";

pub fn run(w: &mut World, t: &mut Trace) {
    // The parents are as yet unnamed. A later genealogy can attach names to these IDs.
    for id in [MOSES_FATHER, MOSES_MOTHER] {
        w.born(id, id, &[]);
        w.move_to(id, "Egypt");
    }
    w.marry(MOSES_FATHER, MOSES_MOTHER);
    t.note(1, "A man and woman from the house of Levi marry.");
    w.born(
        "Moses",
        "Child of the Levite household",
        &[MOSES_FATHER, MOSES_MOTHER],
    );
    w.move_to("Moses", "Levite household");
    if w.exodus.birth_edict == Some(BirthEdict::Public) {
        t.note(2,"Their son is born under the public death order, and his mother hides him for three months.");
    } else {
        t.note(
            2,
            "Their son is born and his mother hides him for three months.",
        );
    }
    w.move_to("Moses", "Reeds by the Nile");
    t.note(
        3,
        "When she can no longer hide him, she places him in a sealed papyrus basket by the river.",
    );
    w.born(MOSES_SISTER, MOSES_SISTER, &[MOSES_FATHER, MOSES_MOTHER]);
    w.move_to(MOSES_SISTER, "Nile bank");
    t.note(4, "His sister stands at a distance to watch what happens.");
    let ruler = w.exodus.ruler.expect("the king established in Exodus 1");
    w.born(PRINCESS, "Pharaoh’s daughter", &[ruler]);
    w.move_to(PRINCESS, "Nile bank");
    t.note(
        5,
        "Pharaoh's daughter comes down to bathe and sends a servant to retrieve the basket.",
    );
    t.note(
        6,
        "She opens it, hears the child crying, and takes pity on this Hebrew child.",
    );
    t.note(7, "His sister offers to fetch a Hebrew woman to nurse him.");
    t.note(
        8,
        "The princess agrees, and the girl brings the child's mother.",
    );
    w.move_to("Moses", "Levite household");
    t.note(
        9,
        "The princess hires the mother to nurse him, so he returns with her.",
    );
    w.person_mut("Moses").adoptive_parents.insert(PRINCESS);
    w.rename("Moses", "Moses");
    w.move_to("Moses", "Pharaoh’s household");
    t.note(10,"When he grows, she brings him to the princess, who adopts him and names him Moses because she drew him out of water.");
    t.note(
        11,
        "As an adult Moses sees his people's burdens and an Egyptian striking a Hebrew.",
    );
    t.note(12, "Moses kills the Egyptian and conceals the body.");
    t.note(
        13,
        "The next day he sees Hebrews fighting and challenges the man in the wrong.",
    );
    t.note(14,"The man questions his authority and knows of the killing. Moses realizes it is no longer secret.");
    w.move_to("Moses", "Well in Midian");
    t.note(
        15,
        "Pharaoh hears and seeks his life; Moses escapes to Midian and sits by a well.",
    );
    t.note(
        16,
        "The priest of Midian's seven daughters draw water for their father's flock.",
    );
    t.note(
        17,
        "Other shepherds drive them off, but Moses helps them and waters the flock.",
    );
    w.born(MIDIAN_PRIEST, "Reuel", &[]);
    t.note(
        18,
        "Reuel asks his daughters why they have come home early.",
    );
    t.note(
        19,
        "They say a man they took for an Egyptian defended them and drew water.",
    );
    t.note(
        20,
        "Reuel asks why he was left outside and sends them to invite him to eat.",
    );
    w.born("Zipporah", "Zipporah", &[MIDIAN_PRIEST]);
    w.marry("Moses", "Zipporah");
    w.relocate(&["Moses", "Zipporah"], "Midian");
    t.note(
        21,
        "Moses stays with Reuel and marries his daughter Zipporah.",
    );
    w.born("Gershom (Moses)", "Gershom", &["Moses", "Zipporah"]);
    w.move_to("Gershom (Moses)", "Midian");
    t.note(
        22,
        "Zipporah bears him Gershom, named for his father's life as a foreigner.",
    );
    if w.person(ruler).is_some_and(|p| p.life == Life::Alive) {
        w.die(ruler);
    }
    w.exodus.ruler = None;
    t.note(
        23,
        "The king dies, but the Israelites still groan under their bondage and cry out to God.",
    );
    w.exodus.covenant_remembered = w.covenants.abraham_land.is_some();
    t.note(
        24,
        "God hears their groaning and remembers his covenant with Abraham, Isaac, and Jacob.",
    );
    t.note(25, "God sees the Israelites and understands their plight.");
}
