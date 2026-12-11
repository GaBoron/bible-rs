use crate::world::{Id, Place};
use std::collections::BTreeMap;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SecondTemple {
    #[default]
    NotBegun,
    Foundation,
    Halted,
    Resumed,
    Dedicated,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum VesselKind {
    GoldPlatter,
    SilverPlatter,
    Knife,
    GoldBowl,
    SecondKindSilverBowl,
    OtherVessel,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct VesselReturn {
    pub released_by: Id,
    pub counted_by: Option<Id>,
    pub entrusted_to: Option<Id>,
    pub carried_to: Option<Place>,
    pub line_items: BTreeMap<VesselKind, u16>,
    /// Ezra 1:11 reports its own aggregate; it is not the sum of 1:9–10.
    pub reported_total: Option<u16>,
}

impl VesselReturn {
    pub fn released_by(king: Id) -> Self {
        Self {
            released_by: king,
            counted_by: None,
            entrusted_to: None,
            carried_to: None,
            line_items: BTreeMap::new(),
            reported_total: None,
        }
    }

    pub fn listed_count(&self) -> Option<u32> {
        (!self.line_items.is_empty())
            .then(|| self.line_items.values().copied().map(u32::from).sum())
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EzraState {
    pub return_permission_reused: bool,
    pub first_vessel_return: Option<VesselReturn>,
    pub first_assembly_reported: Option<u32>,
    pub first_return_leaders: Option<(Id, Id)>,
    pub altar_erected: bool,
    pub second_temple: SecondTemple,
    pub darius_confirmed_permission: bool,
    pub temple_completion: Option<(u8, u8, u8)>,
    pub ezra_arrived: bool,
    pub entrusted_goods_delivered: bool,
    pub marriage_inquiry_completed: bool,
}
