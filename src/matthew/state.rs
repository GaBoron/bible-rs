use crate::world::{Id, Place};
use std::collections::BTreeSet;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MatthewState {
    pub birthplace: Option<Place>,
    pub baptized_by: Option<Id>,
    pub first_followers: BTreeSet<Id>,
    pub feedings: Vec<(u16, u8)>,
    pub rulers_daughter_rose: bool,
    pub twelve: BTreeSet<Id>,
    pub peter_confession: bool,
    pub supper_held: bool,
    pub betrayed: bool,
    pub crucifixion_recorded: bool,
    pub burial_place: Option<Place>,
    pub tomb_empty: bool,
    pub risen: bool,
    pub commission_given: bool,
}
