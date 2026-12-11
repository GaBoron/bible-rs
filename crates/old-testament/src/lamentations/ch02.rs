use crate::{Trace, World};
use bible_core::poetry::{PoemLine, PoemVerse, trace_poem};

pub fn run(_: &mut World, t: &mut Trace) {
    // Voices of lament do not enact historical state transitions.
    trace_poem(VERSES, t);
}

// Pinned public-domain WEB: verse numbering, q1/q2 and explicit blank lines.
const VERSES: &[PoemVerse] = &[
    PoemVerse { number: 1, lines: &[
        PoemLine::main("How has the Lord covered the daughter of Zion with a cloud in his anger!", false),
        PoemLine::continuation("He has cast the beauty of Israel down from heaven to the earth,", false),
        PoemLine::continuation("and hasn’t remembered his footstool in the day of his anger.", false),
    ] },
    PoemVerse { number: 2, lines: &[
        PoemLine::main("The Lord has swallowed up all the dwellings of Jacob", true),
        PoemLine::continuation("without pity.", false),
        PoemLine::main("He has thrown down in his wrath the strongholds of the daughter of Judah.", false),
        PoemLine::continuation("He has brought them down to the ground.", false),
        PoemLine::continuation("He has profaned the kingdom and its princes.", false),
    ] },
    PoemVerse { number: 3, lines: &[
        PoemLine::main("He has cut off all the horn of Israel in fierce anger.", true),
        PoemLine::continuation("He has drawn back his right hand from before the enemy.", false),
        PoemLine::main("He has burned up Jacob like a flaming fire,", false),
        PoemLine::continuation("which devours all around.", false),
    ] },
    PoemVerse { number: 4, lines: &[
        PoemLine::main("He has bent his bow like an enemy.", true),
        PoemLine::continuation("He has stood with his right hand as an adversary.", false),
        PoemLine::main("He has killed all that were pleasant to the eye.", false),
        PoemLine::continuation("In the tent of the daughter of Zion, he has poured out his wrath like fire.", false),
    ] },
    PoemVerse { number: 5, lines: &[
        PoemLine::main("The Lord has become as an enemy.", true),
        PoemLine::continuation("He has swallowed up Israel.", false),
        PoemLine::main("He has swallowed up all her palaces.", false),
        PoemLine::continuation("He has destroyed his strongholds.", false),
        PoemLine::continuation("He has multiplied mourning and lamentation in the daughter of Judah.", false),
    ] },
    PoemVerse { number: 6, lines: &[
        PoemLine::main("He has violently taken away his tabernacle,", true),
        PoemLine::continuation("as if it were a garden.", false),
        PoemLine::main("He has destroyed his place of assembly.", false),
        PoemLine::continuation("The LORD has caused solemn assembly and Sabbath to be forgotten in Zion.", false),
        PoemLine::continuation("In the indignation of his anger, he has despised the king and the priest.", false),
    ] },
    PoemVerse { number: 7, lines: &[
        PoemLine::main("The Lord has cast off his altar.", true),
        PoemLine::continuation("He has abhorred his sanctuary.", false),
        PoemLine::main("He has given the walls of her palaces into the hand of the enemy.", false),
        PoemLine::continuation("They have made a noise in the LORD’s house,", false),
        PoemLine::continuation("as in the day of a solemn assembly.", false),
    ] },
    PoemVerse { number: 8, lines: &[
        PoemLine::main("The LORD has purposed to destroy the wall of the daughter of Zion.", true),
        PoemLine::continuation("He has stretched out the line.", false),
        PoemLine::continuation("He has not withdrawn his hand from destroying;", false),
        PoemLine::main("He has made the rampart and wall lament.", false),
        PoemLine::continuation("They languish together.", false),
    ] },
    PoemVerse { number: 9, lines: &[
        PoemLine::main("Her gates have sunk into the ground.", true),
        PoemLine::continuation("He has destroyed and broken her bars.", false),
        PoemLine::main("Her king and her princes are among the nations where the law is not.", false),
        PoemLine::continuation("Yes, her prophets find no vision from the LORD.", false),
    ] },
    PoemVerse { number: 10, lines: &[
        PoemLine::main("The elders of the daughter of Zion sit on the ground.", true),
        PoemLine::continuation("They keep silence.", false),
        PoemLine::main("They have cast up dust on their heads.", false),
        PoemLine::continuation("They have clothed themselves with sackcloth.", false),
        PoemLine::continuation("The virgins of Jerusalem hang down their heads to the ground.", false),
    ] },
    PoemVerse { number: 11, lines: &[
        PoemLine::main("My eyes fail with tears.", true),
        PoemLine::continuation("My heart is troubled.", false),
        PoemLine::main("My bile is poured on the earth,", false),
        PoemLine::continuation("because of the destruction of the daughter of my people,", false),
        PoemLine::continuation("because the young children and the infants swoon in the streets of the city.", false),
    ] },
    PoemVerse { number: 12, lines: &[
        PoemLine::main("They ask their mothers,", true),
        PoemLine::continuation("“Where is grain and wine?”", false),
        PoemLine::continuation("when they swoon as the wounded in the streets of the city,", false),
        PoemLine::continuation("when their soul is poured out into their mothers’ bosom.", false),
    ] },
    PoemVerse { number: 13, lines: &[
        PoemLine::main("What shall I testify to you?", true),
        PoemLine::continuation("What shall I liken to you, daughter of Jerusalem?", false),
        PoemLine::main("What shall I compare to you,", false),
        PoemLine::continuation("that I may comfort you, virgin daughter of Zion?", false),
        PoemLine::main("For your breach is as big as the sea.", false),
        PoemLine::continuation("Who can heal you?", false),
    ] },
    PoemVerse { number: 14, lines: &[
        PoemLine::main("Your prophets have seen false and foolish visions for you.", true),
        PoemLine::continuation("They have not uncovered your iniquity,", false),
        PoemLine::continuation("to reverse your captivity,", false),
        PoemLine::continuation("but have seen for you false revelations and causes of banishment.", false),
    ] },
    PoemVerse { number: 15, lines: &[
        PoemLine::main("All that pass by clap their hands at you.", true),
        PoemLine::continuation("They hiss and wag their head at the daughter of Jerusalem, saying,", false),
        PoemLine::main("“Is this the city that men called ‘The perfection of beauty,", false),
        PoemLine::continuation("the joy of the whole earth’?”", false),
    ] },
    PoemVerse { number: 16, lines: &[
        PoemLine::main("All your enemies have opened their mouth wide against you.", true),
        PoemLine::continuation("They hiss and gnash their teeth.", false),
        PoemLine::continuation("They say, “We have swallowed her up.", false),
        PoemLine::main("Certainly this is the day that we looked for.", false),
        PoemLine::continuation("We have found it.", false),
        PoemLine::continuation("We have seen it.”", false),
    ] },
    PoemVerse { number: 17, lines: &[
        PoemLine::main("The LORD has done that which he planned.", true),
        PoemLine::continuation("He has fulfilled his word that he commanded in the days of old.", false),
        PoemLine::main("He has thrown down,", false),
        PoemLine::continuation("and has not pitied.", false),
        PoemLine::main("He has caused the enemy to rejoice over you.", false),
        PoemLine::continuation("He has exalted the horn of your adversaries.", false),
    ] },
    PoemVerse { number: 18, lines: &[
        PoemLine::main("Their heart cried to the Lord.", true),
        PoemLine::continuation("O wall of the daughter of Zion,", false),
        PoemLine::continuation("let tears run down like a river day and night.", false),
        PoemLine::main("Give yourself no relief.", false),
        PoemLine::continuation("Don’t let your eyes rest.", false),
    ] },
    PoemVerse { number: 19, lines: &[
        PoemLine::main("Arise, cry out in the night,", true),
        PoemLine::continuation("at the beginning of the watches!", false),
        PoemLine::main("Pour out your heart like water before the face of the Lord.", false),
        PoemLine::continuation("Lift up your hands toward him for the life of your young children,", false),
        PoemLine::continuation("who faint for hunger at the head of every street.", false),
    ] },
    PoemVerse { number: 20, lines: &[
        PoemLine::main("“Look, LORD, and see to whom you have done thus!", true),
        PoemLine::continuation("Should the women eat their offspring,", false),
        PoemLine::continuation("the children that they held and bounced on their knees?", false),
        PoemLine::continuation("Should the priest and the prophet be killed in the sanctuary of the Lord?", false),
    ] },
    PoemVerse { number: 21, lines: &[
        PoemLine::main("“The youth and the old man lie on the ground in the streets.", true),
        PoemLine::continuation("My virgins and my young men have fallen by the sword.", false),
        PoemLine::main("You have killed them in the day of your anger.", false),
        PoemLine::continuation("You have slaughtered, and not pitied.", false),
    ] },
    PoemVerse { number: 22, lines: &[
        PoemLine::main("“You have called, as in the day of a solemn assembly, my terrors on every side.", true),
        PoemLine::continuation("There was no one that escaped or remained in the day of the LORD’s anger.", false),
        PoemLine::continuation("My enemy has consumed those whom I have cared for and brought up.”", false),
    ] },
];
