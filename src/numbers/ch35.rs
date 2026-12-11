use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch35.txt"), t, |verse| match verse {
        7 => {
            w.numbers.other_levite_cities = Some(42);
        }
        14 => {
            w.numbers.refuge_cities_per_bank = Some((3, 3));
        }
        25 => {
            w.numbers.refuge_term_tied_to_high_priest =
                w.leviticus.high_priest_in_service.is_some();
        }
        _ => {}
    });
}
