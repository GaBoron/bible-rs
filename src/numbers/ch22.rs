use super::trace_verses;
use crate::wilderness::{MOAB, encamp};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch22.txt"), t, |verse| match verse {
        1 => {
            encamp(w, MOAB);
        }
        4 => {
            w.record("Zippor", "Zippor");
            w.born("Balak", "Balak", &["Zippor"]);
        }
        5 => {
            w.record("Beor", "Beor");
            w.born("Balaam", "Balaam", &["Beor"]);
            w.move_to("Balaam", "Pethor");
        }
        39 => {
            w.relocate(&["Balaam", "Balak"], "Kiriath Huzoth");
        }
        41 => {
            w.relocate(&["Balaam", "Balak"], "high places of Baal");
        }
        _ => {}
    });
}
