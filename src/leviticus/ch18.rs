use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch18.txt"), t, |verse| match verse {
        26 => {
            w.leviticus.canaan_obligations_given = true;
        }
        _ => {}
    });
}
