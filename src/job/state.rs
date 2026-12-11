use crate::world::Id;
use std::collections::BTreeSet;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Livestock {
    pub sheep: u32,
    pub camels: u32,
    pub yokes_of_oxen: u32,
    pub female_donkeys: u32,
}
impl Livestock {
    pub fn doubled(self) -> Self {
        Self {
            sheep: self.sheep * 2,
            camels: self.camels * 2,
            yokes_of_oxen: self.yokes_of_oxen * 2,
            female_donkeys: self.female_donkeys * 2,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JobState {
    pub opening_livestock: Option<Livestock>,
    pub livestock: Option<Livestock>,
    pub children_lost: Option<(u8, u8)>,
    pub children_in_later_household: Option<(u8, u8)>,
    pub afflicted: bool,
    pub companions: BTreeSet<Id>,
    pub silent_days: Option<u8>,
    pub elihu_spoke: bool,
    pub whirlwind_answer: bool,
    pub last_reply: bool,
    pub prayed_for_friends: bool,
    /// Years after restoration, not an invented total lifespan.
    pub years_after_restoration: Option<u16>,
}
