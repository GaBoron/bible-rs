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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SodomAppeal {
    pub mediator: Id,
    pub agreed_counts: Vec<u8>,
}

impl SodomAppeal {
    /// True means the stated condition would be met; false is not a verdict.
    /// The number of people actually found is not given by this dialogue.
    pub fn condition_met(&self, righteous_for_evaluation: u32) -> Option<bool> {
        self.agreed_counts
            .last()
            .map(|&minimum| righteous_for_evaluation >= u32::from(minimum))
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SodomDeparture {
    pub led_out: Vec<Id>,
    pub offered_refuge: Option<Place>,
    pub granted_refuge: Option<Place>,
    pub arrival_named_at_refuge: Option<Id>,
    pub later_companions_in_cave: Vec<Id>,
    pub later_hiding_place: Option<Place>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GerarHandover {
    pub ruler: Id,
    pub woman: Id,
    pub sent_to_restore_her: bool,
    pub restored_to: Option<Id>,
    pub silver_pieces_reported: Option<u16>,
    pub healed_household_members: Option<[&'static str; 3]>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum WaterProvision {
    TakenOnDeparture,
    Spent,
    RefilledAndShared,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WildernessProvision {
    pub parent: Id,
    pub child: Id,
    pub region: Place,
    pub water: Vec<WaterProvision>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct WellWitness {
    pub claimant: Id,
    pub counterpart: Id,
    pub place: Place,
    pub ewe_lambs_set_apart: u8,
    /// The lambs are evidence of the claimant digging the well, not a price.
    pub designated_as_testimony: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MoriahOutcome {
    pub person_spared: Id,
    pub place: Place,
    pub substitute: &'static str,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MarriageEmbassy {
    pub envoy: Id,
    pub caravan_camels: u8,
    pub watered_camels: u8,
    pub selected: Id,
    pub personally_consented: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BirthrightTransfer {
    pub from: Id,
    pub to: Id,
    pub received_food: [&'static str; 2],
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlockSpecies {
    Sheep,
    Goat,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Coat {
    Dark,
    Speckled,
    Spotted,
    Streaked,
    Plain,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlockWage {
    pub sheep: &'static [Coat],
    pub goats: &'static [Coat],
}

impl FlockWage {
    /// Classifies a candidate under the initial Genesis 30 agreement only.
    /// Later reported changes do not prove that any particular animal was due.
    pub fn accepts(self, animal: FlockSpecies, coat: Coat) -> bool {
        match animal {
            FlockSpecies::Sheep => self.sheep.contains(&coat),
            FlockSpecies::Goat => self.goats.contains(&coat),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LabanServiceReport {
    pub household_service_years: u8,
    pub flock_service_years: u8,
    pub wage_changes_reported: u8,
}

impl LabanServiceReport {
    pub fn total_years(self) -> u16 {
        u16::from(self.household_service_years) + u16::from(self.flock_service_years)
    }
}
