use super::trace_verses;
use crate::Life;
use crate::wilderness::encamp;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch11.txt"), t, |verse| match verse {
        3 => {
            w.places.insert("Taberah");
        }
        25 => {
            w.numbers.sharing_moses_burden = Some(70);
        }
        26 => {
            for name in ["Eldad", "Medad"] {
                w.record(name, name).life = Life::Alive;
                if let Some(camp) = w.exodus.camp {
                    w.move_to(name, camp);
                }
                w.numbers.prophesied_in_camp.insert(name);
            }
        }
        31 => {
            w.numbers.quail_reported = true;
        }
        34 => {
            w.places.insert("Kibroth Hattaavah");
        }
        35 => {
            encamp(w, "Hazeroth");
        }
        _ => {}
    });
}
