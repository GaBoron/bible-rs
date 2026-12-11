use crate::{Trace, World};
use bible_core::poetry::{PoemLine, PoemVerse, trace_poem};

pub fn run(_: &mut World, t: &mut Trace) {
    // Voices of lament do not enact historical state transitions.
    trace_poem(VERSES, t);
}

// Pinned public-domain WEB: verse numbering, q1/q2 and explicit blank lines.
const VERSES: &[PoemVerse] = &[
    PoemVerse { number: 1, lines: &[
        PoemLine::main("I am the man who has seen affliction", false),
        PoemLine::continuation("by the rod of his wrath.", false),
    ] },
    PoemVerse { number: 2, lines: &[
        PoemLine::main("He has led me and caused me to walk in darkness,", false),
        PoemLine::continuation("and not in light.", false),
    ] },
    PoemVerse { number: 3, lines: &[
        PoemLine::main("Surely he turns his hand against me", false),
        PoemLine::continuation("again and again all day long.", false),
    ] },
    PoemVerse { number: 4, lines: &[
        PoemLine::main("He has made my flesh and my skin old.", true),
        PoemLine::continuation("He has broken my bones.", false),
    ] },
    PoemVerse { number: 5, lines: &[
        PoemLine::main("He has built against me,", false),
        PoemLine::continuation("and surrounded me with bitterness and hardship.", false),
    ] },
    PoemVerse { number: 6, lines: &[
        PoemLine::main("He has made me dwell in dark places,", false),
        PoemLine::continuation("as those who have been long dead.", false),
    ] },
    PoemVerse { number: 7, lines: &[
        PoemLine::main("He has walled me about, so that I can’t go out.", true),
        PoemLine::continuation("He has made my chain heavy.", false),
    ] },
    PoemVerse { number: 8, lines: &[
        PoemLine::main("Yes, when I cry, and call for help,", false),
        PoemLine::continuation("he shuts out my prayer.", false),
    ] },
    PoemVerse { number: 9, lines: &[
        PoemLine::main("He has walled up my ways with cut stone.", false),
        PoemLine::continuation("He has made my paths crooked.", false),
    ] },
    PoemVerse { number: 10, lines: &[
        PoemLine::main("He is to me as a bear lying in wait,", true),
        PoemLine::continuation("as a lion in hiding.", false),
    ] },
    PoemVerse { number: 11, lines: &[
        PoemLine::main("He has turned away my path,", false),
        PoemLine::continuation("and pulled me in pieces.", false),
        PoemLine::continuation("He has made me desolate.", false),
    ] },
    PoemVerse { number: 12, lines: &[
        PoemLine::main("He has bent his bow,", false),
        PoemLine::continuation("and set me as a mark for the arrow.", false),
    ] },
    PoemVerse { number: 13, lines: &[
        PoemLine::main("He has caused the shafts of his quiver to enter into my kidneys.", true),
    ] },
    PoemVerse { number: 14, lines: &[
        PoemLine::continuation("I have become a derision to all my people,", false),
        PoemLine::continuation("and their song all day long.", false),
    ] },
    PoemVerse { number: 15, lines: &[
        PoemLine::main("He has filled me with bitterness.", false),
        PoemLine::continuation("He has stuffed me with wormwood.", false),
    ] },
    PoemVerse { number: 16, lines: &[
        PoemLine::main("He has also broken my teeth with gravel.", true),
        PoemLine::continuation("He has covered me with ashes.", false),
    ] },
    PoemVerse { number: 17, lines: &[
        PoemLine::main("You have removed my soul far away from peace.", false),
        PoemLine::continuation("I forgot prosperity.", false),
    ] },
    PoemVerse { number: 18, lines: &[
        PoemLine::main("I said, “My strength has perished,", false),
        PoemLine::continuation("along with my expectation from the LORD.”", false),
    ] },
    PoemVerse { number: 19, lines: &[
        PoemLine::main("Remember my affliction and my misery,", true),
        PoemLine::continuation("the wormwood and the bitterness.", false),
    ] },
    PoemVerse { number: 20, lines: &[
        PoemLine::main("My soul still remembers them,", false),
        PoemLine::continuation("and is bowed down within me.", false),
    ] },
    PoemVerse { number: 21, lines: &[
        PoemLine::main("This I recall to my mind;", false),
        PoemLine::continuation("therefore I have hope.", false),
    ] },
    PoemVerse { number: 22, lines: &[
        PoemLine::main("It is because of the LORD’s loving kindnesses that we are not consumed,", true),
        PoemLine::continuation("because his mercies don’t fail.", false),
    ] },
    PoemVerse { number: 23, lines: &[
        PoemLine::main("They are new every morning.", false),
        PoemLine::continuation("Great is your faithfulness.", false),
    ] },
    PoemVerse { number: 24, lines: &[
        PoemLine::main("“The LORD is my portion,” says my soul.", false),
        PoemLine::continuation("“Therefore I will hope in him.”", false),
    ] },
    PoemVerse { number: 25, lines: &[
        PoemLine::main("The LORD is good to those who wait for him,", true),
        PoemLine::continuation("to the soul who seeks him.", false),
    ] },
    PoemVerse { number: 26, lines: &[
        PoemLine::main("It is good that a man should hope", false),
        PoemLine::continuation("and quietly wait for the salvation of the LORD.", false),
    ] },
    PoemVerse { number: 27, lines: &[
        PoemLine::continuation("It is good for a man that he bear the yoke in his youth.", false),
    ] },
    PoemVerse { number: 28, lines: &[
        PoemLine::main("Let him sit alone and keep silence,", true),
        PoemLine::continuation("because he has laid it on him.", false),
    ] },
    PoemVerse { number: 29, lines: &[
        PoemLine::main("Let him put his mouth in the dust,", false),
        PoemLine::continuation("if it is so that there may be hope.", false),
    ] },
    PoemVerse { number: 30, lines: &[
        PoemLine::main("Let him give his cheek to him who strikes him.", false),
        PoemLine::continuation("Let him be filled full of reproach.", false),
    ] },
    PoemVerse { number: 31, lines: &[
        PoemLine::main("For the Lord will not cast off forever.", true),
    ] },
    PoemVerse { number: 32, lines: &[
        PoemLine::continuation("For though he causes grief,", false),
        PoemLine::continuation("yet he will have compassion according to the multitude of his loving kindnesses.", false),
    ] },
    PoemVerse { number: 33, lines: &[
        PoemLine::main("For he does not afflict willingly,", false),
        PoemLine::continuation("nor grieve the children of men.", false),
    ] },
    PoemVerse { number: 34, lines: &[
        PoemLine::main("To crush under foot all the prisoners of the earth,", true),
    ] },
    PoemVerse { number: 35, lines: &[
        PoemLine::continuation("to turn away the right of a man before the face of the Most High,", false),
    ] },
    PoemVerse { number: 36, lines: &[
        PoemLine::continuation("to subvert a man in his cause, the Lord doesn’t approve.", false),
    ] },
    PoemVerse { number: 37, lines: &[
        PoemLine::main("Who is he who says, and it comes to pass,", true),
        PoemLine::continuation("when the Lord doesn’t command it?", false),
    ] },
    PoemVerse { number: 38, lines: &[
        PoemLine::main("Doesn’t evil and good come out of the mouth of the Most High?", false),
    ] },
    PoemVerse { number: 39, lines: &[
        PoemLine::continuation("Why should a living man complain,", false),
        PoemLine::continuation("a man for the punishment of his sins?", false),
    ] },
    PoemVerse { number: 40, lines: &[
        PoemLine::main("Let us search and try our ways,", true),
        PoemLine::continuation("and turn again to the LORD.", false),
    ] },
    PoemVerse { number: 41, lines: &[
        PoemLine::main("Let’s lift up our heart with our hands to God in the heavens.", false),
    ] },
    PoemVerse { number: 42, lines: &[
        PoemLine::continuation("“We have transgressed and have rebelled.", false),
        PoemLine::continuation("You have not pardoned.", false),
    ] },
    PoemVerse { number: 43, lines: &[
        PoemLine::main("“You have covered us with anger and pursued us.", true),
        PoemLine::continuation("You have killed.", false),
        PoemLine::continuation("You have not pitied.", false),
    ] },
    PoemVerse { number: 44, lines: &[
        PoemLine::main("You have covered yourself with a cloud,", false),
        PoemLine::continuation("so that no prayer can pass through.", false),
    ] },
    PoemVerse { number: 45, lines: &[
        PoemLine::main("You have made us an off-scouring and refuse", false),
        PoemLine::continuation("in the middle of the peoples.", false),
    ] },
    PoemVerse { number: 46, lines: &[
        PoemLine::main("“All our enemies have opened their mouth wide against us.", true),
    ] },
    PoemVerse { number: 47, lines: &[
        PoemLine::continuation("Terror and the pit have come on us,", false),
        PoemLine::continuation("devastation and destruction.”", false),
    ] },
    PoemVerse { number: 48, lines: &[
        PoemLine::main("My eye runs down with streams of water,", true),
        PoemLine::continuation("for the destruction of the daughter of my people.", false),
    ] },
    PoemVerse { number: 49, lines: &[
        PoemLine::main("My eye pours down", false),
        PoemLine::continuation("and doesn’t cease,", false),
        PoemLine::continuation("without any intermission,", false),
    ] },
    PoemVerse { number: 50, lines: &[
        PoemLine::main("until the LORD looks down,", false),
        PoemLine::continuation("and sees from heaven.", false),
    ] },
    PoemVerse { number: 51, lines: &[
        PoemLine::main("My eye affects my soul,", false),
        PoemLine::continuation("because of all the daughters of my city.", false),
    ] },
    PoemVerse { number: 52, lines: &[
        PoemLine::main("They have chased me relentlessly like a bird,", true),
        PoemLine::continuation("those who are my enemies without cause.", false),
    ] },
    PoemVerse { number: 53, lines: &[
        PoemLine::main("They have cut off my life in the dungeon,", false),
        PoemLine::continuation("and have cast a stone on me.", false),
    ] },
    PoemVerse { number: 54, lines: &[
        PoemLine::main("Waters flowed over my head.", false),
        PoemLine::continuation("I said, “I am cut off.”", false),
    ] },
    PoemVerse { number: 55, lines: &[
        PoemLine::main("I called on your name, LORD,", true),
        PoemLine::continuation("out of the lowest dungeon.", false),
    ] },
    PoemVerse { number: 56, lines: &[
        PoemLine::main("You heard my voice:", false),
        PoemLine::continuation("“Don’t hide your ear from my sighing,", false),
        PoemLine::continuation("and my cry.”", false),
    ] },
    PoemVerse { number: 57, lines: &[
        PoemLine::main("You came near in the day that I called on you.", true),
        PoemLine::continuation("You said, “Don’t be afraid.”", false),
    ] },
    PoemVerse { number: 58, lines: &[
        PoemLine::main("Lord, you have pleaded the causes of my soul.", true),
        PoemLine::continuation("You have redeemed my life.", false),
    ] },
    PoemVerse { number: 59, lines: &[
        PoemLine::main("LORD, you have seen my wrong.", false),
        PoemLine::continuation("Judge my cause.", false),
    ] },
    PoemVerse { number: 60, lines: &[
        PoemLine::main("You have seen all their vengeance", false),
        PoemLine::continuation("and all their plans against me.", false),
    ] },
    PoemVerse { number: 61, lines: &[
        PoemLine::main("You have heard their reproach, LORD,", true),
        PoemLine::continuation("and all their plans against me,", false),
    ] },
    PoemVerse { number: 62, lines: &[
        PoemLine::main("the lips of those that rose up against me,", false),
        PoemLine::continuation("and their plots against me all day long.", false),
    ] },
    PoemVerse { number: 63, lines: &[
        PoemLine::main("You see their sitting down and their rising up.", false),
        PoemLine::continuation("I am their song.", false),
    ] },
    PoemVerse { number: 64, lines: &[
        PoemLine::main("You will pay them back, LORD,", true),
        PoemLine::continuation("according to the work of their hands.", false),
    ] },
    PoemVerse { number: 65, lines: &[
        PoemLine::main("You will give them hardness of heart,", false),
        PoemLine::continuation("your curse to them.", false),
    ] },
    PoemVerse { number: 66, lines: &[
        PoemLine::main("You will pursue them in anger,", false),
        PoemLine::continuation("and destroy them from under the heavens of the LORD.", false),
    ] },
];
