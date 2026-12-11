use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch11.txt"), t, |verse| match verse {
        3 => {
            w.leviticus.dietary_rules_given = true;
        }
        _ => {}
    });
}
