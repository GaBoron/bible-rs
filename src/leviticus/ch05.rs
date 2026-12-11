use super::trace_verses;
use crate::levitical::Offering;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch05.txt"), t, |verse| match verse {
        6 => {
            w.leviticus.prescribed_offerings.insert(Offering::Guilt);
        }
        11 => {
            w.leviticus.confession_offering_scale_given = true;
        }
        16 => {
            w.leviticus.restitution_extra_fraction_denominator = Some(5);
        }
        _ => {}
    });
}
