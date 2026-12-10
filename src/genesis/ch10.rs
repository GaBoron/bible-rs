use super::ch06::NOAH_SONS;
use crate::Trace;
use std::collections::BTreeMap;

#[derive(Default)]
struct Families(BTreeMap<&'static str, Vec<&'static str>>);

impl Families {
    // Names occur in several different lines. The chart records each named
    // parent and its direct list rather than inferring that names identify people globally.
    fn add(&mut self, parent: &'static str, children: &[&'static str]) -> String {
        self.0
            .entry(parent)
            .or_default()
            .extend_from_slice(children);
        children.join(", ")
    }
}

pub fn run() -> Trace {
    let mut t = Trace::default();
    let mut f = Families::default();
    let [shem, ham, japheth] = NOAH_SONS;
    t.note(
        1,
        format!(
            "After the flood, children are born to {}.",
            NOAH_SONS.join(", ")
        ),
    );
    t.note(
        2,
        format!(
            "Japheth: {}.",
            f.add(
                japheth,
                &[
                    "Gomer", "Magog", "Madai", "Javan", "Tubal", "Meshech", "Tiras"
                ]
            )
        ),
    );
    t.note(
        3,
        format!(
            "Gomer: {}.",
            f.add("Gomer", &["Ashkenaz", "Riphath", "Togarmah"])
        ),
    );
    t.note(
        4,
        format!(
            "Javan: {}.",
            f.add("Javan", &["Elishah", "Tarshish", "Kittim", "Dodanim"])
        ),
    );
    t.note(
        5,
        "From these, coastland peoples divide by language, family, land, and nation.",
    );
    t.note(
        6,
        format!(
            "Ham: {}.",
            f.add(ham, &["Cush", "Mizraim", "Put", "Canaan"])
        ),
    );
    t.note(
        7,
        format!(
            "Cush: {}. Raamah: {}.",
            f.add("Cush", &["Seba", "Havilah", "Sabtah", "Raamah", "Sabteca"]),
            f.add("Raamah", &["Sheba", "Dedan"])
        ),
    );
    t.note(
        8,
        format!(
            "Cush also fathers {}, who rises to be mighty on earth.",
            f.add("Cush", &["Nimrod"])
        ),
    );
    t.note(
        9,
        "Nimrod is a hunter before the LORD and becomes proverbial for it.",
    );
    t.note(
        10,
        "His kingdom begins in Shinar: Babel, Erech, Accad, and Calneh.",
    );
    t.note(
        11,
        "From Shinar he goes into Assyria and builds Nineveh, Rehoboth Ir, and Calah.",
    );
    t.note(
        12,
        "He also builds Resen, between Nineveh and the great city Calah.",
    );
    t.note(
        13,
        format!(
            "Mizraim: {}.",
            f.add("Mizraim", &["Ludim", "Anamim", "Lehabim", "Naphtuhim"])
        ),
    );
    t.note(
        14,
        format!(
            "Mizraim's line continues: {}. The Philistines descend from Casluhim.",
            f.add("Mizraim", &["Pathrusim", "Casluhim", "Caphtorim"])
        ),
    );
    t.note(
        15,
        format!(
            "Canaan: {}. Sidon is the firstborn.",
            f.add("Canaan", &["Sidon", "Heth"])
        ),
    );
    t.note(
        16,
        f.add("Canaan", &["Jebusites", "Amorites", "Girgashites"]),
    );
    t.note(17, f.add("Canaan", &["Hivites", "Arkites", "Sinites"]));
    t.note(
        18,
        format!(
            "{}; the Canaanite families spread out afterward.",
            f.add("Canaan", &["Arvadites", "Zemarites", "Hamathites"])
        ),
    );
    t.note(19, "The Canaanite border runs from Sidon toward Gerar to Gaza, then toward Sodom, Gomorrah, Admah, and Zeboiim to Lasha.");
    t.note(
        20,
        "Ham's line is counted by families, languages, lands, and nations.",
    );
    t.note(
        21,
        "Shem, the elder brother of Japheth, is ancestor of all the children of Eber.",
    );
    t.note(
        22,
        format!(
            "Shem: {}.",
            f.add(shem, &["Elam", "Asshur", "Arpachshad", "Lud", "Aram"])
        ),
    );
    t.note(
        23,
        format!("Aram: {}.", f.add("Aram", &["Uz", "Hul", "Gether", "Mash"])),
    );
    t.note(
        24,
        format!(
            "Arpachshad → {} → {}.",
            f.add("Arpachshad", &["Shelah"]),
            f.add("Shelah", &["Eber"])
        ),
    );
    t.note(
        25,
        format!(
            "Eber fathers {}. The name Peleg recalls the earth being divided in his days.",
            f.add("Eber", &["Peleg", "Joktan"])
        ),
    );
    for (verse, boys) in [
        (26, &["Almodad", "Sheleph", "Hazarmaveth", "Jerah"][..]),
        (27, &["Hadoram", "Uzal", "Diklah"][..]),
        (28, &["Obal", "Abimael", "Sheba"][..]),
        (29, &["Ophir", "Havilah", "Jobab"][..]),
    ] {
        t.note(verse, format!("Joktan's sons: {}.", f.add("Joktan", boys)));
    }
    assert_eq!(f.0["Joktan"].len(), 13);
    t.note(
        30,
        "Joktan's line inhabits the land from Mesha toward Sephar, the eastern mountain.",
    );
    t.note(
        31,
        "Shem's line is counted by families, languages, lands, and nations.",
    );
    t.note(
        32,
        "The families of Noah's sons are the nations' lines of descent after the flood.",
    );
    t
}
