use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch26.txt"), t, |verse| match verse {
        14 => {
            w.leviticus.proclaimed_blessings_and_warnings = true;
        }
        42 => {
            // The speech refers back to the same ancestors; a promise does not enact a future return.
            for ancestor in [crate::world::ABRAHAM, "Isaac", "Jacob"] {
                if w.person(ancestor).is_some() {
                    w.leviticus
                        .covenant_remembrance_promised_for
                        .insert(ancestor);
                }
            }
        }
        _ => {}
    });
}
