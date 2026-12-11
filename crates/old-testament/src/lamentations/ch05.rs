use crate::{Trace, World};
use bible_core::poetry::{PoemLine, PoemVerse, trace_poem};

pub fn run(_: &mut World, t: &mut Trace) {
    // Voices of lament do not enact historical state transitions.
    trace_poem(VERSES, t);
}

// Pinned public-domain WEB: verse numbering, q1/q2 and explicit blank lines.
const VERSES: &[PoemVerse] = &[
    PoemVerse { number: 1, lines: &[
        PoemLine::main("Remember, LORD, what has come on us.", false),
        PoemLine::continuation("Look, and see our reproach.", false),
    ] },
    PoemVerse { number: 2, lines: &[
        PoemLine::main("Our inheritance has been turned over to strangers,", false),
        PoemLine::continuation("our houses to aliens.", false),
    ] },
    PoemVerse { number: 3, lines: &[
        PoemLine::main("We are orphans and fatherless.", false),
        PoemLine::continuation("Our mothers are as widows.", false),
    ] },
    PoemVerse { number: 4, lines: &[
        PoemLine::main("We must pay for water to drink.", false),
        PoemLine::continuation("Our wood is sold to us.", false),
    ] },
    PoemVerse { number: 5, lines: &[
        PoemLine::main("Our pursuers are on our necks.", false),
        PoemLine::continuation("We are weary, and have no rest.", false),
    ] },
    PoemVerse { number: 6, lines: &[
        PoemLine::main("We have given our hands to the Egyptians,", false),
        PoemLine::continuation("and to the Assyrians, to be satisfied with bread.", false),
    ] },
    PoemVerse { number: 7, lines: &[
        PoemLine::main("Our fathers sinned, and are no more.", false),
        PoemLine::continuation("We have borne their iniquities.", false),
    ] },
    PoemVerse { number: 8, lines: &[
        PoemLine::main("Servants rule over us.", false),
        PoemLine::continuation("There is no one to deliver us out of their hand.", false),
    ] },
    PoemVerse { number: 9, lines: &[
        PoemLine::main("We get our bread at the peril of our lives,", false),
        PoemLine::continuation("because of the sword in the wilderness.", false),
    ] },
    PoemVerse { number: 10, lines: &[
        PoemLine::main("Our skin is black like an oven,", false),
        PoemLine::continuation("because of the burning heat of famine.", false),
    ] },
    PoemVerse { number: 11, lines: &[
        PoemLine::main("They ravished the women in Zion,", false),
        PoemLine::continuation("the virgins in the cities of Judah.", false),
    ] },
    PoemVerse { number: 12, lines: &[
        PoemLine::main("Princes were hanged up by their hands.", false),
        PoemLine::continuation("The faces of elders were not honored.", false),
    ] },
    PoemVerse { number: 13, lines: &[
        PoemLine::main("The young men carry millstones.", false),
        PoemLine::continuation("The children stumbled under loads of wood.", false),
    ] },
    PoemVerse { number: 14, lines: &[
        PoemLine::main("The elders have ceased from the gate,", false),
        PoemLine::continuation("and the young men from their music.", false),
    ] },
    PoemVerse { number: 15, lines: &[
        PoemLine::main("The joy of our heart has ceased.", false),
        PoemLine::continuation("Our dance is turned into mourning.", false),
    ] },
    PoemVerse { number: 16, lines: &[
        PoemLine::main("The crown has fallen from our head.", false),
        PoemLine::continuation("Woe to us, for we have sinned!", false),
    ] },
    PoemVerse { number: 17, lines: &[
        PoemLine::main("For this our heart is faint.", false),
        PoemLine::continuation("For these things our eyes are dim:", false),
    ] },
    PoemVerse { number: 18, lines: &[
        PoemLine::main("for the mountain of Zion, which is desolate.", false),
        PoemLine::continuation("The foxes walk on it.", false),
    ] },
    PoemVerse { number: 19, lines: &[
        PoemLine::main("You, LORD, remain forever.", true),
        PoemLine::continuation("Your throne is from generation to generation.", false),
    ] },
    PoemVerse { number: 20, lines: &[
        PoemLine::main("Why do you forget us forever,", false),
        PoemLine::continuation("and forsake us for so long a time?", false),
    ] },
    PoemVerse { number: 21, lines: &[
        PoemLine::main("Turn us to yourself, LORD, and we will be turned.", false),
        PoemLine::continuation("Renew our days as of old.", false),
    ] },
    PoemVerse { number: 22, lines: &[
        PoemLine::main("But you have utterly rejected us.", false),
        PoemLine::continuation("You are very angry against us.", false),
    ] },
];
