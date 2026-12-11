use super::trace_verses;
use crate::wilderness::encamp;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch21.txt"), t, |verse| match verse {
        3 => {
            w.places.insert("Hormah");
        }
        9 => {
            w.numbers.bronze_serpent_raised = true;
        }
        10 => {
            encamp(w, "Oboth");
        }
        11 => {
            encamp(w, "Iye Abarim");
        }
        12 => {
            encamp(w, "valley of Zered");
        }
        13 => {
            encamp(w, "beyond the Arnon");
        }
        25 => {
            w.numbers.occupied_east_jordan.insert("Heshbon");
            w.places.insert("Heshbon");
        }
        32 => {
            w.numbers.occupied_east_jordan.insert("Jazer");
            w.places.insert("Jazer");
        }
        35 => {
            w.numbers.occupied_east_jordan.insert("Bashan");
            w.places.insert("Bashan");
        }
        _ => {}
    });
}
