use crate::{Structure, Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let mother = w
        .person("Jacob")
        .unwrap()
        .parents
        .iter()
        .copied()
        .find(|id| *id != "Isaac")
        .unwrap();
    let grandfather = w
        .person(mother)
        .unwrap()
        .parents
        .iter()
        .copied()
        .next()
        .unwrap();
    let uncle = w
        .people()
        .iter()
        .find(|(id, p)| **id != mother && p.parents.contains(grandfather))
        .map(|(&id, _)| id)
        .unwrap();
    t.note(
        1,
        "Isaac calls Jacob, blesses him, and tells him not to marry a Canaanite woman.",
    );
    t.note(2,format!("He sends Jacob to his grandfather {grandfather}'s household in Paddan Aram, to marry among {uncle}'s daughters."));
    t.note(
        3,
        "Isaac asks God Almighty to make Jacob fruitful and a company of peoples.",
    );
    t.note(4,"Isaac passes on Abraham's blessing and the promise of the land to Jacob and his offspring.");
    t.note(
        5,
        "Isaac sends him to Paddan Aram, to Laban, son of Bethuel and brother of Rebekah.",
    );
    t.note(
        6,
        "Esau sees Isaac's blessing and his direction that Jacob find a wife outside Canaan.",
    );
    t.note(
        7,
        "He sees Jacob obey his parents and leave for Paddan Aram.",
    );
    t.note(
        8,
        "Esau understands that Canaanite daughters trouble his father.",
    );
    // A genealogy at the end of the earlier Ishmael section gives his lifespan,
    // but doesn't remove the family from this later-reported marriage episode.
    w.born("Mahalath", "Mahalath", &["Ishmael"]);
    w.marry("Esau", "Mahalath");
    t.note(9,"Esau goes to Ishmael's family and adds Mahalath, Ishmael's daughter and Nebaioth's sister, to his other wives.");
    w.move_to("Jacob", "Road to Haran");
    t.note(10, "Jacob leaves Beersheba for Haran.");
    w.move_to("Jacob", "Luz");
    t.note(
        11,
        "Night falls; at a place along the road he takes a stone for a pillow.",
    );
    t.note(
        12,
        "In a dream he sees a stairway from earth to heaven, with God's angels going up and down.",
    );
    t.note(13,"The LORD, the God of Abraham and Isaac, promises to give Jacob and his children the ground where he lies.");
    t.note(14,"His offspring will spread like dust in all directions; through them all families will be blessed.");
    t.note(
        15,
        "God promises to keep him wherever he goes and return him to this land.",
    );
    t.note(
        16,
        "Jacob wakes, realizing the LORD is there though he had not known it.",
    );
    t.note(
        17,
        "Afraid and in awe, he calls it God's house and heaven's gate.",
    );
    w.build("Bethel", "Jacob’s pillar", Structure::Pillar);
    t.note(
        18,
        "In the morning Jacob raises the pillow stone as a pillar and pours oil on it.",
    );
    w.move_to("Jacob", "Bethel");
    t.note(
        19,
        "He calls the site Bethel; the city's earlier name was Luz.",
    );
    t.note(20,"Jacob vows in response to God's keeping him on the journey and giving him food and clothes.");
    t.note(
        21,
        "The vow looks to his return to his father's house in peace and to the LORD as his God.",
    );
    w.bethel_vow = Some("Jacob");
    t.note(
        22,
        "He says the pillar will be God's house and promises a tenth of what God gives him.",
    );
}
