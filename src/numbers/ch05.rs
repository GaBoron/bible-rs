use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch05.txt"), t, |verse| match verse {
        4 => {
            // The assembly acts, but no individual names or quantities are supplied.
            w.numbers.camp_separation_enacted = true;
        }
        8 => {
            w.numbers.restitution_if_no_kin_to_priest =
                w.leviticus.restitution_extra_fraction_denominator.is_some();
        }
        _ => {}
    });
}
