use super::trace_verses;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch06.txt"), t, |verse| match verse {
        5 => {
            // Apply the same surcharge rule to a new kind of liability, not a second payment.
            w.leviticus.restitution_for_wronging_neighbour =
                w.leviticus.restitution_extra_fraction_denominator.is_some();
        }
        13 => {
            w.leviticus.continued_altar_fire = true;
        }
        30 => {
            w.leviticus.sin_portion_rule_established = true;
        }
        _ => {}
    });
}
