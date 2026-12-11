use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch32.txt"), t, |verse| match verse {
        28 => {
            // Association is with the existing successor and priest, not newly named offices.
            if w.numbers.joshua_commissioned_with_eleazar
                && w.leviticus.high_priest_in_service == Some("Eleazar")
            {
                w.numbers.eastern_service_pledged = true;
            }
        }
        33 => {
            if w.numbers.eastern_service_pledged
                && w.numbers.occupied_east_jordan.contains("Bashan")
            {
                w.numbers
                    .eastern_grant_tribes
                    .extend(["Reuben", "Gad", "half-Manasseh"]);
            }
        }
        40 => {
            if w.numbers.eastern_grant_tribes.contains("half-Manasseh") {
                w.possessions("Machir", &["Gilead grant to the house of Machir"]);
            }
        }
        _ => {}
    });
}
