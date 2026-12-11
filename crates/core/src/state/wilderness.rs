//! The wilderness ledger. Recorded commands, reported totals and enacted changes
//! are separate; a retrospective itinerary does not move the camp a second time.

use crate::World;
use crate::world::{Id, Place};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Side {
    East,
    South,
    West,
    North,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Census {
    pub enrolled_by_tribe: BTreeMap<&'static str, u32>,
    pub minimum_years: u8,
}

impl Census {
    pub fn new(minimum_years: u8, counts: &[(&'static str, u32)]) -> Self {
        Self {
            enrolled_by_tribe: counts.iter().copied().collect(),
            minimum_years,
        }
    }

    pub fn total(&self) -> u32 {
        self.enrolled_by_tribe.values().sum()
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FirstbornRedemption {
    pub reported_levites: u32,
    pub firstborn: u32,
    pub gerahs_per_head: u32,
}

impl FirstbornRedemption {
    pub fn excess(self) -> u32 {
        self.firstborn.saturating_sub(self.reported_levites)
    }

    pub fn total_gerahs(self) -> u32 {
        self.excess() * self.gerahs_per_head
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ScoutReport {
    Encouraging,
    Discouraging,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MidianInventory {
    pub sheep: u32,
    pub cattle: u32,
    pub donkeys: u32,
    /// Historical count of captives in the passage, not fictional persons or property.
    pub captives: u32,
}

impl MidianInventory {
    pub fn exact_share(self, divisor: u32) -> Option<Self> {
        if divisor == 0
            || [self.sheep, self.cattle, self.donkeys, self.captives]
                .into_iter()
                .any(|n| n % divisor != 0)
        {
            return None;
        }
        Some(Self {
            sheep: self.sheep / divisor,
            cattle: self.cattle / divisor,
            donkeys: self.donkeys / divisor,
            captives: self.captives / divisor,
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DedicationAnimals {
    pub bulls: u16,
    pub rams: u16,
    pub male_goats: u16,
    pub yearling_male_lambs: u16,
}

impl DedicationAnimals {
    pub const fn new(bulls: u16, rams: u16, male_goats: u16, yearling_male_lambs: u16) -> Self {
        Self {
            bulls,
            rams,
            male_goats,
            yearling_male_lambs,
        }
    }

    fn checked_add(self, other: Self) -> Option<Self> {
        Some(Self {
            bulls: self.bulls.checked_add(other.bulls)?,
            rams: self.rams.checked_add(other.rams)?,
            male_goats: self.male_goats.checked_add(other.male_goats)?,
            yearling_male_lambs: self
                .yearling_male_lambs
                .checked_add(other.yearling_male_lambs)?,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DedicationGift {
    pub day: u8,
    pub prince: Id,
    pub tribe: &'static str,
    pub silver_platter_shekels: u16,
    pub silver_bowl_shekels: u16,
    pub gold_ladle_shekels: u16,
    pub grain_offering_in_silver_vessels: bool,
    pub incense_in_gold_ladle: bool,
    pub burnt: DedicationAnimals,
    pub sin: DedicationAnimals,
    pub peace: DedicationAnimals,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DedicationTotals {
    pub silver_platters: u16,
    pub silver_bowls: u16,
    pub gold_ladles: u16,
    pub silver_shekels: u16,
    pub gold_shekels: u16,
    pub burnt: DedicationAnimals,
    pub sin: DedicationAnimals,
    pub peace: DedicationAnimals,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NumbersState {
    pub census_date: Option<(u8, u8, u8)>,
    pub sinai_enrollment: Option<Census>,
    pub sinai_census_heads: BTreeMap<&'static str, Id>,
    pub moab_enrollment: Option<Census>,
    pub camp_quarters: BTreeMap<Side, [&'static str; 3]>,
    pub march_order: Vec<&'static str>,
    pub levites_under_priest: Option<Id>,
    pub levite_house_counts_at_one_month: BTreeMap<&'static str, u32>,
    pub levite_transport_counts: BTreeMap<&'static str, u32>,
    pub firstborn_substitution: Option<FirstbornRedemption>,
    pub redemption_delivered_to: Option<Id>,
    pub levite_transport_ages: Option<(u8, u8)>,
    pub levite_service_ages: Option<(u8, u8)>,
    pub transport_roles: BTreeMap<&'static str, &'static str>,
    pub transport_wagons_oxen: BTreeMap<&'static str, (u8, u8)>,
    pub camp_separation_enacted: bool,
    pub restitution_if_no_kin_to_priest: bool,
    pub nazirite_rules_given: bool,
    pub priestly_blessing_entrusted_to: Option<Id>,
    pub altar_dedication_date: Option<(u8, u8, u8)>,
    pub dedication_gifts: Vec<DedicationGift>,
    pub dedication_reported_totals: Option<DedicationTotals>,
    pub dedication_silver_gold_shekels: Option<(u16, u16)>,
    pub levites_cleansed: bool,
    pub levites_serving: bool,
    pub sinai_passover_date: Option<(u8, u8, u8)>,
    pub alternate_passover: Option<(u8, u8)>,
    pub silver_trumpets_prescribed: Option<u8>,
    pub departure_from_sinai: Option<(u8, u8, u8)>,
    pub sharing_moses_burden: Option<u8>,
    pub prophesied_in_camp: BTreeSet<Id>,
    pub quail_reported: bool,
    pub miriam_exclusion_days: Option<u8>,
    pub miriam_returned: bool,
    pub miriam_buried_at: Option<Place>,
    pub scouts: BTreeMap<&'static str, Id>,
    pub scout_trip_days: Option<u8>,
    pub scout_reports: BTreeMap<Id, ScoutReport>,
    pub report_samples: BTreeSet<&'static str>,
    pub entry_exemptions: BTreeSet<Id>,
    pub wandering_years_declared: Option<u8>,
    pub unauthorized_ascent_failed: bool,
    /// (Tenths of an ephah flour, twelfths of a hin each of oil and wine).
    pub offering_accompaniments: BTreeMap<&'static str, (u8, u8)>,
    pub tassels_prescribed: bool,
    pub fortified_altar_cover_from_censers: bool,
    pub recorded_plague_deaths: BTreeMap<&'static str, u32>,
    pub aaron_rod_stored: bool,
    pub levite_tithe_denominator: Option<u8>,
    pub corpse_cleansing_days: Option<(u8, u8)>,
    pub meribah_water_supplied: bool,
    pub meribah_leaders_barred: BTreeSet<Id>,
    pub edom_passage_refused: bool,
    pub aaron_death_date: Option<(u8, u8, u8)>,
    pub bronze_serpent_raised: bool,
    pub occupied_east_jordan: BTreeSet<Place>,
    pub balaam_blessings: Vec<Place>,
    pub baal_peor_joined: bool,
    pub phinehas_priesthood_covenant: bool,
    pub census_continuity_attested: BTreeSet<Id>,
    pub moab_levites_count_at_one_month: Option<u32>,
    pub inheritance_by_lot: bool,
    pub zelophehad_heirs: BTreeSet<Id>,
    pub inheritance_precedence: Vec<&'static str>,
    pub joshua_commissioned_with_eleazar: bool,
    pub daily_lambs: Option<u8>,
    pub extra_sabbath_lambs: Option<u8>,
    pub atonement_additions: Option<(u8, u8, u8, u8)>,
    pub booths_bulls_by_day: Vec<u8>,
    pub same_day_vow_objection_rule: bool,
    pub midian_campaign_contingent: Option<u32>,
    pub midian_inventory: Option<MidianInventory>,
    pub midian_priest_share: Option<MidianInventory>,
    pub midian_levite_share: Option<MidianInventory>,
    pub midian_memorial_gold_shekels: Option<u32>,
    pub eastern_grant_tribes: BTreeSet<&'static str>,
    pub eastern_service_pledged: bool,
    pub eastern_service_fulfilled: bool,
    pub retrospective_itinerary: Vec<(Place, Place)>,
    pub canaan_boundaries: BTreeMap<Side, &'static str>,
    pub allotment_overseers: BTreeSet<Id>,
    pub refuge_cities_per_bank: Option<(u8, u8)>,
    pub other_levite_cities: Option<u8>,
    pub refuge_term_tied_to_high_priest: bool,
    pub stipulation_on_inherited_land: bool,
    pub daughters_remained_in_manasseh: bool,
    pub closes_on_plains_of_moab: bool,
}

impl NumbersState {
    pub fn alternate_passover_for(&self, away: bool, corpse_unclean: bool) -> Option<(u8, u8)> {
        if away || corpse_unclean {
            self.alternate_passover
        } else {
            None
        }
    }

    pub fn levite_tithe_share(&self, received: u32) -> Option<(u32, u32)> {
        let denom = u32::from(self.levite_tithe_denominator?);
        Some((received.checked_div(denom)?, received.checked_rem(denom)?))
    }

    /// The rule starts below the son in the ordering; callers supply observed heirs.
    pub fn inheritance_route(&self, has_son: bool, eligible: &[&str]) -> Option<&'static str> {
        if self.inheritance_precedence.is_empty() {
            return None;
        }
        if has_son {
            return Some("son");
        }
        self.inheritance_precedence
            .iter()
            .copied()
            .find(|r| eligible.contains(r))
    }

    /// Lev 25 does not cancel the Numbers 36 restriction on intertribal transfer.
    pub fn within_inherited_tribe(&self, heir_tribe: &str, spouse_tribe: &str) -> Option<bool> {
        self.stipulation_on_inherited_land
            .then_some(heir_tribe == spouse_tribe)
    }

    pub fn levite_city_total(&self) -> Option<u8> {
        let (east, west) = self.refuge_cities_per_bank?;
        Some(east + west + self.other_levite_cities?)
    }
}

/// Shared current camp inherited from Exodus. Individual moves are only set when named.
/// The itinerary in ch. 33 records past stages and deliberately does not use this.
pub fn encamp(w: &mut World, place: Place) {
    w.places.insert(place);
    w.exodus.camp = Some(place);
}

pub const MOAB: Place = "plains of Moab by the Jordan at Jericho";
pub const DAUGHTERS: &[Id] = &[
    "Mahlah",
    "Noah (daughter of Zelophehad)",
    "Hoglah",
    "Milcah (daughter of Zelophehad)",
    "Tirzah",
];

impl NumbersState {
    /// Sum what was offered rather than multiplying the number of census tribes.
    pub fn dedication_calculated_totals(&self) -> Option<DedicationTotals> {
        if self.dedication_gifts.is_empty() {
            return None;
        }
        let mut totals = DedicationTotals::default();
        // Numbers 7 supplies exactly twelve bounded, day-indexed receipts.
        for g in &self.dedication_gifts {
            totals.silver_platters = totals.silver_platters.checked_add(1)?;
            totals.silver_bowls = totals.silver_bowls.checked_add(1)?;
            totals.gold_ladles = totals.gold_ladles.checked_add(1)?;
            totals.silver_shekels = totals
                .silver_shekels
                .checked_add(g.silver_platter_shekels)?
                .checked_add(g.silver_bowl_shekels)?;
            totals.gold_shekels = totals.gold_shekels.checked_add(g.gold_ladle_shekels)?;
            totals.burnt = totals.burnt.checked_add(g.burnt)?;
            totals.sin = totals.sin.checked_add(g.sin)?;
            totals.peace = totals.peace.checked_add(g.peace)?;
        }
        Some(totals)
    }
}
