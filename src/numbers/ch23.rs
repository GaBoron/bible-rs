use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch23.txt"), t, |verse| match verse {
        7 => {
            if let Some(place) = w.person("Balaam").and_then(|p| p.place) {
                w.numbers.balaam_blessings.push(place);
            }
        }
        14 => {
            w.relocate(&["Balaam", "Balak"], "field of Zophim");
        }
        18 => {
            if let Some(place) = w.person("Balaam").and_then(|p| p.place) {
                w.numbers.balaam_blessings.push(place);
            }
        }
        28 => {
            w.relocate(&["Balaam", "Balak"], "top of Peor");
        }
        _ => {}
    });
}
