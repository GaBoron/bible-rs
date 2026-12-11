use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch21.txt"), t, |verse| match verse {
        22 => {
            w.leviticus.priestly_food_separate_from_altar_access = true;
        }
        _ => {}
    });
}
