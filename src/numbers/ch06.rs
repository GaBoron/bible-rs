use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch06.txt"), t, |verse| match verse {
        2 => {
            w.numbers.nazirite_rules_given = true;
        }
        23 => {
            w.numbers.priestly_blessing_entrusted_to = w.leviticus.high_priest_in_service;
        }
        _ => {}
    });
}
