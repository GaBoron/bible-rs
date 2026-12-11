use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch19.txt"), t, |verse| match verse {
        10 => {
            w.leviticus.gleaning_for_poor_and_sojourner = true;
        }
        34 => {
            w.leviticus.resident_neighbor_protected = true;
        }
        36 => {
            w.leviticus.just_measures_required = true;
        }
        _ => {}
    });
}
