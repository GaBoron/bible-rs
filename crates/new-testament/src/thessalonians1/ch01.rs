use crate::{Trace, World};

pub fn run(_: &mut World, t: &mut Trace) {
    // This passage describes or recounts events without modifying the current ledger.
    crate::literary::trace_passages(PASSAGES, t, |_| {});
}

use crate::literary::{Passage, PassageKind};

// Literary ranges preserve source verses and do not enact their speech.
const PASSAGES: &[Passage] = &[
    Passage {
        kind: PassageKind::Greeting,
        verses: &[
            "Paul, Silvanus, and Timothy, to the assembly of the Thessalonians in God the Father and the Lord Jesus Christ: Grace to you and peace from God our Father and the Lord Jesus Christ.",
        ],
    },
    Passage {
        kind: PassageKind::Prayer,
        verses: &[
            "We always give thanks to God for all of you, mentioning you in our prayers,",
            "remembering without ceasing your work of faith and labor of love and perseverance of hope in our Lord Jesus Christ, before our God and Father.",
        ],
    },
    Passage {
        kind: PassageKind::Report,
        verses: &[
            "We know, brothers loved by God, that you are chosen,",
            "and that our Good News came to you not in word only, but also in power, and in the Holy Spirit and with much assurance. You know what kind of men we showed ourselves to be among you for your sake.",
            "You became imitators of us and of the Lord, having received the word in much affliction, with joy of the Holy Spirit,",
            "so that you became an example to all who believe in Macedonia and in Achaia.",
            "For from you the word of the Lord has been declared, not only in Macedonia and Achaia, but also in every place your faith toward God has gone out, so that we need not say anything.",
            "For they themselves report concerning us what kind of a reception we had from you, and how you turned to God from idols to serve a living and true God,",
            "and to wait for his Son from heaven, whom he raised from the dead: Jesus, who delivers us from the wrath to come.",
        ],
    },
];
