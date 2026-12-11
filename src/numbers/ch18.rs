use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch18.txt"), t, |verse| match verse {
        26 => {
            if w.numbers.levites_serving {
                w.numbers.levite_tithe_denominator = Some(10);
            }
        }
        _ => {}
    });
}
