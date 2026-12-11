use super::trace_verses;
use crate::levitical::Offering;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch03.txt"), t, |verse| match verse {
        1 => {
            w.leviticus.prescribed_offerings.insert(Offering::Peace);
        }
        17 => {
            w.leviticus.blood_forbidden_as_food = true;
            w.leviticus.fat_of_sacrificial_livestock_forbidden = true;
        }
        _ => {}
    });
}
