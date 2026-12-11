use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch17.txt"), t, |verse| match verse {
        11 => {
            w.numbers.aaron_rod_stored = w.leviticus.high_priest_in_service == Some("Aaron")
                && w.exodus.testimony_tablets == crate::TabletState::InTheArk;
        }
        _ => {}
    });
}
