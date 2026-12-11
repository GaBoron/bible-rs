use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch16.txt"), t, |verse| match verse {
        1 => {
            w.record("Eliab (father of Dathan and Abiram)", "Eliab");
            for id in ["Dathan", "Abiram"] {
                w.born(id, id, &["Eliab (father of Dathan and Abiram)"]);
            }
        }
        33 => {
            // The later census confirms Korah's death but explicitly spares his sons.
            for id in ["Korah (Izhar)", "Dathan", "Abiram"] {
                w.die(id);
            }
        }
        40 => {
            w.numbers.fortified_altar_cover_from_censers =
                w.exodus.sanctuary_placements.contains_key("bronze altar")
                    && w.leviticus.priests_in_service.contains("Eleazar");
        }
        49 => {
            w.numbers
                .recorded_plague_deaths
                .insert("after Korah", 14700);
        }
        _ => {}
    });
}
