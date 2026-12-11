use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch15.txt"), t, |verse| match verse {
        10 => {
            if w.leviticus
                .prescribed_offerings
                .contains(&crate::levitical::Offering::Burnt)
            {
                w.numbers.offering_accompaniments.extend([
                    ("lamb", (1, 3)),
                    ("ram", (2, 4)),
                    ("bull", (3, 6)),
                ]);
            }
        }
        36 => {
            // An unnamed offender is part of this narrative, not a standing case for the future.
            let id = "Sabbath wood gatherer in the wilderness";
            w.record(id, id);
            w.move_to(id, "outside the wilderness camp");
            w.die(id);
        }
        38 => {
            w.numbers.tassels_prescribed = true;
        }
        _ => {}
    });
}
