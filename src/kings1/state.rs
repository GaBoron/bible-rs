use crate::World;
use crate::world::{Id, Place};
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TempleStatus {
    #[default]
    NotBuilt,
    Building,
    Built,
    Dedicated,
    Burned,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KingsOneState {
    pub solomon_anointed: bool,
    pub adonijah_claimed_throne: bool,
    pub presiding_priest: Option<Id>,
    pub hiram_treaty: bool,
    pub temple: TempleStatus,
    pub temple_dimensions_cubits: Option<(u8, u8, u8)>,
    pub temple_furnishings_deposited: bool,
    pub temple_ark_installed: bool,
    pub temple_dedication_month: Option<u8>,
    pub solomon_judgment_rendered: bool,
    pub solomon_turns_to_other_gods: bool,
    pub kingdom_divided: bool,
    pub north_capital: Option<Place>,
    pub jeroboam_shrines: BTreeSet<Place>,
    pub drought: bool,
    pub elisha_called: bool,
    pub naboth_vineyard_taken_by: Option<Id>,
    pub ahab_judgment_deferred: bool,
}

pub(crate) fn north(w: &mut World, id: Id, name: &'static str) {
    if w.record(id, name).life == crate::Life::Unstated {
        w.person_mut(id).life = crate::Life::Alive;
    }
    w.samuel1.king_of_israel = Some(id);
}
pub(crate) fn south(w: &mut World, id: Id, name: &'static str) {
    if w.record(id, name).life == crate::Life::Unstated {
        w.person_mut(id).life = crate::Life::Alive;
    }
    w.samuel2.king_of_judah = Some(id);
}
