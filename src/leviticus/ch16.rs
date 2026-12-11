use super::trace_verses;
use crate::Life;
use crate::levitical::AtonementRule;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch16.txt"), t, |verse| match verse {
        1 => {
            w.leviticus.atonement_addresses_priestly_deaths = ["Nadab", "Abihu"]
                .into_iter()
                .all(|id| w.person(id).is_some_and(|p| p.life == Life::Dead));
        }
        29 => {
            // This is an annual ordinance; Aaron does not perform it here.
            w.leviticus.atonement = Some(AtonementRule {
                month: 7,
                day: 10,
                incense_required_within_veil: true,
            });
        }
        _ => {}
    });
}
