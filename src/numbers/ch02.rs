use super::trace_verses;
use crate::wilderness::Side;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch02.txt"), t, |verse| match verse {
        34 => {
            if let Some(census) = &w.numbers.sinai_enrollment {
                for (side, group) in [
                    (Side::East, ["Judah", "Issachar", "Zebulun"]),
                    (Side::South, ["Reuben", "Simeon", "Gad"]),
                    (Side::West, ["Ephraim", "Manasseh", "Benjamin"]),
                    (Side::North, ["Dan", "Asher", "Naphtali"]),
                ] {
                    if group
                        .iter()
                        .all(|tribe| census.enrolled_by_tribe.contains_key(tribe))
                    {
                        w.numbers.camp_quarters.insert(side, group);
                    }
                }
            }
        }
        _ => {}
    });
}
