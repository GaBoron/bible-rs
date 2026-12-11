use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch09.txt"), t, |verse| match verse {
        5 => {
            if w.exodus.passover_memorial_established {
                w.numbers.sinai_passover_date = Some((2, 1, 14));
            }
        }
        11 => {
            w.numbers.alternate_passover = Some((2, 14));
        }
        _ => {}
    });
}
