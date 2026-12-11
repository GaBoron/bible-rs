use super::trace_verses;
use crate::wilderness::encamp;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch12.txt"), t, |verse| match verse {
        15 => {
            let miriam = "Moses’s sister";
            w.rename(miriam, "Miriam");
            if let Some(camp) = w.exodus.camp {
                w.move_to("Moses’s sister", "outside Hazeroth camp");
                w.numbers.miriam_exclusion_days = Some(7);
                w.move_to("Moses’s sister", camp);
                w.numbers.miriam_returned = true;
            }
        }
        16 => {
            if w.numbers.miriam_returned {
                encamp(w, "wilderness of Paran");
                w.move_to("Moses’s sister", "wilderness of Paran");
            }
        }
        _ => {}
    });
}
