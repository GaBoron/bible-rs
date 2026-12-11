use super::trace_verses;
use crate::levitical::PeaceRules;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch07.txt"), t, |verse| match verse {
        15 => {
            w.leviticus.peace_rules = Some(PeaceRules {
                thanksgiving_last_day: 1,
                vow_last_day: 1,
            });
        }
        16 => {
            if let Some(rule) = &mut w.leviticus.peace_rules {
                rule.vow_last_day = 2;
            }
        }
        34 => {
            w.leviticus.peace_offering_priestly_portions = Some(("waved breast", "right thigh"));
        }
        _ => {}
    });
}
