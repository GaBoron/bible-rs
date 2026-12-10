use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    // The song retells the crossing and looks ahead; it does not advance the itinerary.
    for (verse, line) in [
        (
            1,
            "Moses and Israel sing: the LORD triumphed, casting horse and rider into the sea.",
        ),
        (
            2,
            "The LORD is my strength, my song, and my salvation; I will praise my father's God.",
        ),
        (3, "The LORD is a warrior; the LORD is his name."),
        (4, "Pharaoh's chariots and chosen captains sank in the sea."),
        (5, "The depths covered them; they sank like stone."),
        (
            6,
            "Your right hand, LORD, is glorious in power and shatters the enemy.",
        ),
        (
            7,
            "Your wrath consumes those who rise against you like stubble.",
        ),
        (
            8,
            "At your breath the waters piled up and the depths stood still.",
        ),
        (
            9,
            "The enemy boasted that he would pursue, overtake, and divide the spoil.",
        ),
        (
            10,
            "You blew and the sea covered them; they sank like lead.",
        ),
        (11, "Who is like you, holy and awesome, working wonders?"),
        (
            12,
            "You stretched out your right hand and the earth swallowed them.",
        ),
        (
            13,
            "In your steadfast love you lead the people you redeemed toward your dwelling.",
        ),
        (14, "The peoples hear and tremble; anguish takes Philistia."),
        (
            15,
            "Edom's chiefs and Moab's strong men are dismayed, and Canaan melts away.",
        ),
        (
            16,
            "They stand still as stone while the people you redeemed pass by.",
        ),
        (
            17,
            "You will plant them on your mountain, in the sanctuary you established.",
        ),
        (18, "The LORD will reign for ever."),
        (
            19,
            "The narrator recalls the Egyptian force entering after Israel and the waters returning.",
        ),
        (
            20,
            "Miriam the prophetess, Aaron's sister, leads the women with tambourines and dancing.",
        ),
        (
            21,
            "Miriam answers the song, repeating the refrain about horse and rider.",
        ),
    ] {
        t.note(verse, line);
    }
    t.note(
        22,
        "Moses leads Israel from the sea into Shur; for three days the people find no water.",
    );
    w.exodus.camp = Some("Marah");
    w.exodus.wilderness_water_drinkable = Some(false);
    t.note(
        23,
        "At Marah the water is bitter, which gives the place its name.",
    );
    t.note(24, "The people ask Moses what they are to drink.");
    w.exodus.wilderness_water_drinkable = Some(true);
    t.note(25, "Moses cries out and the LORD shows him a tree; the water becomes drinkable. Here Israel receives a statute and is tested.");
    t.note(
        26,
        "The LORD calls for obedience and promises protection from Egypt's diseases.",
    );
    w.exodus.camp = Some("Elim");
    t.note(
        27,
        "Israel camps at Elim beside twelve springs and seventy palms.",
    );
}
