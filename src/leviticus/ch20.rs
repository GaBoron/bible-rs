use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch20.txt"), t, |verse| match verse {
        22 => {
            // Keep the sanctions conditional; this speech records no prosecutions.
            w.leviticus.sanctions_declared = w.leviticus.canaan_obligations_given;
        }
        _ => {}
    });
}
