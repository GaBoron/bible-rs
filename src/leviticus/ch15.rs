use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch15.txt"), t, |verse| match verse {
        5 => {
            w.leviticus.contact_washing_until_evening = true;
        }
        13 => {
            w.leviticus.discharge_clear_wait_days = Some(7);
        }
        _ => {}
    });
}
