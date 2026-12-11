use crate::{Trace, World};

fn add(w: &mut World, parent: &'static str, names: &[&'static str]) -> String {
    let line = w.clan_children.entry(parent).or_default();
    for name in names {
        if !line.contains(name) {
            line.push(name);
        }
    }
    names.join(", ")
}

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "Esau's genealogy identifies him with Edom.");
    // The wife names differ across the accounts (26:34, 28:9, 36:2–3).
    // Record the catalogue's own labels without supposing new marriages or aliases.
    t.note(2,"This catalogue names Adah daughter of Elon, and Oholibamah from the family of Anah and Zibeon.");
    t.note(
        3,
        "It also names Basemath, Ishmael's daughter and Nebaioth's sister.",
    );
    w.parentage("Esau", "Eliphaz", "Eliphaz");
    w.parentage("Esau", "Reuel (Edom)", "Reuel");
    t.note(4, "Adah bears Eliphaz, and Basemath bears Reuel.");
    for name in ["Jeush", "Jalam", "Korah (Oholibamah)"] {
        w.parentage(
            "Esau",
            name,
            if name.starts_with("Korah") {
                "Korah"
            } else {
                name
            },
        );
    }
    t.note(
        5,
        "Oholibamah bears Jeush, Jalam, and Korah. The sons were born in Canaan.",
    );
    // This is a recap of settling apart from Jacob, not another journey for Jacob.
    let sons: Vec<_> = w.children_of("Esau").collect();
    w.relocate(&sons, "Seir");
    t.note(
        6,
        "Esau takes his household, livestock, and possessions away from Jacob.",
    );
    t.note(
        7,
        "Their livestock and possessions are more than the land can support together.",
    );
    w.move_to("Esau", "Seir");
    t.note(8, "Esau, or Edom, settles in the hill country of Seir.");
    t.note(
        9,
        "The family register continues with Esau as ancestor of the Edomites in Seir.",
    );
    t.note(
        10,
        "It repeats Eliphaz son of Adah and Reuel son of Basemath.",
    );
    t.note(
        11,
        format!(
            "Eliphaz's sons: {}.",
            add(w, "Eliphaz", &["Teman", "Omar", "Zepho", "Gatam", "Kenaz"])
        ),
    );
    add(w, "Eliphaz", &["Amalek"]);
    t.note(
        12,
        "Timna, Eliphaz's concubine, bears Amalek. This is Adah's line.",
    );
    t.note(
        13,
        format!(
            "Reuel's sons: {}. They are Basemath's descendants.",
            add(w, "Reuel (Edom)", &["Nahath", "Zerah", "Shammah", "Mizzah"])
        ),
    );
    t.note(
        14,
        "The register repeats Oholibamah's ancestry and her sons Jeush, Jalam, and Korah.",
    );
    t.note(
        15,
        "Among Eliphaz's chiefs are Teman, Omar, Zepho, and Kenaz.",
    );
    t.note(
        16,
        "Korah, Gatam, and Amalek also appear as chiefs in Adah's branch.",
    );
    t.note(
        17,
        "The chiefs of Reuel, in Basemath's branch, are Nahath, Zerah, Shammah, and Mizzah.",
    );
    t.note(
        18,
        "The chiefs under Oholibamah are Jeush, Jalam, and Korah.",
    );
    t.note(
        19,
        "These are the family chiefs descended from Esau, or Edom.",
    );
    t.note(
        20,
        format!(
            "The Horite Seir's descendants begin with {}.",
            add(w, "Seir (Horite)", &["Lotan", "Shobal", "Zibeon", "Anah"])
        ),
    );
    t.note(
        21,
        format!(
            "{} are also listed as Horite chiefs in Edom.",
            add(w, "Seir (Horite)", &["Dishon", "Ezer", "Dishan"])
        ),
    );
    t.note(
        22,
        format!(
            "Lotan's children are {}; his sister is Timna.",
            add(w, "Lotan", &["Hori", "Heman"])
        ),
    );
    t.note(
        23,
        format!(
            "Shobal's children: {}.",
            add(
                w,
                "Shobal",
                &["Alvan", "Manahath", "Ebal", "Shepho", "Onam"]
            )
        ),
    );
    t.note(24,format!("Zibeon's children: {}. Anah discovered the hot springs while tending his father's donkeys.",add(w,"Zibeon",&["Aiah","Anah"])));
    t.note(
        25,
        format!(
            "Anah's children: {}.",
            add(w, "Anah (Zibeon)", &["Dishon", "Oholibamah"])
        ),
    );
    t.note(
        26,
        format!(
            "Dishon's children: {}.",
            add(w, "Dishon", &["Hemdan", "Eshban", "Ithran", "Cheran"])
        ),
    );
    t.note(
        27,
        format!(
            "Ezer's children: {}.",
            add(w, "Ezer", &["Bilhan", "Zaavan", "Akan"])
        ),
    );
    t.note(
        28,
        format!("Dishan's children: {}.", add(w, "Dishan", &["Uz", "Aran"])),
    );
    t.note(
        29,
        "The first Horite chiefs named are Lotan, Shobal, Zibeon, and Anah.",
    );
    t.note(
        30,
        "Dishon, Ezer, and Dishan complete the Horite list in Seir.",
    );
    t.note(
        31,
        "A separate register gives the kings of Edom before Israel had a king.",
    );
    t.note(32, "Bela son of Beor reigns in Edom, based at Dinhabah.");
    for (verse, prev, next, origin) in [
        (33, "Bela", "Jobab", "son of Zerah of Bozrah"),
        (34, "Jobab", "Husham", "from the land of the Temanites"),
        (
            35,
            "Husham",
            "Hadad",
            "son of Bedad, who overcame Midian in Moab and reigned from Avith",
        ),
        (36, "Hadad", "Samlah", "of Masrekah"),
        (37, "Samlah", "Shaul", "of Rehoboth by the river"),
        (38, "Shaul", "Baal Hanan", "son of Achbor"),
        (
            39,
            "Baal Hanan",
            "Hadar",
            "of Pau, husband of Mehetabel daughter of Matred and granddaughter of Mezahab",
        ),
    ] {
        t.note(
            verse,
            format!("{prev} dies; {next}, {origin}, succeeds him."),
        );
    }
    t.note(
        40,
        "Edom's chiefs by family and dwelling include Timna, Alvah, and Jetheth.",
    );
    t.note(41, "Next are Oholibamah, Elah, and Pinon.");
    t.note(42, "Then Kenaz, Teman, and Mibzar.");
    t.note(43,"Magdiel and Iram complete the chiefs of Edom by their habitations; Esau is the father of the Edomites.");
}
