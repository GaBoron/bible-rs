use super::trace_verses;
use crate::wilderness::{Side, encamp};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch10.txt"), t, |verse| match verse {
        2 => {
            w.numbers.silver_trumpets_prescribed = Some(2);
        }
        11 => {
            if w.exodus.sanctuary_erected {
                w.exodus.cloud_over_sanctuary = Some(false);
            }
        }
        12 => {
            if w.exodus.camp_may_depart() {
                w.numbers.departure_from_sinai = Some((2, 2, 20));
                encamp(w, "wilderness of Paran");
                w.exodus.cloud_over_sanctuary = Some(true);
            }
        }
        25 => {
            if w.numbers.departure_from_sinai.is_some() && w.numbers.levites_serving {
                // Fabric and frames set off before the Kohathites carrying the furnishings.
                for (direction, next) in [
                    (Side::East, "Gershon and Merari"),
                    (Side::South, "Kohath"),
                    (Side::West, ""),
                    (Side::North, ""),
                ] {
                    if let Some(group) = w.numbers.camp_quarters.get(&direction) {
                        w.numbers.march_order.push(group[0]);
                        if !next.is_empty() {
                            w.numbers.march_order.push(next);
                        }
                    }
                }
            }
        }
        _ => {}
    });
}
