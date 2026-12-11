use crate::{Life, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let israel = w.person("Jacob").unwrap();
    t.note(
        1,
        format!(
            "Joseph falls on the face of his father {}, weeping and kissing him.",
            israel.name
        ),
    );
    t.note(2, "At Joseph's direction the physicians embalm Israel.");
    t.note(
        3,
        "The embalming takes forty days, and Egypt mourns Israel for seventy days.",
    );
    t.note(
        4,
        "After the mourning Joseph asks Pharaoh's household to bring him a request.",
    );
    let oath = w.jacob_burial_oath;
    t.note(5,"He invokes his father's oath and asks leave to bury him in his prepared grave in Canaan, then return.");
    t.note(6, "Pharaoh grants leave in accordance with the oath.");
    t.note(
        7,
        "Joseph goes up with Pharaoh's servants and the elders of the house and land.",
    );
    t.note(8,"His household, brothers, and father's house go, leaving children and flocks and herds in Goshen.");
    t.note(9, "Chariots and horsemen accompany the very large company.");
    w.move_to("Jacob", "Threshing floor of Atad");
    t.note(
        10,
        "At Atad, beyond the Jordan, the company laments, and Joseph mourns seven days.",
    );
    w.places.insert("Abel Mizraim");
    t.note(11,"The Canaanites call it a severe mourning of Egypt, giving the place the name Abel Mizraim.");
    t.note(12, "Israel's sons do as he commanded them.");
    if oath && israel_is_dead(w) {
        let deed = w
            .burial_deeds
            .get_mut("Machpelah")
            .expect("the parcel acquired in chapter 23");
        deed.buried.insert("Jacob");
        w.move_to("Jacob", "Machpelah");
    }
    t.note(13,"They carry Jacob to Canaan and bury him in Machpelah, the family cave Abraham purchased from Ephron near Mamre.");
    w.move_to("Joseph", "Egypt");
    t.note(14, "Joseph and the burial company return to Egypt.");
    t.note(
        15,
        "With their father dead, Joseph's brothers fear he will repay them for their wrong.",
    );
    t.note(
        16,
        "They send word that their father gave them a charge before he died.",
    );
    t.note(
        17,
        "They ask Joseph to forgive their harm as servants of his father's God, and Joseph weeps.",
    );
    t.note(
        18,
        "The brothers themselves bow to him and offer themselves as his servants.",
    );
    t.note(
        19,
        "Joseph tells them not to fear and asks whether he is in God's place.",
    );
    t.note(
        20,
        "They meant harm, he says, but God meant it for good, to preserve many lives.",
    );
    t.note(
        21,
        "He reassures them that he will provide for them and their children.",
    );
    let age = 110;
    w.person_mut("Joseph").lifespan = Some(age);
    t.note(
        22,
        format!("Joseph lives with his father's house in Egypt and reaches {age} years."),
    );
    w.parentage("Manasseh", "Machir", "Machir");
    t.note(23,"Joseph sees Ephraim's descendants to the third generation and receives the children of Machir, Manasseh's son.");
    t.note(24,"Joseph tells his brothers he is dying, and says God will bring them to the land promised to Abraham, Isaac, and Jacob.");
    // The oath looks beyond the scope of Genesis. The bones do not move yet.
    w.joseph_bones_oath = true;
    t.note(
        25,
        "He makes Israel's children swear to carry up his bones when God visits them.",
    );
    w.die("Joseph");
    w.joseph_coffined_in_egypt = true;
    t.note(
        26,
        format!("Joseph dies at {age}, is embalmed, and is placed in a coffin in Egypt."),
    );
}

fn israel_is_dead(w: &World) -> bool {
    w.person("Jacob").is_some_and(|p| p.life == Life::Dead)
}
