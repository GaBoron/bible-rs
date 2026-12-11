use crate::world::Clothing;
use crate::{Trace, Tree, World};

pub fn run(world: &mut World, trace: &mut Trace) {
    trace.note(1, "The serpent, the craftiest of the field animals, asks the woman whether God really forbade every tree.");
    trace.note(2, "The woman says they may eat fruit from the garden.");
    trace.note(3, "She names the exception in the middle, and says they are not to eat or touch it lest they die.");
    trace.note(4, "The serpent denies that they will die.");
    trace.note(
        5,
        "The serpent says their eyes will open and they will be like God, knowing good and evil.",
    );

    // 3:6 is a violation of the rule introduced in 2:17, not a change to it.
    assert!(!world.eden.allows(Tree::Knowledge));
    for id in ["Eve", "Adam"] {
        assert_eq!(world.person(id).unwrap().place, Some("Eden"));
        world.person_mut(id).knows_good_and_evil = true;
    }
    trace.note(6, "Seeing food, beauty, and the promise of wisdom, the woman eats and also gives the fruit to her husband, who eats.");
    for id in ["Adam", "Eve"] {
        let person = world.person_mut(id);
        if person.knows_good_and_evil {
            person.clothing = Clothing::FigLeaves;
        }
    }
    trace.note(
        7,
        "Their eyes open. They know they are naked and sew fig leaves into coverings.",
    );
    trace.note(8, "Hearing the LORD God walking in the garden in the cool of the day, both hide among the trees.");
    trace.note(9, "The LORD God calls to the man: Where are you?");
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
    world.cursed_ground.insert("Adam");
    trace.note(17, "Because the man listened to his wife and ate, the ground is cursed, and he will eat from it with labor all his days.");
    trace.note(18, "The ground will bring forth thorns and thistles, and the man will eat the plants of the field.");
    trace.note(19, "He will eat bread by his sweat until he returns to the ground: taken from dust, to dust he will return.");

    world.rename("Eve", "Eve");
    trace.note(
        20,
        format!(
            "The man names his wife {} because she is to be the mother of all the living.",
            world.person("Eve").unwrap().name
        ),
    );
    for id in ["Adam", "Eve"] {
        world.person_mut(id).clothing = Clothing::Skins;
    }
    trace.note(
        21,
        "The LORD God makes garments of skins and clothes them both.",
    );

    assert!(world.eden.allows(Tree::Life));
    trace.note(22, "God says the man now knows good and evil like one of them, and must not take from the tree of life and live forever.");
    world.relocate(&["Adam", "Eve"], "Outside Eden");
    world.eden.gardener = None;
    trace.note(
        23,
        "The LORD God sends the man out of Eden to cultivate the ground from which he was taken.",
    );
    world.eden.east_guard = true;
    assert!(!world.eden.allows(Tree::Life));
    trace.note(24, "Cherubim and a flame of a sword turning every way guard the way to the tree of life east of Eden.");
}
