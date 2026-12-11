//! Named relationships and attested quantities from the Abraham narrative.

use crate::world::{Covenants, Id, Place};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EgyptEpisodeStage {
    SaraiTakenIntoPalace,
    PharaohOrdersDeparture,
    HouseholdEscortedOut,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EgyptEpisode {
    pub ruler: Id,
    pub woman: Id,
    pub stage: EgyptEpisodeStage,
    /// The ruler's statement in 12:19, not a second enduring spouse in the register.
    pub ruler_says_he_took_her_as_wife: bool,
    pub palace_affliction_reported: bool,
    pub benefits_to_abram: &'static [EgyptianBenefit],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EgyptianBenefit {
    Sheep,
    Cattle,
    MaleDonkeys,
    FemaleDonkeys,
    MaleServants,
    FemaleServants,
    Camels,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LotResidence {
    TentsTowardSodom,
    InSodom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum RescueStage {
    Captured,
    NewsReceived,
    Recovered,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LotRescue {
    pub captive: Id,
    pub rescuing_household: Id,
    pub stage: RescueStage,
    pub trained_household_members: Option<u16>,
    pub neighbors_who_went: &'static [Id],
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SalemEncounter {
    pub host: Id,
    pub guest: Id,
    pub host_city: Place,
    pub food_brought: [&'static str; 2],
    /// Genesis 14:20 supplies a fraction, not the amount or individual line items.
    pub contribution_denominator: Option<u8>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExilePromise {
    pub recipient: Id,
    pub years_of_affliction_stated: u16,
    pub generation_of_return_stated: u8,
    pub service_in_other_land: bool,
    pub leave_with_wealth: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HouseholdOrigin {
    BornInHouse,
    AcquiredIntoHouse,
    OutsideHouse,
}

impl Covenants {
    /// Evaluates the eligible household and the stated minimum separately.
    /// An explicit number of days is required; no modern year-length conversion.
    pub fn abraham_sign_required(
        &self,
        male: bool,
        age_days: u32,
        origin: HouseholdOrigin,
    ) -> Option<bool> {
        let minimum = u32::from(self.abraham_sign_age_days?);
        Some(male && age_days >= minimum && origin != HouseholdOrigin::OutsideHouse)
    }
}
