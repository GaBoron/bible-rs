//! What Moab changes, and the rules it hands on without executing them.

use crate::world::{Id, Place};
use std::collections::BTreeSet;

pub const NEBO: Place = "Mount Nebo";
pub const MOAB_VALLEY: Place = "valley in Moab opposite Beth Peor";

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TitheRoute {
    LocalDistribution,
    ChosenPlaceInKind,
    ExchangeForMoney,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DeuteronomyState {
    /// Year of the wilderness reckoning, month, day (1:3).
    pub address_date: Option<(u8, u8, u8)>,
    pub eastern_refuge_cities: BTreeSet<Place>,
    pub western_refuge_cities_required: Option<u8>,
    pub additional_refuge_cities_if_enlarged: Option<u8>,
    /// The command names a future chosen place, not a current sanctuary address.
    pub offerings_at_chosen_place: bool,
    pub local_tithe_interval: Option<u8>,
    pub long_journey_tithe_exchange: bool,
    pub debt_release_interval: Option<u8>,
    pub domestic_service_years: Option<u8>,
    pub annual_assemblies: Option<[&'static str; 3]>,
    pub capital_witness_minimum: Option<u8>,
    pub civil_witness_minimum: Option<u8>,
    /// Deut 21:17, in units of one younger son's portion.
    pub firstborn_portions: Option<u8>,
    pub poor_borrower_pledge_return_at_sunset: bool,
    pub first_fruits_presentation_required: bool,
    pub mountains_for_blessing_and_curse: Option<(Place, Place)>,
    pub gerizim_tribes: Option<[&'static str; 6]>,
    pub ebal_tribes: Option<[&'static str; 6]>,
    /// A distinct covenant, without replacing Sinai or inventing a new population.
    pub moab_covenant_place: Option<Place>,
    pub covenant_includes_absent: bool,
    pub covenant_choice_proclaimed: bool,
    pub public_charge_to_joshua: Option<Id>,
    pub tent_commission: Option<Id>,
    pub public_reading_interval: Option<u8>,
    pub law_delivered_to_priests_and_elders: bool,
    /// 31:26 commands placement. It does not narrate that the book was placed there.
    pub law_to_be_set_beside_ark: bool,
    pub song_taught: bool,
    pub song_reciters: BTreeSet<Id>,
    pub moses_ascent_command: Option<Place>,
    pub moses_saw_promised_land: bool,
    /// The region is given, but the burial site's coordinates are not.
    pub moses_burial_region: Option<Place>,
    pub mourning_days_for_moses: Option<u8>,
    pub recognized_leader: Option<Id>,
}

impl DeuteronomyState {
    /// Switch the destination at the third year, not when Moses states the rule.
    /// Year 1 starts the cycle; callers provide the actual year and journey condition.
    pub fn tithe_route(&self, year: u32, too_far_to_carry: bool) -> Option<TitheRoute> {
        let cycle = u32::from(self.local_tithe_interval?);
        if year == 0 || cycle == 0 {
            return None;
        }
        Some(if year % cycle == 0 {
            TitheRoute::LocalDistribution
        } else if too_far_to_carry && self.long_journey_tithe_exchange {
            TitheRoute::ExchangeForMoney
        } else {
            TitheRoute::ChosenPlaceInKind
        })
    }

    /// Deut 15 distinguishes claims against a countryman from those against a foreigner.
    /// This evaluates a claim supplied by the caller; the address itself cancels no debt.
    pub fn remits_claim(&self, year: u32, countryman: bool) -> Option<bool> {
        let cycle = u32::from(self.debt_release_interval?);
        (year > 0 && cycle > 0).then(|| countryman && year % cycle == 0)
    }

    pub fn enough_witnesses(&self, capital: bool, independent_witnesses: u8) -> Option<bool> {
        let minimum = if capital {
            self.capital_witness_minimum?
        } else {
            self.civil_witness_minimum?
        };
        Some(independent_witnesses >= minimum)
    }

    /// Eligibility criterion from 4:42 and 19:4; not a ruling on any named death.
    pub fn eligible_for_refuge(&self, unintentional: bool, prior_hatred: bool) -> Option<bool> {
        (!self.eastern_refuge_cities.is_empty()).then_some(unintentional && !prior_hatred)
    }

    /// Deut 21:15–17: (portions, total portions) in the disputed birthright case.
    /// Supply the inheriting sons' count and the son's one-based birth rank, not
    /// a preferred heir. This neither selects heirs nor rounds indivisible assets.
    pub fn inheritance_share(&self, sons: u32, birth_rank: u32) -> Option<(u64, u64)> {
        let firstborn = u64::from(self.firstborn_portions?);
        if firstborn < 2 || sons < 2 || !(1..=sons).contains(&birth_rank) {
            return None;
        }
        let portions = if birth_rank == 1 { firstborn } else { 1 };
        Some((portions, firstborn + u64::from(sons - 1)))
    }

    /// The year must be the year of release, and the assembly the Feast of Booths.
    pub fn law_reading_due(&self, year: u32, feast: &str) -> Option<bool> {
        let cycle = u32::from(self.public_reading_interval?);
        (year > 0 && cycle > 0).then(|| year % cycle == 0 && feast == "Booths")
    }
}
