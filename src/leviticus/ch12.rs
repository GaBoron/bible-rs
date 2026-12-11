use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch12.txt"), t, |verse| match verse {
        5 => {
            // Keep the two periods separate: first ritual uncleanness, then purification.
            w.leviticus.postpartum_days = Some([(7, 33), (14, 66)]);
        }
        _ => {}
    });
}
