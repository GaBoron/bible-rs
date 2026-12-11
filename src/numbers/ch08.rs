use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch08.txt"), t, |verse| match verse {
        3 => {
            if w.exodus.sanctuary_placements.contains_key("lampstand")
                && w.leviticus.evening_to_morning_lamp_caretaker == Some("Aaron")
            {
                w.exodus.sanctuary_lamps_lit = true;
            }
        }
        21 => {
            w.numbers.levites_cleansed = w.numbers.levites_under_priest
                == w.leviticus.high_priest_in_service
                && w.numbers.levites_under_priest.is_some();
        }
        22 => {
            w.numbers.levites_serving = w.numbers.levites_cleansed && w.exodus.sanctuary_erected;
        }
        25 => {
            // The transport census (ch. 4) and the service rule are recorded separately.
            w.numbers.levite_service_ages = Some((25, 50));
        }
        _ => {}
    });
}
