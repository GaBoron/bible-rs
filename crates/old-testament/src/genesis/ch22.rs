use bible_core::abraham::MoriahOutcome;
use crate::world::ABRAHAM;
use crate::{Structure, Trace, World};

/// The offering changes subject. Preparing an altar is not a death event.
enum Offering<'a> {
    Requested(&'a str),
    Spared,
    Ram,
}

impl Offering<'_> {
    fn spare(&mut self) -> &str {
        let Self::Requested(person) = *self else {
            unreachable!("there is no active request to withdraw")
        };
        *self = Self::Spared;
        person
    }

    fn substitute(&mut self) {
        match self {
            Self::Spared => *self = Self::Ram,
            _ => unreachable!("substitution follows the withdrawal of the request"),
        }
    }
}

pub fn run(world: &mut World, t: &mut Trace) {
    let isaac = world.promised_children["Sarai"];
    t.note(
        1,
        "God tests Abraham and calls him. Abraham answers that he is here.",
    );
    let mut offering = Offering::Requested(isaac);
    t.note(2,format!("God tells Abraham to take the son he loves, {isaac}, to the land of Moriah for an offering on a mountain God will show him."));
    world.relocate(&[ABRAHAM, isaac], "Moriah");
    t.note(
        3,
        "Abraham rises early, prepares the wood, and goes with Isaac and two young men.",
    );
    t.note(4, "On the third day he sees the place from far away.");
    t.note(5,"He tells the young men to wait with the donkey while he and the boy go to worship and return.");
    t.note(6, "Isaac carries the wood as the two go on together.");
    t.note(
        7,
        "Isaac asks his father where the lamb for the offering is.",
    );
    t.note(8, "Abraham answers that God will provide the lamb.");
    world.build("Moriah", "Abraham’s altar on Moriah", Structure::Altar);
    t.note(
        9,
        "At the appointed place Abraham prepares the altar and binds Isaac upon it.",
    );
    t.note(10, "Abraham prepares to carry out the offering.");
    t.note(11, "The LORD's angel calls from heaven. Abraham answers.");
    let spared = offering.spare();
    t.note(12,format!("The angel stops him: he must not harm {spared}. Now God knows Abraham fears him and has not withheld his son."));
    offering.substitute();
    world.moriah_outcome = Some(MoriahOutcome {
        person_spared: isaac, place: "Moriah", substitute: "ram",
    });
    t.note(
        13,
        "Abraham finds a ram caught in a thicket and offers it in place of his son.",
    );
    world.places.insert("The LORD Will Provide");
    t.note(
        14,
        "Abraham names the place The LORD Will Provide, recalling that provision on the mountain.",
    );
    t.note(15, "The angel calls from heaven a second time.");
    t.note(
        16,
        "The LORD swears by himself because Abraham did not withhold his son.",
    );
    t.note(17,"God promises offspring like the stars and the seashore sand, who will possess their enemies' gate.");
    t.note(
        18,
        "All nations will be blessed through Abraham's offspring because he obeyed.",
    );
    // 22:19 names Abraham as the subject of the return, without restating Isaac's route.
    world.move_to(ABRAHAM, "Beersheba");
    world.person_mut(isaac).place = None;
    t.note(19,"Abraham returns to the waiting men, and they travel together back to Beersheba, where he settles.");
    t.note(
        20,
        "Afterward Abraham hears that Milcah has borne children to his brother Nahor.",
    );
    // The Uz in this household is not identified with Aram's descendant in Genesis 10.
    for (id, name) in [("Uz (Nahor)", "Uz"), ("Buz", "Buz"), ("Kemuel", "Kemuel")] {
        world.born(id, name, &["Nahor (younger)", "Milcah"]);
    }
    world.parentage("Kemuel", "Aram (Kemuel)", "Aram");
    t.note(
        21,
        "The report names Uz the firstborn, Buz his brother, and Kemuel the father of Aram.",
    );
    for child in ["Chesed", "Hazo", "Pildash", "Jidlaph", "Bethuel"] {
        world.born(child, child, &["Nahor (younger)", "Milcah"]);
    }
    t.note(
        22,
        "The other sons are Chesed, Hazo, Pildash, Jidlaph, and Bethuel.",
    );
    world.born("Rebekah", "Rebekah", &["Bethuel"]);
    t.note(
        23,
        "Bethuel fathers Rebekah. These are Milcah's eight sons by Nahor.",
    );
    world.born("Reumah", "Reumah", &[]);
    for child in ["Tebah", "Gaham", "Tahash", "Maacah"] {
        world.born(child, child, &["Nahor (younger)", "Reumah"]);
    }
    t.note(
        24,
        "Nahor's concubine Reumah also bears Tebah, Gaham, Tahash, and Maacah.",
    );
}
