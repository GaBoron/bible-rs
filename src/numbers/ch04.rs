use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch04.txt"), t, |verse| match verse {
        3 => {
            w.numbers.levite_transport_ages = Some((30, 50));
        }
        15 => {
            w.numbers
                .transport_roles
                .insert("Kohath", "carry covered holy furnishings by hand");
        }
        25 => {
            w.numbers
                .transport_roles
                .insert("Gershon", "carry tent fabrics and screens");
        }
        31 => {
            w.numbers
                .transport_roles
                .insert("Merari", "carry frames, poles, and sockets");
        }
        36 => {
            w.numbers.levite_transport_counts.insert("Kohath", 2750);
        }
        40 => {
            w.numbers.levite_transport_counts.insert("Gershon", 2630);
        }
        44 => {
            w.numbers.levite_transport_counts.insert("Merari", 3200);
        }
        _ => {}
    });
}
