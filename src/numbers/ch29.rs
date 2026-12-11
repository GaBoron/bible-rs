use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch29.txt"), t, |verse| match verse {
        11 => {
            if w.leviticus
                .atonement
                .is_some_and(|r| (r.month, r.day) == (7, 10))
                && w.numbers.daily_lambs.is_some()
            {
                w.numbers.atonement_additions = Some((1, 1, 7, 1)); // bull, ram, lambs, goat
            }
        }
        32 => {
            if w.leviticus.feasts.contains_key("Booths (Ingathering)") {
                w.numbers.booths_bulls_by_day = (7..=13).rev().collect();
            }
        }
        _ => {}
    });
}
