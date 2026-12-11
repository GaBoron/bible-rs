use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch17.txt"), t, |verse| match verse {
        4 => {
            w.leviticus.camp_slaughter_rule = true;
        }
        10 => {
            w.leviticus.resident_blood_rule = w.leviticus.blood_forbidden_as_food;
        }
        _ => {}
    });
}
