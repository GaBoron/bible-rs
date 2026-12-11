use crate::{Trace, World};
use bible_core::poetry::{PoemLine, PoemVerse, trace_poem};

pub fn run(_: &mut World, t: &mut Trace) {
    // Voices of lament do not enact historical state transitions.
    trace_poem(VERSES, t);
}

// Pinned public-domain WEB: verse numbering, q1/q2 and explicit blank lines.
const VERSES: &[PoemVerse] = &[
    PoemVerse { number: 1, lines: &[
        PoemLine::main("How the city sits solitary,", false),
        PoemLine::continuation("that was full of people!", false),
        PoemLine::main("She has become as a widow,", false),
        PoemLine::continuation("who was great among the nations!", false),
        PoemLine::main("She who was a princess among the provinces", false),
        PoemLine::continuation("has become a slave!", false),
    ] },
    PoemVerse { number: 2, lines: &[
        PoemLine::main("She weeps bitterly in the night.", true),
        PoemLine::continuation("Her tears are on her cheeks.", false),
        PoemLine::main("Among all her lovers", false),
        PoemLine::continuation("she has no one to comfort her.", false),
        PoemLine::main("All her friends have dealt treacherously with her.", false),
        PoemLine::continuation("They have become her enemies.", false),
    ] },
    PoemVerse { number: 3, lines: &[
        PoemLine::main("Judah has gone into captivity because of affliction", true),
        PoemLine::continuation("and because of great servitude.", false),
        PoemLine::main("She dwells among the nations.", false),
        PoemLine::continuation("She finds no rest.", false),
        PoemLine::continuation("All her persecutors overtook her in her distress.", false),
    ] },
    PoemVerse { number: 4, lines: &[
        PoemLine::main("The roads to Zion mourn,", true),
        PoemLine::continuation("because no one comes to the solemn assembly.", false),
        PoemLine::main("All her gates are desolate.", false),
        PoemLine::continuation("Her priests sigh.", false),
        PoemLine::main("Her virgins are afflicted,", false),
        PoemLine::continuation("and she herself is in bitterness.", false),
    ] },
    PoemVerse { number: 5, lines: &[
        PoemLine::main("Her adversaries have become the head.", true),
        PoemLine::continuation("Her enemies prosper;", false),
        PoemLine::main("for the LORD has afflicted her for the multitude of her transgressions.", false),
        PoemLine::continuation("Her young children have gone into captivity before the adversary.", false),
    ] },
    PoemVerse { number: 6, lines: &[
        PoemLine::main("All majesty has departed from the daughter of Zion.", true),
        PoemLine::continuation("Her princes have become like deer that find no pasture.", false),
        PoemLine::continuation("They have gone without strength before the pursuer.", false),
    ] },
    PoemVerse { number: 7, lines: &[
        PoemLine::main("Jerusalem remembers in the days of her affliction and of her miseries", true),
        PoemLine::continuation("all her pleasant things that were from the days of old;", false),
        PoemLine::main("when her people fell into the hand of the adversary,", false),
        PoemLine::continuation("and no one helped her.", false),
        PoemLine::main("The adversaries saw her.", false),
        PoemLine::continuation("They mocked at her desolations.", false),
    ] },
    PoemVerse { number: 8, lines: &[
        PoemLine::main("Jerusalem has grievously sinned.", true),
        PoemLine::continuation("Therefore she has become unclean.", false),
        PoemLine::main("All who honored her despise her,", false),
        PoemLine::continuation("because they have seen her nakedness.", false),
        PoemLine::continuation("Yes, she sighs and turns backward.", false),
    ] },
    PoemVerse { number: 9, lines: &[
        PoemLine::main("Her filthiness was in her skirts.", true),
        PoemLine::continuation("She didn’t remember her latter end.", false),
        PoemLine::main("Therefore she has come down astoundingly.", false),
        PoemLine::continuation("She has no comforter.", false),
        PoemLine::main("“See, LORD, my affliction;", false),
        PoemLine::continuation("for the enemy has magnified himself.”", false),
    ] },
    PoemVerse { number: 10, lines: &[
        PoemLine::main("The adversary has spread out his hand on all her pleasant things;", true),
        PoemLine::continuation("for she has seen that the nations have entered into her sanctuary,", false),
        PoemLine::continuation("concerning whom you commanded that they should not enter into your assembly.", false),
    ] },
    PoemVerse { number: 11, lines: &[
        PoemLine::main("All her people sigh.", true),
        PoemLine::continuation("They seek bread.", false),
        PoemLine::continuation("They have given their pleasant things for food to refresh their soul.", false),
        PoemLine::main("“Look, LORD, and see,", false),
        PoemLine::continuation("for I have become despised.”", false),
    ] },
    PoemVerse { number: 12, lines: &[
        PoemLine::main("“Is it nothing to you, all you who pass by?", true),
        PoemLine::continuation("Look, and see if there is any sorrow like my sorrow,", false),
        PoemLine::continuation("which is brought on me,", false),
        PoemLine::continuation("with which the LORD has afflicted me in the day of his fierce anger.", false),
    ] },
    PoemVerse { number: 13, lines: &[
        PoemLine::main("“From on high has he sent fire into my bones,", true),
        PoemLine::continuation("and it prevails against them.", false),
        PoemLine::main("He has spread a net for my feet.", false),
        PoemLine::continuation("He has turned me back.", false),
        PoemLine::continuation("He has made me desolate and I faint all day long.", false),
    ] },
    PoemVerse { number: 14, lines: &[
        PoemLine::main("“The yoke of my transgressions is bound by his hand.", true),
        PoemLine::continuation("They are knit together.", false),
        PoemLine::continuation("They have come up on my neck.", false),
        PoemLine::continuation("He made my strength fail.", false),
        PoemLine::main("The Lord has delivered me into their hands,", false),
        PoemLine::continuation("against whom I am not able to stand.", false),
    ] },
    PoemVerse { number: 15, lines: &[
        PoemLine::main("“The Lord has set at nothing all my mighty men within me.", true),
        PoemLine::continuation("He has called a solemn assembly against me to crush my young men.", false),
        PoemLine::continuation("The Lord has trodden the virgin daughter of Judah as in a wine press.", false),
    ] },
    PoemVerse { number: 16, lines: &[
        PoemLine::main("“For these things I weep.", true),
        PoemLine::continuation("My eye, my eye runs down with water,", false),
        PoemLine::continuation("because the comforter who should refresh my soul is far from me.", false),
        PoemLine::main("My children are desolate,", false),
        PoemLine::continuation("because the enemy has prevailed.”", false),
    ] },
    PoemVerse { number: 17, lines: &[
        PoemLine::main("Zion spreads out her hands.", true),
        PoemLine::continuation("There is no one to comfort her.", false),
        PoemLine::main("The LORD has commanded concerning Jacob,", false),
        PoemLine::continuation("that those who are around him should be his adversaries.", false),
        PoemLine::continuation("Jerusalem is among them as an unclean thing.", false),
    ] },
    PoemVerse { number: 18, lines: &[
        PoemLine::main("“The LORD is righteous,", true),
        PoemLine::continuation("for I have rebelled against his commandment.", false),
        PoemLine::main("Please hear all you peoples,", false),
        PoemLine::continuation("and see my sorrow.", false),
        PoemLine::continuation("My virgins and my young men have gone into captivity.", false),
    ] },
    PoemVerse { number: 19, lines: &[
        PoemLine::main("“I called for my lovers,", true),
        PoemLine::continuation("but they deceived me.", false),
        PoemLine::main("My priests and my elders gave up the spirit in the city,", false),
        PoemLine::continuation("while they sought food for themselves to refresh their souls.", false),
    ] },
    PoemVerse { number: 20, lines: &[
        PoemLine::main("“Look, LORD; for I am in distress.", true),
        PoemLine::continuation("My heart is troubled.", false),
        PoemLine::main("My heart turns over within me,", false),
        PoemLine::continuation("for I have grievously rebelled.", false),
        PoemLine::main("Abroad, the sword bereaves.", false),
        PoemLine::continuation("At home, it is like death.", false),
    ] },
    PoemVerse { number: 21, lines: &[
        PoemLine::main("“They have heard that I sigh.", true),
        PoemLine::continuation("There is no one to comfort me.", false),
        PoemLine::main("All my enemies have heard of my trouble.", false),
        PoemLine::continuation("They are glad that you have done it.", false),
        PoemLine::main("You will bring the day that you have proclaimed,", false),
        PoemLine::continuation("and they will be like me.", false),
    ] },
    PoemVerse { number: 22, lines: &[
        PoemLine::main("“Let all their wickedness come before you.", true),
        PoemLine::continuation("Do to them as you have done to me for all my transgressions.", false),
        PoemLine::main("For my sighs are many,", false),
        PoemLine::continuation("and my heart is faint.”", false),
    ] },
];
