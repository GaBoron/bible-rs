use crate::{Trace, World};
use bible_core::poetry::{PoemLine, PoemVerse, trace_poem};

pub fn run(_: &mut World, t: &mut Trace) {
    // Voices of lament do not enact historical state transitions.
    trace_poem(VERSES, t);
}

// Pinned public-domain WEB: verse numbering, q1/q2 and explicit blank lines.
const VERSES: &[PoemVerse] = &[
    PoemVerse { number: 1, lines: &[
        PoemLine::main("How the gold has become dim!", false),
        PoemLine::continuation("The most pure gold has changed!", false),
        PoemLine::main("The stones of the sanctuary are poured out", false),
        PoemLine::continuation("at the head of every street.", false),
    ] },
    PoemVerse { number: 2, lines: &[
        PoemLine::main("The precious sons of Zion,", true),
        PoemLine::continuation("comparable to fine gold,", false),
        PoemLine::main("how they are esteemed as earthen pitchers,", false),
        PoemLine::continuation("the work of the hands of the potter!", false),
    ] },
    PoemVerse { number: 3, lines: &[
        PoemLine::main("Even the jackals offer their breast.", true),
        PoemLine::continuation("They nurse their young ones.", false),
        PoemLine::main("But the daughter of my people has become cruel,", false),
        PoemLine::continuation("like the ostriches in the wilderness.", false),
    ] },
    PoemVerse { number: 4, lines: &[
        PoemLine::main("The tongue of the nursing child clings to the roof of his mouth for thirst.", true),
        PoemLine::continuation("The young children ask for bread,", false),
        PoemLine::continuation("and no one breaks it for them.", false),
    ] },
    PoemVerse { number: 5, lines: &[
        PoemLine::main("Those who ate delicacies are desolate in the streets.", true),
        PoemLine::continuation("Those who were brought up in purple embrace dunghills.", false),
    ] },
    PoemVerse { number: 6, lines: &[
        PoemLine::main("For the iniquity of the daughter of my people is greater than the sin of Sodom,", true),
        PoemLine::continuation("which was overthrown as in a moment.", false),
        PoemLine::continuation("No hands were laid on her.", false),
    ] },
    PoemVerse { number: 7, lines: &[
        PoemLine::main("Her nobles were purer than snow.", true),
        PoemLine::continuation("They were whiter than milk.", false),
        PoemLine::main("They were more ruddy in body than rubies.", false),
        PoemLine::continuation("Their polishing was like sapphire.", false),
    ] },
    PoemVerse { number: 8, lines: &[
        PoemLine::main("Their appearance is blacker than a coal.", true),
        PoemLine::continuation("They are not known in the streets.", false),
        PoemLine::main("Their skin clings to their bones.", false),
        PoemLine::continuation("It is withered.", false),
        PoemLine::continuation("It has become like wood.", false),
    ] },
    PoemVerse { number: 9, lines: &[
        PoemLine::main("Those who are killed with the sword are better than those who are killed with hunger;", true),
        PoemLine::continuation("for these pine away, stricken through,", false),
        PoemLine::continuation("for lack of the fruits of the field.", false),
    ] },
    PoemVerse { number: 10, lines: &[
        PoemLine::main("The hands of the pitiful women have boiled their own children.", true),
        PoemLine::continuation("They were their food in the destruction of the daughter of my people.", false),
    ] },
    PoemVerse { number: 11, lines: &[
        PoemLine::main("The LORD has accomplished his wrath.", true),
        PoemLine::continuation("He has poured out his fierce anger.", false),
        PoemLine::main("He has kindled a fire in Zion,", false),
        PoemLine::continuation("which has devoured its foundations.", false),
    ] },
    PoemVerse { number: 12, lines: &[
        PoemLine::main("The kings of the earth didn’t believe,", true),
        PoemLine::continuation("neither did all the inhabitants of the world,", false),
        PoemLine::continuation("that the adversary and the enemy would enter into the gates of Jerusalem.", false),
    ] },
    PoemVerse { number: 13, lines: &[
        PoemLine::main("It is because of the sins of her prophets", true),
        PoemLine::continuation("and the iniquities of her priests,", false),
        PoemLine::continuation("that have shed the blood of the just in the middle of her.", false),
    ] },
    PoemVerse { number: 14, lines: &[
        PoemLine::main("They wander as blind men in the streets.", true),
        PoemLine::continuation("They are polluted with blood,", false),
        PoemLine::continuation("So that men can’t touch their garments.", false),
    ] },
    PoemVerse { number: 15, lines: &[
        PoemLine::main("“Go away!” they cried to them.", true),
        PoemLine::continuation("“Unclean! Go away! Go away! Don’t touch!”", false),
        PoemLine::main("When they fled away and wandered, men said among the nations,", false),
        PoemLine::continuation("“They can’t live here any more.”", false),
    ] },
    PoemVerse { number: 16, lines: &[
        PoemLine::main("The LORD’s anger has scattered them.", true),
        PoemLine::continuation("He will not pay attention to them any more.", false),
        PoemLine::main("They didn’t respect the persons of the priests.", false),
        PoemLine::continuation("They didn’t favor the elders.", false),
    ] },
    PoemVerse { number: 17, lines: &[
        PoemLine::main("Our eyes still fail,", true),
        PoemLine::continuation("looking in vain for our help.", false),
        PoemLine::continuation("In our watching we have watched for a nation that could not save.", false),
    ] },
    PoemVerse { number: 18, lines: &[
        PoemLine::main("They hunt our steps,", true),
        PoemLine::continuation("so that we can’t go in our streets.", false),
        PoemLine::main("Our end is near.", false),
        PoemLine::continuation("Our days are fulfilled,", false),
        PoemLine::continuation("for our end has come.", false),
    ] },
    PoemVerse { number: 19, lines: &[
        PoemLine::main("Our pursuers were swifter than the eagles of the sky.", true),
        PoemLine::continuation("They chased us on the mountains.", false),
        PoemLine::continuation("They set an ambush for us in the wilderness.", false),
    ] },
    PoemVerse { number: 20, lines: &[
        PoemLine::main("The breath of our nostrils,", true),
        PoemLine::continuation("the anointed of the LORD,", false),
        PoemLine::continuation("was taken in their pits;", false),
        PoemLine::main("of whom we said,", false),
        PoemLine::continuation("under his shadow we will live among the nations.", false),
    ] },
    PoemVerse { number: 21, lines: &[
        PoemLine::main("Rejoice and be glad, daughter of Edom,", true),
        PoemLine::continuation("who dwells in the land of Uz.", false),
        PoemLine::main("The cup will pass through to you also.", false),
        PoemLine::continuation("You will be drunken,", false),
        PoemLine::continuation("and will make yourself naked.", false),
    ] },
    PoemVerse { number: 22, lines: &[
        PoemLine::main("The punishment of your iniquity is accomplished, daughter of Zion.", true),
        PoemLine::continuation("He will no more carry you away into captivity.", false),
        PoemLine::main("He will visit your iniquity, daughter of Edom.", false),
        PoemLine::continuation("He will uncover your sins.", false),
    ] },
];
