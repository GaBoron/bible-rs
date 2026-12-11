use bible_core::sinai_cases::Remedy;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(1, "The following ordinances are to be set before Israel.");
    // Store the rule, not a fictional person completing a sentence.
    w.exodus.servant_release_after_years = Some(6);
    t.note(2, "A Hebrew man in this form of service is to be released without payment in the seventh year.");

    t.note(
        3,
        "A wife already married to him when he entered leaves with him.",
    );

    t.note(
        4,
        "A household assigned by his master is treated differently under this ancient rule.",
    );

    t.note(
        5,
        "He may declare that he chooses to remain for the sake of his household.",
    );

    t.note(
        6,
        "The choice is formalized at the doorway and the service becomes permanent.",
    );

    t.note(
        7,
        "A daughter sold into service is not released under the same rule.",
    );

    t.note(8, "She must be permitted redemption and may not be sold to foreign people under the stated circumstances.");

    t.note(
        9,
        "If married to his son, she is to be treated as a daughter.",
    );

    t.note(
        10,
        "Taking another wife does not diminish the first one's food, clothing or marital rights.",
    );

    t.note(
        11,
        "If those rights are withheld she goes free without payment.",
    );

    t.note(
        12,
        "The ordinance gives the penalty for fatally striking another person.",
    );

    t.note(13, "An unintentional killing is distinguished from murder, with a place of refuge to be appointed.");

    t.note(
        14,
        "Even the altar grants no refuge for a deliberately planned murder.",
    );

    t.note(
        15,
        "Violence against a parent incurs the stated capital penalty.",
    );

    t.note(
        16,
        "Kidnapping and selling or holding the victim incurs the same penalty.",
    );

    t.note(
        17,
        "Cursing a parent is treated as a capital offense in this code.",
    );

    t.note(
        18,
        "The dispute law considers a nonfatal blow that leaves the other person confined to bed.",
    );

    t.note(
        19,
        "If the victim recovers, the assailant compensates for lost time and pays for healing.",
    );

    t.note(
        20,
        "A master's fatal beating of a servant is subject to punishment.",
    );

    t.note(
        21,
        "The ancient rule makes a distinction if the servant recovers after a day or two.",
    );

    t.note(22, "If a pregnant woman is struck and gives birth prematurely without further injury, judges approve a fine.");

    t.note(
        23,
        "Where there is injury the ruling requires proportional liability.",
    );

    t.note(
        24,
        "Eye, tooth, hand and foot illustrate the required proportionality.",
    );

    t.note(25, "Burning, wound and bruise continue the same formula.");

    t.note(
        26,
        "A servant with an eye destroyed by his or her master goes free.",
    );

    t.note(27, "A lost tooth likewise requires release.");

    t.note(28, "A bull that fatally gores a person is condemned, without owner liability for a first offense.");

    t.note(
        29,
        "Prior warning and failure to confine a habitual gorer create owner liability.",
    );

    t.note(
        30,
        "If a ransom is imposed for the owner's life, the amount imposed governs.",
    );

    t.note(
        31,
        "The rule applies equally when the victim is a son or a daughter.",
    );
    w.exodus.goring_servant_compensation_shekels = Some(30);
    t.note(32, "For a servant gored, the code specifies thirty shekels paid to the master and condemns the bull.");

    t.note(
        33,
        "The code considers livestock falling into a pit someone has left open.",
    );

    w.exodus.civil_rules.uncovered_pit = Some(Remedy::PitOwnerPaysAndTakesCarcass);
    t.note(
        34,
        "The person responsible for the pit pays the animal's owner and receives the dead animal.",
    );

    t.note(35, "When one bull kills another, they share the live bull's sale proceeds and the dead animal.");

    w.exodus.civil_rules.ox_kills_ox = Some((Remedy::DivideSaleProceedsAndCarcass, Remedy::ReplaceOxAndKeepCarcass));
    t.note(36, "If the dangerous bull was already known and not confined, the owner replaces the loss outright.");
}
