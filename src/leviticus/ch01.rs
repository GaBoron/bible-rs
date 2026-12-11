use super::trace_verses;
use crate::levitical::Offering;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch01.txt"), t, |verse| match verse {
        1 => {
            w.leviticus.first_instruction_from_tent =
                w.exodus.sanctuary_erected && w.person("Moses").is_some();
        }
        2 => {
            w.leviticus.prescribed_offerings.insert(Offering::Burnt);
        }
        _ => {}
    });
}
