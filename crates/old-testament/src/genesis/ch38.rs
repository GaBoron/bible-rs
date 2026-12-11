use crate::{Trace, World};

const PLEDGE: [&str; 3] = ["Judah’s signet", "Judah’s cord", "Judah’s staff"];

pub fn run(w: &mut World, t: &mut Trace) {
    // The narrative switches families here. Joseph's captivity is untouched.
    w.born("Hirah", "Hirah", &[]);
    w.move_to("Judah", "Adullam");
    t.note(
        1,
        "Judah leaves his brothers for a time and stays with Hirah the Adullamite.",
    );
    w.record("Shua", "Shua");
    w.born("Shua’s daughter", "Shua’s daughter", &["Shua"]);
    w.marry("Judah", "Shua’s daughter");
    w.possessions("Judah", &PLEDGE);
    t.note(2, "Judah marries the daughter of Shua, a Canaanite.");
    for (verse, child) in [(3, "Er"), (4, "Onan"), (5, "Shelah")] {
        // This Shelah is Judah’s son, not Arpachshad’s son in the earlier catalogue.
        let id = if child == "Shelah" {
            "Shelah (Judah)"
        } else {
            child
        };
        w.born(id, child, &["Judah", "Shua’s daughter"]);
        let detail = if child == "Shelah" {
            " while Judah is at Chezib"
        } else {
            ""
        };
        t.note(verse, format!("She bears {child}{detail}."));
    }
    w.born("Tamar (Judah)", "Tamar", &[]);
    w.marry("Er", "Tamar (Judah)");
    t.note(6, "Judah takes Tamar as wife for his firstborn Er.");
    w.die("Er");
    t.note(7, "Er's wickedness brings judgment and death.");
    t.note(
        8,
        "Judah tells Onan to fulfill his brother's duty and raise offspring for Er.",
    );
    t.note(9,"Knowing that offspring would not count as his, Onan prevents the union from producing a child.");
    w.die("Onan");
    t.note(10, "The LORD judges the act evil, and Onan dies as well.");
    w.move_to("Tamar (Judah)", "Tamar’s father’s house");
    t.note(11,"Judah tells Tamar to remain a widow at her father's house until Shelah grows, fearing he too may die.");
    w.die("Shua’s daughter");
    w.move_to("Judah", "Timnah");
    t.note(
        12,
        "Judah's wife dies. After mourning, he goes to the shearers at Timnah with Hirah.",
    );
    t.note(13, "Tamar hears he is going to shear the sheep.");
    w.move_to("Tamar (Judah)", "Enaim");
    t.note(14,"Seeing that the grown Shelah was not given to her, Tamar veils herself and sits at Enaim on the road.");
    t.note(
        15,
        "Judah does not recognize her and assumes she is a sex worker.",
    );
    t.note(16, "He approaches her, and she asks him what he will give.");
    t.note(
        17,
        "He promises a young goat; she asks for a pledge in the meantime.",
    );
    for token in PLEDGE {
        if w.person_mut("Judah").assets.remove(token) {
            w.possessions("Tamar (Judah)", &[token]);
        }
    }
    w.pregnancy.insert("Tamar (Judah)", "Judah");
    t.note(
        18,
        "She takes his signet, cord, and staff as pledge, and conceives by him.",
    );
    w.move_to("Tamar (Judah)", "Tamar’s father’s house");
    t.note(
        19,
        "She leaves, removes the veil, and puts back her widow's garments.",
    );
    t.note(
        20,
        "Judah sends the goat with Hirah to redeem the pledge, but Hirah cannot find her.",
    );
    t.note(
        21,
        "The people of Enaim tell Hirah there was no woman of that description there.",
    );
    t.note(22, "Hirah reports the unsuccessful search to Judah.");
    t.note(
        23,
        "Judah says to let her keep the pledge rather than risk shame.",
    );
    t.note(
        24,
        "About three months later Judah hears of Tamar's pregnancy and calls for punishment.",
    );
    t.note(
        25,
        "Tamar sends the pledge back as evidence and asks him to identify its owner.",
    );
    let identified = PLEDGE
        .iter()
        .all(|id| w.person("Tamar (Judah)").unwrap().assets.contains(id));
    if identified {
        t.note(26,"Judah recognizes his pledge and admits Tamar is more righteous because he withheld Shelah. He does not sleep with her again.");
    } else {
        t.note(26, "The pledge cannot be identified.");
    }
    t.note(27, "At delivery Tamar is carrying twins.");
    t.note(
        28,
        "The midwife ties a scarlet thread on the first hand to appear.",
    );
    let father = w.pregnancy.remove("Tamar (Judah)").unwrap();
    w.born("Perez", "Perez", &[father, "Tamar (Judah)"]);
    t.note(
        29,
        "That hand withdraws, and Perez is born first, making a breach.",
    );
    w.born("Zerah (Judah)", "Zerah", &[father, "Tamar (Judah)"]);
    t.note(30, "The child with the scarlet thread, Zerah, follows.");
}
