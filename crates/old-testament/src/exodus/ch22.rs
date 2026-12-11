use bible_core::sinai_cases::{BorrowedAnimals, EntrustedAnimals, Remedy};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    w.exodus
        .livestock_restitution
        .extend([("ox", 5), ("sheep", 4)]);
    t.note(1, "For livestock stolen and killed or sold, restitution is five oxen per ox or four sheep per sheep.");

    t.note(
        2,
        "The code distinguishes a fatal encounter with a thief breaking in at night.",
    );

    t.note(3, "After sunrise there is bloodguilt; the thief owes restitution, with a further penalty if he has nothing.");
    w.exodus.live_stock_recovery_multiplier = Some(2);
    t.note(
        4,
        "If the stolen animal is recovered alive, the thief pays double.",
    );

    t.note(5, "Anyone who lets livestock graze another's field or vineyard compensates from the best of his own produce.");

    t.note(
        6,
        "The person who started a fire must make good damage to crops or the field if it spreads.",
    );

    t.note(
        7,
        "A thief who steals property entrusted to another person's care pays double if found.",
    );

    t.note(8, "If the thief is not found, the custodian must appear before God to resolve whether he took the goods.");

    t.note(
        9,
        "For contested ownership, both causes are heard; the condemned party pays double.",
    );

    t.note(10, "Someone may entrust an animal to a neighbor and it may die, be injured or be driven off unseen.");

    t.note(
        11,
        "An accepted oath that the custodian did not take it ends his obligation.",
    );

    t.note(12, "If the animal is stolen, the thief makes restitution.");

    w.exodus.civil_rules.entrusted_animals = Some(EntrustedAnimals {
        accepted_oath: Remedy::NoRestitution,
        theft: Remedy::ThiefMakesRestitution,
        evidence_of_tearing: Remedy::NoRestitution,
    });
    t.note(
        13,
        "Evidence that a wild animal tore it excuses compensation.",
    );

    t.note(
        14,
        "A borrower makes good an injured or dead animal if its owner was absent.",
    );

    w.exodus.civil_rules.borrowed_animals = Some(BorrowedAnimals {
        absent_owner: Remedy::BorrowerMakesRestitution,
        present_owner: Remedy::NoRestitution,
        hired: Remedy::GovernedByHire,
    });
    t.note(
        15,
        "When the owner was present no compensation is due; a hired animal came for its fee.",
    );

    t.note(
        16,
        "A man who seduces an unbetrothed woman owes the marriage payment.",
    );

    t.note(
        17,
        "If her father declines the marriage, the payment is still owed.",
    );

    t.note(18, "The ancient code condemns sorcery.");

    t.note(
        19,
        "It also sets a capital penalty for sexual acts with an animal.",
    );

    t.note(20, "It forbids sacrifice to any god other than the LORD.");

    t.note(
        21,
        "Do not oppress a foreigner; Israel was foreign in Egypt.",
    );

    t.note(
        22,
        "Do not take advantage of a widow or a fatherless child.",
    );

    t.note(
        23,
        "The LORD promises to hear those who cry out because of such treatment.",
    );

    t.note(
        24,
        "The warning envisions the oppressors' own households experiencing their victims' loss.",
    );
    w.exodus.interest_on_loans_to_poor_allowed = Some(false);
    t.note(25, "Do not charge interest to the poor among your people.");

    t.note(26, "Return a neighbor's pledged garment before sundown.");

    t.note(
        27,
        "It may be his only covering for sleep, and the LORD will hear his cry.",
    );

    t.note(
        28,
        "Do not blaspheme God or curse the ruler of your people.",
    );

    t.note(
        29,
        "Offer the harvest and press yield without delay and set apart firstborn sons.",
    );

    t.note(
        30,
        "Give firstborn cattle and sheep on the eighth day after seven days with their mothers.",
    );

    t.note(
        31,
        "The people are to be holy and are not to eat flesh torn in the field.",
    );
}
