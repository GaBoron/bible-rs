use super::trace_verses;
use crate::wilderness::encamp;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch25.txt"), t, |verse| match verse {
        1 => {
            encamp(w, "Shittim");
        }
        3 => {
            w.numbers.baal_peor_joined = true;
        }
        9 => {
            w.numbers.recorded_plague_deaths.insert("Baal Peor", 24000);
        }
        13 => {
            w.numbers.phinehas_priesthood_covenant = w
                .person("Phinehas")
                .is_some_and(|p| p.parents.contains("Eleazar"));
        }
        15 => {
            // Names are supplied after the deaths are narrated.
            w.record("Salu", "Salu");
            w.record("Zur (Midianite)", "Zur");
            for (id, parent) in [("Zimri", "Salu"), ("Cozbi", "Zur (Midianite)")] {
                w.born(id, id, &[parent]);
                w.move_to(id, "Shittim");
                w.die(id);
            }
        }
        _ => {}
    });
}
