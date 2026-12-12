use crate::{Trace, World};
use bible_core::philemon_state::{Addressee, Appeal, BasisForReception, LetterToPhilemon, OfferedObligation};

fn letter(w: &mut World) -> &mut LetterToPhilemon {
    w.philemon.correspondence.get_or_insert_with(|| LetterToPhilemon {
        primary_sender: "Saul of Tarsus",
        associated_sender: "Timothy",
        recipients: vec![],
        appeal: None, guest_room_requested_for: None, senders_of_greetings: vec![],
    })
}


pub fn run(w: &mut World, t: &mut Trace) {
    crate::literary::trace_passages(PASSAGES, t, |v| match v {
        1 => {
            w.record("Philemon", "Philemon");
            letter(w).recipients.push(Addressee::Person("Philemon"));
        }
        2 => {
            for id in ["Apphia", "Archippus"] {
                w.record(id, id);
                letter(w).recipients.push(Addressee::Person(id));
            }
            letter(w).recipients.push(Addressee::AssemblyInHouseOf("Philemon"));
        }
        10 => {
            w.record("Onesimus", "Onesimus");
            // Paul's "child" is his address of affection, not biological parentage.
            w.philemon.onesimus_commended = true;
        }
        12 => {
            letter(w).appeal = Some(Appeal {
                concerns: "Onesimus", sent_back_by: "Saul of Tarsus", requested_reception: vec![],
                asks_for_voluntary_consent: false, proposed_obligation: None,
            });
        }
        14 => {
            if let Some(appeal) = &mut letter(w).appeal {
                appeal.asks_for_voluntary_consent = true;
            }
        }
        16 | 17 => {
            if let Some(appeal) = &mut letter(w).appeal {
                appeal.requested_reception.push(if v == 16 {
                    BasisForReception::BelovedBrother
                } else {
                    BasisForReception::AsTheSenderIfPartners
                });
            }
        }
        18 => {
            w.philemon.any_debt_offered_on_pauls_account = true;
            if let Some(appeal) = &mut letter(w).appeal {
                appeal.proposed_obligation = Some(OfferedObligation::IfAnyWrongOrDebt {
                    account_of: "Saul of Tarsus", offered_to_repay: false,
                });
            }
        }
        19 => {
            if let Some(appeal) = &mut letter(w).appeal {
                appeal.proposed_obligation = Some(OfferedObligation::IfAnyWrongOrDebt {
                    account_of: "Saul of Tarsus", offered_to_repay: true,
                });
            }
        }
        22 => letter(w).guest_room_requested_for = Some("Saul of Tarsus"),
        23 | 24 => {
            // The greeting names people, but does not locate them or identify gospel authors.
            let senders: &[&str] = if v == 23 {
                &["Epaphras"]
            } else {
                &["Mark", "Aristarchus", "Demas", "Luke"]
            };
            for &id in senders {
                w.record(id, id);
            }
            letter(w).senders_of_greetings.extend_from_slice(senders);
        }
        _ => {}
    });
}

use crate::literary::{Passage, PassageKind};

// Literary ranges preserve source verses and do not enact their speech.
const PASSAGES: &[Passage] = &[
    Passage {
        kind: PassageKind::Greeting,
        verses: &[
            "Paul, a prisoner of Christ Jesus, and Timothy our brother, to Philemon, our beloved fellow worker,",
            "to the beloved Apphia, to Archippus our fellow soldier, and to the assembly in your house:",
            "Grace to you and peace from God our Father and the Lord Jesus Christ.",
        ],
    },
    Passage {
        kind: PassageKind::Prayer,
        verses: &[
            "I thank my God always, making mention of you in my prayers,",
            "hearing of your love and of the faith which you have toward the Lord Jesus and toward all the saints,",
            "that the fellowship of your faith may become effective in the knowledge of every good thing which is in us in Christ Jesus.",
            "For we have much joy and comfort in your love, because the hearts of the saints have been refreshed through you, brother.",
        ],
    },
    Passage {
        kind: PassageKind::Exhortation,
        verses: &[
            "Therefore though I have all boldness in Christ to command you that which is appropriate,",
            "yet for love’s sake I rather appeal to you, being such a one as Paul, the aged, but also a prisoner of Jesus Christ.",
            "I appeal to you for my child Onesimus, whom I have become the father of in my chains,",
            "who once was useless to you, but now is useful to you and to me.",
            "I am sending him back. Therefore receive him, that is, my own heart,",
            "whom I desired to keep with me, that on your behalf he might serve me in my chains for the Good News.",
            "But I was willing to do nothing without your consent, that your goodness would not be as of necessity, but of free will.",
            "For perhaps he was therefore separated from you for a while that you would have him forever,",
            "no longer as a slave, but more than a slave, a beloved brother—especially to me, but how much rather to you, both in the flesh and in the Lord.",
            "If then you count me a partner, receive him as you would receive me.",
            "But if he has wronged you at all or owes you anything, put that to my account.",
            "I, Paul, write this with my own hand: I will repay it (not to mention to you that you owe to me even your own self besides).",
            "Yes, brother, let me have joy from you in the Lord. Refresh my heart in the Lord.",
            "Having confidence in your obedience, I write to you, knowing that you will do even beyond what I say.",
        ],
    },
    Passage {
        kind: PassageKind::Report,
        verses: &[
            "Also, prepare a guest room for me, for I hope that through your prayers I will be restored to you.",
        ],
    },
    Passage {
        kind: PassageKind::Greeting,
        verses: &[
            "Epaphras, my fellow prisoner in Christ Jesus, greets you,",
            "as do Mark, Aristarchus, Demas, and Luke, my fellow workers.",
        ],
    },
    Passage {
        kind: PassageKind::Blessing,
        verses: &["The grace of our Lord Jesus Christ be with your spirit. Amen."],
    },
];
