use super::trace_verses;
use crate::wilderness::{DAUGHTERS, MOAB};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch36.txt"), t, |verse| match verse {
        8 => {
            w.numbers.stipulation_on_inherited_land =
                w.numbers.inheritance_by_lot && w.leviticus.jubilee.is_some();
        }
        12 => {
            // The husbands are unnamed. Preserve the reported marriages without assigning names or pairings.
            w.numbers.daughters_remained_in_manasseh = DAUGHTERS
                .iter()
                .all(|id| w.numbers.zelophehad_heirs.contains(id))
                && w.numbers.within_inherited_tribe("Manasseh", "Manasseh") == Some(true);
        }
        13 => {
            w.numbers.closes_on_plains_of_moab = w.exodus.camp == Some(MOAB);
        }
        _ => {}
    });
}
