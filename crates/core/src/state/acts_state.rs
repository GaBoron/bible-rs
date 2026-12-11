use crate::world::{Id, Place};
use std::collections::BTreeSet;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ActsState {
    pub ascension: bool,
    pub apostles_after_lot: BTreeSet<Id>,
    pub pentecost: bool,
    pub pentecost_added_about: Option<u16>,
    pub stephen_died: bool,
    pub saul_blind: bool,
    pub saul_baptized: bool,
    pub cornelius_household_baptized: bool,
    pub christians_first_called_at: Option<Place>,
    pub gentile_letter_dispatched: bool,
    pub pauls_custody: Option<Place>,
    pub caesar_appeal: bool,
    pub rome_residence_years: Option<u8>,
}
