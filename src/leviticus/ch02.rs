use super::trace_verses;
use crate::levitical::Offering;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch02.txt"), t, |verse| match verse {
        1 => {
            w.leviticus.prescribed_offerings.insert(Offering::Grain);
        }
        13 => {
            w.leviticus.grain_requires_covenant_salt = true;
        }
        _ => {}
    });
}
