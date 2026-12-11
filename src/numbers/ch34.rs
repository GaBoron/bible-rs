use super::trace_verses;
use crate::wilderness::Side;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch34.txt"), t, |verse| match verse {
        12 => {
            w.numbers.canaan_boundaries.extend([
                (Side::South, "Zin across to the brook of Egypt and the sea"),
                (Side::West, "Great Sea"),
                (Side::North, "Great Sea through Mount Hor to Hazar Enan"),
                (Side::East, "Hazar Enan down the Jordan to the Salt Sea"),
            ]);
        }
        17 => {
            if w.numbers.joshua_commissioned_with_eleazar
                && w.numbers.inheritance_by_lot
                && w.numbers.eastern_grant_tribes.len() == 3
            {
                w.numbers.allotment_overseers.extend(["Eleazar", "Joshua"]);
            }
        }
        _ => {}
    });
}
