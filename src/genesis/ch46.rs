use crate::{Life, Trace, World};
use std::collections::BTreeSet;

fn add(w: &mut World, parent: &'static str, names: &[(&'static str, &'static str)]) -> String {
    for &(id, name) in names {
        w.parentage(parent, id, name);
    }
    names
        .iter()
        .map(|&(_, name)| name)
        .collect::<Vec<_>>()
        .join(", ")
}

fn live_line(w: &World, roots: &[&'static str]) -> BTreeSet<&'static str> {
    let mut visited = BTreeSet::new();
    let mut pending = roots.to_vec();
    while let Some(id) = pending.pop() {
        if w.person(id).is_some_and(|p| p.life != Life::Dead) && visited.insert(id) {
            pending.extend(w.children_of(id));
        }
    }
    visited
}

pub fn run(w: &mut World, t: &mut Trace) {
    w.move_to("Jacob", "Beersheba");
    t.note(
        1,
        "Israel comes to Beersheba with all he has and makes offerings to Isaac's God.",
    );
    t.note(2, "At night God calls him Jacob, and Jacob answers.");
    t.note(
        3,
        "God tells him not to fear going down to Egypt, where he will become a great nation.",
    );
    t.note(
        4,
        "God promises to go down with him, bring him up again, and have Joseph close his eyes.",
    );
    let wagons = w
        .person("Jacob")
        .unwrap()
        .assets
        .contains("Egyptian wagons for relocation");
    if wagons {
        t.note(
            5,
            "His sons carry him and their families in the wagons Pharaoh sent.",
        );
    } else {
        t.note(
            5,
            "His sons carry him and their families away from Beersheba.",
        );
    }
    t.note(
        6,
        "They take their livestock and goods acquired in Canaan and come into Egypt.",
    );
    t.note(
        7,
        "His sons, daughters, and grandchildren are included in the migration.",
    );
    t.note(
        8,
        "The account starts its list with Jacob and his firstborn Reuben.",
    );
    t.note(
        9,
        format!(
            "Reuben's sons: {}.",
            add(
                w,
                "Reuben",
                &[
                    ("Hanoch (Reuben)", "Hanoch"),
                    ("Pallu", "Pallu"),
                    ("Hezron (Reuben)", "Hezron"),
                    ("Carmi", "Carmi")
                ]
            )
        ),
    );
    t.note(
        10,
        format!(
            "Simeon's sons: {}; Shaul is the son of a Canaanite woman.",
            add(
                w,
                "Simeon",
                &[
                    ("Jemuel", "Jemuel"),
                    ("Jamin", "Jamin"),
                    ("Ohad", "Ohad"),
                    ("Jachin", "Jachin"),
                    ("Zohar (Simeon)", "Zohar"),
                    ("Shaul (Simeon)", "Shaul")
                ]
            )
        ),
    );
    t.note(
        11,
        format!(
            "Levi's sons: {}.",
            add(
                w,
                "Levi",
                &[
                    ("Gershon", "Gershon"),
                    ("Kohath", "Kohath"),
                    ("Merari", "Merari")
                ]
            )
        ),
    );
    let perez = add(
        w,
        "Perez",
        &[("Hezron (Perez)", "Hezron"), ("Hamul", "Hamul")],
    );
    t.note(12,format!("Judah's sons include Er and Onan, who died in Canaan, and Shelah, Perez, and Zerah. Perez's sons are {perez}."));
    t.note(
        13,
        format!(
            "Issachar's sons: {}.",
            add(
                w,
                "Issachar",
                &[
                    ("Tola", "Tola"),
                    ("Puvah", "Puvah"),
                    ("Iob", "Iob"),
                    ("Shimron", "Shimron")
                ]
            )
        ),
    );
    t.note(
        14,
        format!(
            "Zebulun's sons: {}.",
            add(
                w,
                "Zebulun",
                &[
                    ("Sered", "Sered"),
                    ("Elon (Zebulun)", "Elon"),
                    ("Jahleel", "Jahleel")
                ]
            )
        ),
    );
    let leah = live_line(w, &w.children_of("Leah").collect::<Vec<_>>());
    // The first subtotal groups Jacob with Leah's living line, including Dinah.
    t.note(
        15,
        format!(
            "The Paddan Aram branch of Leah, including Dinah and the heading's Jacob, numbers {}.",
            leah.len() + 1
        ),
    );
    t.note(
        16,
        format!(
            "Gad's sons: {}.",
            add(
                w,
                "Gad",
                &[
                    ("Ziphion", "Ziphion"),
                    ("Haggi", "Haggi"),
                    ("Shuni", "Shuni"),
                    ("Ezbon", "Ezbon"),
                    ("Eri", "Eri"),
                    ("Arodi", "Arodi"),
                    ("Areli", "Areli")
                ]
            )
        ),
    );
    let asher = add(
        w,
        "Asher",
        &[
            ("Imnah", "Imnah"),
            ("Ishvah", "Ishvah"),
            ("Ishvi", "Ishvi"),
            ("Beriah", "Beriah"),
            ("Serah", "Serah"),
        ],
    );
    let beriah = add(w, "Beriah", &[("Heber", "Heber"), ("Malchiel", "Malchiel")]);
    t.note(
        17,
        format!("Asher's line includes {asher}; Beriah has {beriah}."),
    );
    let zilpah = live_line(w, &w.children_of("Zilpah").collect::<Vec<_>>());
    t.note(
        18,
        format!(
            "Zilpah, given to Leah by Laban, accounts for {} descendants.",
            zilpah.len()
        ),
    );
    t.note(19, "Rachel's sons are Joseph and Benjamin.");
    t.note(
        20,
        "In Egypt Asenath daughter of Potiphera bore Joseph Manasseh and Ephraim.",
    );
    t.note(
        21,
        format!(
            "Benjamin's sons: {}.",
            add(
                w,
                "Benjamin",
                &[
                    ("Bela (Benjamin)", "Bela"),
                    ("Becher", "Becher"),
                    ("Ashbel", "Ashbel"),
                    ("Gera", "Gera"),
                    ("Naaman", "Naaman"),
                    ("Ehi", "Ehi"),
                    ("Rosh", "Rosh"),
                    ("Muppim", "Muppim"),
                    ("Huppim", "Huppim"),
                    ("Ard", "Ard")
                ]
            )
        ),
    );
    let rachel = live_line(w, &w.children_of("Rachel").collect::<Vec<_>>());
    t.note(22, format!("Rachel's line numbers {}.", rachel.len()));
    t.note(
        23,
        format!("Dan's son is {}.", add(w, "Dan", &[("Hushim", "Hushim")])),
    );
    t.note(
        24,
        format!(
            "Naphtali's sons: {}.",
            add(
                w,
                "Naphtali",
                &[
                    ("Jahzeel", "Jahzeel"),
                    ("Guni", "Guni"),
                    ("Jezer", "Jezer"),
                    ("Shillem", "Shillem")
                ]
            )
        ),
    );
    let bilhah = live_line(w, &w.children_of("Bilhah").collect::<Vec<_>>());
    t.note(
        25,
        format!(
            "Bilhah, given to Rachel by Laban, accounts for {} descendants.",
            bilhah.len()
        ),
    );
    let mut migrants: BTreeSet<_> = leah
        .into_iter()
        .chain(zilpah)
        .chain(rachel)
        .chain(bilhah)
        .collect();
    let egyptian_line = live_line(w, &["Joseph"]);
    for id in &egyptian_line {
        migrants.remove(id);
    }
    t.note(
        26,
        format!(
            "{} direct descendants travel with Jacob, excluding his sons' wives.",
            migrants.len()
        ),
    );
    t.note(27,format!("Joseph has {} Egypt-born sons; including Jacob and Joseph's Egyptian line, the household count is {}.",egyptian_line.len()-1,migrants.len()+1+egyptian_line.len()));
    let destination = if w.goshen_offer { "Goshen" } else { "Egypt" };
    for id in migrants {
        w.move_to(id, destination);
    }
    w.move_to("Jacob", destination);
    t.note(
        28,
        "Jacob sends Judah ahead to Joseph to find the road into Goshen.",
    );
    w.move_to("Joseph", destination);
    t.note(
        29,
        "Joseph meets Israel in Goshen and weeps for a long time on his neck.",
    );
    t.note(
        30,
        "Israel says he can now die in peace, having seen Joseph alive.",
    );
    t.note(
        31,
        "Joseph will tell Pharaoh his family has come from Canaan.",
    );
    t.note(
        32,
        "He will say they are livestock keepers who have brought the flocks and possessions.",
    );
    t.note(
        33,
        "He prepares them for Pharaoh asking what their occupation is.",
    );
    t.note(34,"They are to say they have kept livestock all their lives, so they may live in Goshen apart from Egyptians who despise shepherds.");
}
