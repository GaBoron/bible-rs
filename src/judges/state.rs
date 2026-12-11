use crate::World;
use crate::world::{Id, Place};
use std::collections::BTreeMap;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JudgesState {
    pub unfulfilled_dispossessions: bool,
    /// Local tenures and reported spans are not a synchronized national timeline.
    pub tenures: BTreeMap<Id, u8>,
    pub rest_years: BTreeMap<Id, u8>,
    pub oppression_years: BTreeMap<&'static str, u8>,
    pub abimelech_ruled: bool,
    pub gideon_contingent: Option<u16>,
    pub gideon_ephod_at: Option<Place>,
    pub jephthah_vow_made: bool,
    pub jephthah_vow_reported_kept: bool,
    pub samson_strength_departed: bool,
    pub samson_imprisoned: bool,
    /// The appendices do not give their position in the preceding sequence.
    pub danite_appendix_shrine: Option<Place>,
    pub danite_appendix_priest: Option<Id>,
    pub benjamin_appendix_ark_place: Option<Place>,
    pub benjamin_appendix_priest: Option<Id>,
    pub benjamin_survivors_at_rimmon: Option<u16>,
    pub benjamin_peace_proclaimed: bool,
}
pub(crate) fn alive(w: &mut World, name: Id) {
    let person = w.record(name, name);
    if person.life == crate::Life::Unstated {
        person.life = crate::Life::Alive;
    }
}

pub(crate) fn close_tenure(w: &mut World, id: Id, years: u8, buried: Place) {
    w.record(id, id);
    w.judges.tenures.insert(id, years);
    w.die(id);
    w.move_to(id, buried);
}
