use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch27.txt"), t, |verse| match verse {
        25 => {
            w.leviticus.valuation_gerahs_per_shekel = Some(20);
        }
        31 => {
            w.leviticus.redemption_extra_fraction_denominator = Some(5);
        }
        32 => {
            w.leviticus.livestock_tithe_interval = Some(10);
        }
        34 => {
            w.leviticus.commands_concluded_at_sinai = true;
        }
        _ => {}
    });
}
