use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch19.txt"), t, |verse| match verse {
        19 => {
            w.numbers.corpse_cleansing_days = Some((3, 7));
        }
        _ => {}
    });
}
