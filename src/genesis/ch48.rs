use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let egypt_born: Vec<_> = w.children_of("Joseph").collect();
    t.note(
        1,
        format!(
            "Hearing that his father is ill, Joseph comes with {}.",
            egypt_born.join(" and ")
        ),
    );
    t.note(
        2,
        "When the news reaches Israel, he summons strength to sit up in bed.",
    );
    t.note(
        3,
        "Jacob recalls God Almighty appearing and blessing him at Luz in Canaan.",
    );
    t.note(
        4,
        "God promised a company of peoples and possession of the land for his descendants.",
    );
    // Inheritance is extended to the grandsons; the biological parent links
    // remain Joseph and Asenath. Rank is explicitly assigned in verse 20.
    t.note(
        5,
        "Jacob claims Joseph's two Egypt-born sons as his own heirs alongside Reuben and Simeon.",
    );
    t.note(6,"Any later children of Joseph will be counted under their brothers' names in the inheritance.");
    let burial = w.person("Rachel").unwrap().place.unwrap();
    t.note(
        7,
        format!(
            "Jacob recalls Rachel dying on the return from Paddan and being buried at {burial}."
        ),
    );
    t.note(8, "Israel sees Joseph's sons and asks who they are.");
    t.note(
        9,
        "Joseph says God gave them to him in Egypt, and Jacob asks him to bring them for blessing.",
    );
    t.note(
        10,
        "Israel's sight is dim with age. He kisses and embraces the boys.",
    );
    t.note(11,"He tells Joseph he never expected to see him again, yet God has shown him his children as well.");
    t.note(
        12,
        "Joseph withdraws the boys from Jacob's knees and bows to the earth.",
    );
    let first = "Manasseh";
    let younger = "Ephraim";
    t.note(
        13,
        format!("Joseph positions {first} at Israel's right and {younger} at his left."),
    );
    t.note(14,format!("Israel knowingly crosses his hands, putting the right on {younger} though {first} is older."));
    t.note(15,"He invokes the God his fathers Abraham and Isaac served, who has shepherded him all his life.");
    t.note(16,"He asks the angel who redeemed him to bless the boys, let them bear his fathers' names, and make them many.");
    t.note(
        17,
        "Joseph is displeased and tries to lift his father's right hand onto Manasseh.",
    );
    t.note(
        18,
        "He tells Jacob that Manasseh is the firstborn and should have the right hand.",
    );
    t.note(19,"Israel says he knows: the older will also become a great people, but the younger will become greater.");
    w.jacob_inheritance_priority.extend([younger, first]);
    t.note(
        20,
        "Israel places Ephraim before Manasseh, making their names a blessing among the people.",
    );
    t.note(21,"He tells Joseph that, though he is dying, God will be with them and restore them to their fathers' land.");
    t.note(22,"Jacob gives Joseph an extra portion beyond his brothers, which he describes as taken from the Amorite.");
}
