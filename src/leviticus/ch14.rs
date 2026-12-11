use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch14.txt"), t, |verse| match verse {
        8 => {
            w.leviticus.cleansing_return_wait_days = Some(7);
        }
        34 => {
            // This law concerns houses in Canaan; no existing Sinai property is demolished.
            w.leviticus.canaan_house_inspections_prescribed = true;
        }
        _ => {}
    });
}
