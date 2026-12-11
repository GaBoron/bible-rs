use crate::World;
use crate::world::{Id, Place};
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct KingsTwoState {
    pub prophetic_successor: Option<Id>,
    pub naaman_cleansed: bool,
    pub samaria_besieged: bool,
    pub jehu_anointed: bool,
    pub joash_hidden_years: Option<u8>,
    pub temple_repaired: bool,
    pub israel_fell: bool,
    pub northern_exile_destinations: BTreeSet<Place>,
    pub jerusalem_relieved: bool,
    pub hezekiah_promised_years: Option<u8>,
    pub law_book_found_by: Option<Id>,
    pub josiah_renewal: bool,
    pub jerusalem_fell: bool,
    pub governor_after_fall: Option<Id>,
    pub jehoiachin_released: bool,
}

pub(crate) fn succeed(
    w: &mut World,
    old: Id,
    next: Id,
    name: &'static str,
    son: bool,
    north: bool,
) {
    w.record(old, old);
    w.die(old);
    if son {
        w.parentage(old, next, name);
    }
    if north {
        crate::kings1::state::north(w, next, name);
    } else {
        crate::kings1::state::south(w, next, name);
    }
}
