use super::trace_verses;
use crate::levitical::SinPortion;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch10.txt"), t, |verse| match verse {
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
