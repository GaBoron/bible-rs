use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "Jacob gathers his sons to tell them what is to come.");
    t.note(
        2,
        "Assemble and hear, sons of Jacob; listen to Israel your father.",
    );
    // Oracle and blessing are spoken in the present scene. Their images are
    // preserved as verse lines and are not applied as present-day state changes.
    for (verse, speech) in [
        (
            3,
            "Reuben, my firstborn and first strength,\nyours were height of dignity and power.",
        ),
        (
            4,
            "Unsteady as surging water, you shall not have preeminence;\nyou went up to your father's bed and defiled it.",
        ),
        (
            5,
            "Simeon and Levi are brothers;\nviolence is in their swords.",
        ),
        (
            6,
            "Let my soul not enter their council, nor my honor join their assembly,\nfor in anger they killed, and in willfulness harmed the cattle.",
        ),
        (
            7,
            "A curse on their fierce anger and cruel wrath;\nI will divide them in Jacob and scatter them in Israel.",
        ),
        (
            8,
            "Judah, your brothers will praise you;\nyour enemies will yield, and your father's sons will bow.",
        ),
        (
            9,
            "Judah is a young lion returning from prey,\ncrouching where none dare rouse him.",
        ),
        (
            10,
            "The scepter and staff of rule shall stay with Judah\nuntil the one to whom they belong; the peoples will obey him.",
        ),
        (
            11,
            "He ties the foal to the vine, the colt to the choice vine,\nand washes his clothing in wine, the blood of grapes.",
        ),
        (
            12,
            "His eyes are red with wine,\nhis teeth white with milk.",
        ),
        (
            13,
            "Zebulun shall dwell where ships find haven;\nhis border shall reach toward Sidon.",
        ),
        (
            14,
            "Issachar is a strong donkey\nresting between its burdens.",
        ),
        (
            15,
            "He sees the resting place is good and the land pleasant;\nhe bends his shoulder to carry and becomes a laborer.",
        ),
        (16, "Dan shall judge his people\nas one of Israel's tribes."),
        (
            17,
            "Dan is a snake beside the path,\nstriking at the horse's heels so the rider falls backward.",
        ),
        (18, "For your salvation I wait, LORD."),
        (19, "Raiders press on Gad,\nbut he presses at their heels."),
        (
            20,
            "Asher's bread shall be rich;\nhe shall provide royal delicacies.",
        ),
        (
            21,
            "Naphtali is a doe let loose\nthat bears beautiful fawns.",
        ),
        (
            22,
            "Joseph is a fruitful vine beside a spring,\nits branches reaching over the wall.",
        ),
        (
            23,
            "Archers grieved and pursued him,\nshooting arrows against him.",
        ),
        (
            24,
            "Yet his bow held firm and his hands were strong\nby the Mighty One of Jacob, the shepherd and stone of Israel.",
        ),
        (
            25,
            "Your father's God will help you; the Almighty will bless you\nfrom heaven and the depths, with the blessings of breast and womb.",
        ),
        (
            26,
            "The blessings of your father rise beyond the ancient hills;\nlet them crown Joseph, set apart from his brothers.",
        ),
        (
            27,
            "Benjamin is a hungry wolf,\ntaking prey in the morning and dividing the spoil at night.",
        ),
    ] {
        // A trace entry is still keyed by verse; keep line breaks inside that verse.
        t.note(verse, speech);
    }
    t.note(
        28,
        "These are Israel's twelve tribes; their father gives each his own blessing.",
    );
    t.note(
        29,
        "He tells them he will be gathered to his people and asks to be buried in Ephron's cave.",
    );
    let deed = w
        .burial_deeds
        .get_mut("Machpelah")
        .expect("the burial place bought in Genesis 23");
    t.note(
        30,
        format!(
            "It is the cave before Mamre in Canaan bought from {} by Abraham for burial.",
            deed.former_owner
        ),
    );
    // 49:31 reports three earlier burials. Do not replay a funeral procession.
    deed.buried.extend(["Isaac", "Rebekah", "Leah"]);
    t.note(31,"Abraham and Sarah and Isaac and Rebekah were buried there, and Jacob says he buried Leah there.");
    t.note(
        32,
        "He identifies the field and cave he means as the purchase from the sons of Heth.",
    );
    w.die("Jacob");
    t.note(33,"When he finishes giving his charges, Jacob gathers his feet into bed, dies, and is gathered to his people.");
}
