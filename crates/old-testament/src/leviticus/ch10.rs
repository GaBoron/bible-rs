use super::trace_verses;
use bible_core::levitical::SinPortion;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(VERSES, t, |verse| match verse {
        1 => {
            for id in ["Nadab", "Abihu"] {
                if w.leviticus.priests_in_service.contains(id) {
                    w.leviticus.unauthorized_incense_by.insert(id);
                }
            }
        }
        2 => {
            for id in w.leviticus.unauthorized_incense_by.clone() {
                w.die(id);
                w.leviticus.priests_in_service.remove(id);
            }
        }
        5 => {
            // Exodus 6 established these sons of Uzziel; do not re-create them.
            let carriers = ["Mishael", "Elzaphan"];
            if carriers
                .iter()
                .all(|&id| w.person(id).is_some_and(|p| p.parents.contains("Uzziel")))
            {
                w.relocate(&carriers, "outside Sinai camp");
                for id in w.leviticus.unauthorized_incense_by.clone() {
                    w.move_to(id, "outside Sinai camp");
                }
            }
        }
        9 => {
            w.leviticus.priestly_entry_requires_sobriety = true;
        }
        16 => {
            w.leviticus.congregation_goat_burned = w.leviticus.congregation_goat_blood.is_some();
        }
        20 => {
            w.leviticus.moses_accepts_aarons_explanation = w.leviticus.congregation_goat_burned
                && !w.leviticus.unauthorized_incense_by.is_empty()
                && w.leviticus
                    .congregation_goat_blood
                    .and_then(|blood| w.leviticus.sin_portion(blood))
                    == Some(SinPortion::EatAtSanctuary);
        }
        _ => {}
    });
}

// Source verse order; state transitions remain indexed in run().
const VERSES: &[&str] = &[
    "Nadab and Abihu, the sons of Aaron, each took his censer, and put fire in it, and laid incense on it, and offered strange fire before the LORD, which he had not commanded them.",
    "Fire came out from before the LORD, and devoured them, and they died before the LORD.",
    "Then Moses said to Aaron, “This is what the LORD spoke of, saying, ‘I will show myself holy to those who come near me, and before all the people I will be glorified.’” Aaron held his peace.",
    "Moses called Mishael and Elzaphan, the sons of Uzziel the uncle of Aaron, and said to them, “Draw near, carry your brothers from before the sanctuary out of the camp.”",
    "So they came near, and carried them in their tunics out of the camp, as Moses had said.",
    "Moses said to Aaron, and to Eleazar and to Ithamar, his sons, “Don’t let the hair of your heads go loose, and don’t tear your clothes, so that you don’t die, and so that he will not be angry with all the congregation; but let your brothers, the whole house of Israel, bewail the burning which the LORD has kindled.",
    "You shall not go out from the door of the Tent of Meeting, lest you die; for the anointing oil of the LORD is on you.” They did according to the word of Moses.",
    "Then the LORD said to Aaron,",
    "“You and your sons are not to drink wine or strong drink whenever you go into the Tent of Meeting, or you will die. This shall be a statute forever throughout your generations.",
    "You are to make a distinction between the holy and the common, and between the unclean and the clean.",
    "You are to teach the children of Israel all the statutes which the LORD has spoken to them by Moses.”",
    "Moses spoke to Aaron, and to Eleazar and to Ithamar, his sons who were left, “Take the meal offering that remains of the offerings of the LORD made by fire, and eat it without yeast beside the altar; for it is most holy;",
    "and you shall eat it in a holy place, because it is your portion, and your sons’ portion, of the offerings of the LORD made by fire; for so I am commanded.",
    "The waved breast and the heaved thigh you shall eat in a clean place, you, and your sons, and your daughters with you: for they are given as your portion, and your sons’ portion, out of the sacrifices of the peace offerings of the children of Israel.",
    "They shall bring the heaved thigh and the waved breast with the offerings made by fire of the fat, to wave it for a wave offering before the LORD. It shall be yours, and your sons’ with you, as a portion forever, as the LORD has commanded.”",
    "Moses diligently inquired about the goat of the sin offering, and, behold, it was burned. He was angry with Eleazar and with Ithamar, the sons of Aaron who were left, saying,",
    "“Why haven’t you eaten the sin offering in the place of the sanctuary, since it is most holy, and he has given it to you to bear the iniquity of the congregation, to make atonement for them before the LORD?",
    "Behold, its blood was not brought into the inner part of the sanctuary. You certainly should have eaten it in the sanctuary, as I commanded.”",
    "Aaron spoke to Moses, “Behold, today they have offered their sin offering and their burnt offering before the LORD; and such things as these have happened to me. If I had eaten the sin offering today, would it have been pleasing in the LORD’s sight?”",
    "When Moses heard that, it was pleasing in his sight.",
];
