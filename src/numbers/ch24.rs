use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch24.txt"), t, |verse| match verse {
        3 => {
            if let Some(place) = w.person("Balaam").and_then(|p| p.place) {
                w.numbers.balaam_blessings.push(place);
            }
        }
        25 => {
            // His departure is reported; the chapter does not narrate the predicted conquests.
            w.person_mut("Balaam").place = None;
            w.person_mut("Balak").place = None;
        }
        _ => {}
    });
}
