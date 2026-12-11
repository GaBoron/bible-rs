use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch13.txt"), t, |verse| match verse {
        4 => {
            w.leviticus.inspection_interval_days = Some(7);
        }
        _ => {}
    });
}
