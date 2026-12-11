use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch30.txt"), t, |verse| match verse {
        16 => {
            w.numbers.same_day_vow_objection_rule = true;
        }
        _ => {}
    });
}
