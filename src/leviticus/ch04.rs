use super::trace_verses;
use crate::levitical::{Animal, Offering};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch04.txt"), t, |verse| match verse {
        2 => {
            w.leviticus.prescribed_offerings.insert(Offering::Sin);
        }
        3 => {
            // The default here describes the case, not an accusation against the incumbent.
            w.leviticus
                .sin_offering_cases
                .insert("anointed priest", Animal::Cattle);
        }
        14 => {
            w.leviticus
                .sin_offering_cases
                .insert("assembly", Animal::Cattle);
        }
        23 => {
            w.leviticus
                .sin_offering_cases
                .insert("ruler (male goat)", Animal::Goat);
        }
        28 => {
            w.leviticus
                .sin_offering_cases
                .insert("individual (female goat)", Animal::Goat);
        }
        32 => {
            w.leviticus.individual_ewe_alternative = true;
        }
        _ => {}
    });
}
