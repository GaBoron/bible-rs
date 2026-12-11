use bible_core::abraham::BirthrightTransfer;
use crate::world::{ABRAHAM, SARAH};
use crate::{Trace, World};

const KETURAH_CHILDREN: [&str; 6] = ["Zimran", "Jokshan", "Medan", "Midian", "Ishbak", "Shuah"];

pub fn run(w: &mut World, t: &mut Trace) {
    w.born("Keturah", "Keturah", &[]);
    w.marry(ABRAHAM, "Keturah");
    t.note(1, "Abraham takes Keturah as another wife.");
    for id in KETURAH_CHILDREN {
        w.born(id, id, &[ABRAHAM, "Keturah"]);
    }
    t.note(2, format!("Keturah bears {}.", KETURAH_CHILDREN.join(", ")));
    w.parentage("Jokshan", "Sheba (Jokshan)", "Sheba");
    w.parentage("Jokshan", "Dedan (Jokshan)", "Dedan");
    for id in ["Asshurim", "Letushim", "Leummim"] {
        w.parentage("Dedan (Jokshan)", id, id);
    }
    t.note(
        3,
        "Jokshan fathers Sheba and Dedan; Dedan's line includes Asshurim, Letushim, and Leummim.",
    );
    for id in ["Ephah", "Epher", "Hanoch", "Abida", "Eldaah"] {
        w.parentage("Midian", id, id);
    }
    t.note(
        4,
        "Midian fathers Ephah, Epher, Hanoch, Abida, and Eldaah. These belong to Keturah's line.",
    );

    // 25:5 completes a transfer of the inherited estate; 25:6 summarizes
    // earlier gifts without claiming to know the recipients' amounts.
    let heir = w.promised_children[SARAH];
    let estate = std::mem::take(&mut w.person_mut(ABRAHAM).assets);
    w.person_mut(heir).assets.extend(estate);
    t.note(5, format!("Abraham gives his estate to {heir}."));
    w.relocate(&KETURAH_CHILDREN, "East country");
    t.note(6,"In his lifetime Abraham gives gifts to his concubines' sons and sends them east, away from Isaac.");
    w.person_mut(ABRAHAM).lifespan = Some(175);
    t.note(7, "Abraham lives a hundred and seventy-five years.");
    w.die(ABRAHAM);
    t.note(
        8,
        "He dies at a good old age and is gathered to his people.",
    );
    let ishmael = w.promised_children["Hagar"];
    let deed = w
        .burial_deeds
        .get_mut("Machpelah")
        .expect("the plot purchased in Genesis 23");
    deed.buried.insert(ABRAHAM);
    t.note(
        9,
        format!(
            "{heir} and {ishmael} bury him in Machpelah in the field formerly held by {}.",
            deed.former_owner
        ),
    );
    t.note(
        10,
        "This is the field Abraham bought from the sons of Heth; he is buried with Sarah.",
    );
    w.move_to(heir, "Between Kadesh and Bered");
    t.note(
        11,
        "God blesses Isaac after Abraham's death; Isaac lives beside Beer Lahai Roi.",
    );
    t.note(
        12,
        "The account lists Ishmael's generations, tracing him to Abraham and Hagar the Egyptian.",
    );
    for (verse, ids) in [
        (13, &["Nebaioth", "Kedar", "Adbeel", "Mibsam"][..]),
        (14, &["Mishma", "Dumah", "Massa"][..]),
        (15, &["Hadad", "Tema", "Jetur", "Naphish", "Kedemah"][..]),
    ] {
        for id in ids {
            w.parentage(ishmael, id, id);
        }
        t.note(
            verse,
            format!(
                "Ishmael's sons in this part of the list: {}.",
                ids.join(", ")
            ),
        );
    }
    let actual = w.children_of(ishmael).count();
    let expected = usize::from(w.covenants.ishmael_princes.expect("promise to Ishmael"));
    if actual == expected {
        t.note(
            16,
            format!(
                "The record names {actual} princes, according to their villages and encampments."
            ),
        );
    } else {
        t.note(
            16,
            format!(
                "The recorded houses name {actual} princes; the earlier promise named {expected}."
            ),
        );
    }
    // The genealogy closes out Ishmael's life before the story resumes in Isaac's youth.
    w.person_mut(ishmael).lifespan = Some(137);
    t.note(
        17,
        "Ishmael lives a hundred and thirty-seven years, dies, and is gathered to his people.",
    );
    t.note(
        18,
        "His descendants settle from Havilah to Shur toward Assyria, opposite their relatives.",
    );
    t.note(
        19,
        "The focus returns to the offspring of Isaac, son of Abraham.",
    );
    w.age(heir, "married Rebekah", 40);
    t.note(20,"Isaac was forty when he married Rebekah of Paddan Aram, Bethuel's daughter and Laban's sister.");
    w.pregnancy.insert("Rebekah", heir);
    t.note(
        21,
        "Isaac prays for his childless wife, and the LORD answers. Rebekah conceives.",
    );
    t.note(
        22,
        "The children struggle within her, and she goes to inquire of the LORD.",
    );
    t.note(23,"Two peoples are to come from her, one stronger than the other; the elder will serve the younger.");
    t.note(24, "At delivery there are twins.");
    let father = w.pregnancy.remove("Rebekah").expect("Rebekah's pregnancy");
    w.born("Esau", "Esau", &[father, "Rebekah"]);
    w.isaac_birthright_holder = Some("Esau");
    t.note(
        25,
        "The first child, red and hairy all over, is named Esau.",
    );
    w.born("Jacob", "Jacob", &[father, "Rebekah"]);
    w.age(heir, "twins born", 60);
    t.note(
        26,
        "Jacob follows holding Esau's heel. Isaac is sixty when the twins are born.",
    );
    w.move_to("Esau", "The field");
    w.move_to("Jacob", "Isaac’s tents");
    t.note(27,"Esau grows into a hunter of the fields; Jacob grows into a quiet man who stays among the tents.");
    t.note(28, "Isaac favors Esau and his game; Rebekah favors Jacob.");
    w.possessions("Jacob", &["bread", "lentil stew"]);
    t.note(
        29,
        "Jacob cooks stew, and Esau returns from the field famished.",
    );
    // Edom is an additional name for the same person, not a new entry.
    w.person_mut("Esau").aliases.insert("Edom");
    t.note(
        30,
        "Esau asks for the red stew, an episode that gives him the name Edom.",
    );
    t.note(31, "Jacob asks for the birthright in exchange.");
    t.note(
        32,
        "Esau says he is about to die and asks what use it could be to him.",
    );
    if w.isaac_birthright_holder == Some("Esau") {
        w.isaac_birthright_holder = Some("Jacob");
        w.isaac_birthright_transfer = Some(BirthrightTransfer {
            from: "Esau", to: "Jacob", received_food: ["bread", "lentil stew"],
        });
        t.note(
            33,
            "Esau swears the oath and sells his birthright to Jacob.",
        );
    } else {
        t.note(33, "The proposed seller does not hold the birthright.");
    }
    w.person_mut("Jacob").assets.remove("bread");
    w.person_mut("Jacob").assets.remove("lentil stew");
    t.note(34,"Jacob gives Esau bread and lentil stew; Esau eats and drinks, then goes his way, treating his birthright with contempt.");
}
