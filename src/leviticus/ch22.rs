use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch22.txt"), t, |verse| match verse {
        14 => {
            w.leviticus.holy_food_extra_fraction_denominator = Some(5);
        }
        27 => {
            w.leviticus.minimum_offering_age_days = Some(8);
        }
        _ => {}
    });
}
