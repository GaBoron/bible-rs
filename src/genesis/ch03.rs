use super::ch02::{self, Eden, Location, Tree};
use crate::Trace;

#[derive(PartialEq, Eq, Debug)]
enum Clothing {
    None,
    FigLeaves,
    Skins,
}

struct Pair {
    has_eaten: bool,
    clothing: Clothing,
    hiding: bool,
    name: Option<&'static str>,
}

fn enact(eden: &mut Eden, pair: &mut Pair, trace: &mut Trace) {
    trace.note(1, "The serpent, the craftiest of the field animals, asks the woman whether God really forbade every tree.");
    trace.note(2, "The woman says they may eat fruit from the garden.");
    trace.note(3, "She names the exception in the middle, and says they are not to eat or touch it lest they die.");
    trace.note(4, "The serpent denies that they will die.");
    trace.note(
        5,
        "The serpent says their eyes will open and they will be like God, knowing good and evil.",
    );

    // 3:6 is a violation of the rule introduced in 2:17, not a change to it.
    assert!(!eden.allows(Tree::Knowledge) && eden.location == Location::Garden);
    pair.has_eaten = true;
    trace.note(6, "Seeing food, beauty, and the promise of wisdom, the woman eats and also gives the fruit to her husband, who eats.");
    if pair.has_eaten {
        pair.clothing = Clothing::FigLeaves;
    }
    trace.note(
        7,
        "Their eyes open. They know they are naked and sew fig leaves into coverings.",
    );
    pair.hiding = true;
    trace.note(8, "Hearing the LORD God walking in the garden in the cool of the day, both hide among the trees.");
    trace.note(9, "The LORD God calls to the man: Where are you?");
    assert!(pair.hiding);
    trace.note(
        10,
        "The man answers that he heard God, was afraid because he was naked, and hid.",
    );
    trace.note(
        11,
        "God asks who told him he was naked and whether he ate from the forbidden tree.",
    );
    trace.note(
        12,
        "The man says that the woman God gave him handed him the fruit and he ate.",
    );
    trace.note(13, "God asks the woman what she has done. She answers that the serpent deceived her and she ate.");

    // 3:14–19 is rendered as pronounced judgment; no consequence is simulated
    // ahead of the narrative (for instance, the man does not die in this scene).
    trace.note(14, "The LORD God curses the serpent above the animals: it will go on its belly and eat dust all its life.");
    trace.note(15, "Hostility will lie between the serpent and the woman and between their offspring; head and heel will be struck.");
    trace.note(
        16,
        "God tells the woman of pain in childbirth, desire for her husband, and his rule over her.",
    );
    trace.note(17, "Because the man listened to his wife and ate, the ground is cursed, and he will eat from it with labor all his days.");
    trace.note(18, "The ground will bring forth thorns and thistles, and the man will eat the plants of the field.");
    trace.note(19, "He will eat bread by his sweat until he returns to the ground: taken from dust, to dust he will return.");

    pair.name = Some("Eve");
    trace.note(
        20,
        format!(
            "The man names his wife {} because she is to be the mother of all the living.",
            pair.name.unwrap()
        ),
    );
    pair.clothing = Clothing::Skins;
    trace.note(
        21,
        "The LORD God makes garments of skins and clothes them both.",
    );

    assert!(eden.allows(Tree::Life));
    trace.note(22, "God says the man now knows good and evil like one of them, and must not take from the tree of life and live forever.");
    eden.location = Location::Outside;
    trace.note(
        23,
        "The LORD God sends the man out of Eden to cultivate the ground from which he was taken.",
    );
    eden.guard_at_east = true;
    assert!(!eden.allows(Tree::Life));
    trace.note(24, "Cherubim and a flame of a sword turning every way guard the way to the tree of life east of Eden.");
}

fn initial_state() -> (Eden, Pair) {
    // Reuse the end state of chapter 2, without printing its verses again.
    (
        ch02::setup(&mut Trace::default()),
        Pair {
            has_eaten: false,
            clothing: Clothing::None,
            hiding: false,
            name: None,
        },
    )
}

pub fn run() -> Trace {
    let (mut eden, mut pair) = initial_state();
    let mut trace = Trace::default();
    enact(&mut eden, &mut pair, &mut trace);
    trace
}

#[test]
fn the_fall_changes_access_to_the_tree_of_life() {
    let (mut eden, mut pair) = initial_state();
    assert!(eden.allows(Tree::Life));
    enact(&mut eden, &mut pair, &mut Trace::default());
    assert!(pair.has_eaten);
    assert_eq!(pair.clothing, Clothing::Skins);
    assert_eq!(pair.name, Some("Eve"));
    assert_eq!(eden.location, Location::Outside);
    assert!(!eden.allows(Tree::Life));
}
