use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch07.txt"), t, |verse| match verse {
        1 => {
            // This returns to the erection already recorded in Exodus 40.
            w.numbers.altar_dedication_date = w.exodus.sanctuary_erection_date;
        }
        9 => {
            for (clan, supply) in [("Gershon", (2, 4)), ("Merari", (4, 8)), ("Kohath", (0, 0))] {
                if w.numbers.transport_roles.contains_key(clan) {
                    w.numbers.transport_wagons_oxen.insert(clan, supply);
                }
            }
        }
        86 => {
            // One platter, bowl and ladle for each of the twelve princes.
            if let Some(census) = &w.numbers.sinai_enrollment {
                let princes = census.enrolled_by_tribe.len() as u16;
                w.numbers.dedication_silver_gold_shekels =
                    Some((princes * (130 + 70), princes * 10));
            }
        }
        _ => {}
    });
}
