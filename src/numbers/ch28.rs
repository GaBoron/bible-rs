use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch28.txt"), t, |verse| match verse {
        8 => {
            w.numbers.daily_lambs = w.exodus.daily_lamb_offerings_prescribed;
        }
        10 => {
            w.numbers.extra_sabbath_lambs = Some(2);
        }
        _ => {}
    });
}
