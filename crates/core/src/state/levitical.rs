//! Selected legal rules and historical outcomes of Leviticus.
//! Recording a prescription does not execute it or populate the camp with hypothetical cases.

use crate::world::Id;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Offering {
    Burnt,
    Grain,
    Peace,
    Sin,
    Guilt,
    Ordination,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Animal {
    Cattle,
    Sheep,
    Goat,
    Turtledove,
    YoungPigeon,
    Other,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Means {
    Flock,
    Birds,
    Flour,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeacePurpose {
    Thanksgiving,
    Vow,
    Freewill,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PeacePortion {
    Eat,
    Burn,
    NotAccepted,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BloodDestination {
    OuterAltar,
    InsideTent,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SinPortion {
    EatAtSanctuary,
    Burn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Inspection {
    Clean,
    Unclean,
    ReinspectAfter(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CalendarRule {
    Date { month: u8, day: u8 },
    AfterFirstSheaf { elapsed_days: u8 },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Estate {
    Field,
    UnwalledHouse,
    WalledHouse,
    LeviteHouse,
    LevitePasture,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JubileeTreatment {
    Returns,
    DoesNotReturn,
    MayNotBeSold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VowSchedule {
    Male,
    Female,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Verdict {
    AwaitingInstruction,
    Ordered,
    CarriedOut,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PeaceRules {
    pub thanksgiving_last_day: u8,
    pub vow_last_day: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Ordination {
    pub required_days: u8,
    pub completed_days: u8,
    pub first_service_day: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct AtonementRule {
    pub month: u8,
    pub day: u8,
    pub incense_required_within_veil: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct JubileeRule {
    pub land_sabbath_years: u8,
    pub cycles: u8,
    pub jubilee_year: u8,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BreadRule {
    pub rows: u8,
    pub loaves_per_row: u8,
    pub ephah_tenths_per_loaf: u8,
    pub renew_on_sabbath: bool,
}

impl BreadRule {
    pub fn flour_ephah_tenths(self) -> u16 {
        u16::from(self.rows)
            * u16::from(self.loaves_per_row)
            * u16::from(self.ephah_tenths_per_loaf)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LeviticusState {
    pub first_instruction_from_tent: bool,
    pub prescribed_offerings: BTreeSet<Offering>,
    pub sin_offering_cases: BTreeMap<&'static str, Animal>,
    pub individual_ewe_alternative: bool,
    pub confession_offering_scale_given: bool,
    pub grain_requires_covenant_salt: bool,
    pub blood_forbidden_as_food: bool,
    pub fat_of_sacrificial_livestock_forbidden: bool,
    pub continued_altar_fire: bool,
    pub sin_portion_rule_established: bool,
    pub restitution_extra_fraction_denominator: Option<u8>,
    pub restitution_for_wronging_neighbour: bool,
    pub peace_rules: Option<PeaceRules>,
    pub peace_offering_priestly_portions: Option<(&'static str, &'static str)>,
    pub ordination: Option<Ordination>,
    pub ordination_candidates: BTreeSet<Id>,
    pub priests_in_service: BTreeSet<Id>,
    pub high_priest_in_service: Option<Id>,
    pub altar_purified: bool,
    pub inaugural_offerings: BTreeSet<Offering>,
    pub glory_seen_at_first_service: bool,
    pub unauthorized_incense_by: BTreeSet<Id>,
    pub priestly_entry_requires_sobriety: bool,
    pub congregation_goat_blood: Option<BloodDestination>,
    pub congregation_goat_burned: bool,
    pub moses_accepts_aarons_explanation: bool,
    pub dietary_rules_given: bool,
    pub postpartum_days: Option<[(u8, u8); 2]>,
    pub inspection_interval_days: Option<u8>,
    pub cleansing_return_wait_days: Option<u8>,
    pub canaan_house_inspections_prescribed: bool,
    pub contact_washing_until_evening: bool,
    pub discharge_clear_wait_days: Option<u8>,
    pub atonement: Option<AtonementRule>,
    pub atonement_addresses_priestly_deaths: bool,
    /// Lev 16:34 reports obedience but does not provide a dated series of observances.
    pub atonement_command_carried_out_reported: bool,
    pub camp_slaughter_rule: bool,
    pub resident_blood_rule: bool,
    pub canaan_obligations_given: bool,
    pub gleaning_for_poor_and_sojourner: bool,
    pub resident_neighbor_protected: bool,
    pub just_measures_required: bool,
    pub sanctions_declared: bool,
    pub priestly_food_separate_from_altar_access: bool,
    pub holy_food_extra_fraction_denominator: Option<u8>,
    pub minimum_offering_age_days: Option<u8>,
    pub feasts: BTreeMap<&'static str, CalendarRule>,
    pub bread: Option<BreadRule>,
    pub evening_to_morning_lamp_caretaker: Option<Id>,
    pub blasphemy_case: Option<Verdict>,
    pub blasphemy_case_accused: Option<Id>,
    pub same_judgment_for_resident_and_native: bool,
    pub jubilee: Option<JubileeRule>,
    pub jubilee_proclamation: Option<CalendarRule>,
    pub proclaimed_blessings_and_warnings: bool,
    pub covenant_remembrance_promised_for: BTreeSet<Id>,
    pub valuation_gerahs_per_shekel: Option<u8>,
    pub redemption_extra_fraction_denominator: Option<u8>,
    pub livestock_tithe_interval: Option<u8>,
    pub commands_concluded_at_sinai: bool,
}

impl LeviticusState {
    /// Lev 1 treats herd/flock animals differently from the two specified birds.
    pub fn burnt_offering_allowed(
        &self,
        animal: Animal,
        male: bool,
        without_defect: bool,
    ) -> Option<bool> {
        self.prescribed_offerings
            .contains(&Offering::Burnt)
            .then(|| match animal {
                Animal::Cattle | Animal::Sheep | Animal::Goat => male && without_defect,
                Animal::Turtledove | Animal::YoungPigeon => true,
                Animal::Other => false,
            })
    }

    /// Lev 5: guilt in the listed cases is followed by confession and a means-based offering.
    pub fn confession_offering(
        &self,
        can_afford_flock: bool,
        can_afford_birds: bool,
    ) -> Option<Means> {
        self.confession_offering_scale_given
            .then_some(if can_afford_flock {
                Means::Flock
            } else if can_afford_birds {
                Means::Birds
            } else {
                Means::Flour
            })
    }

    /// Return the exact statutory amount in gerahs, not a rounded shekel figure.
    pub fn restitution_gerahs(&self, principal_shekels: u32, gerahs_per_shekel: u8) -> Option<u64> {
        self.restitution_with(
            principal_shekels,
            gerahs_per_shekel,
            self.restitution_extra_fraction_denominator?,
        )
    }

    pub fn peace_portion(
        &self,
        purpose: PeacePurpose,
        day: u8,
        touched_unclean: bool,
        attempted_to_eat: bool,
    ) -> Option<PeacePortion> {
        let rules = self.peace_rules?;
        if day == 0 {
            return None;
        }
        let last = match purpose {
            PeacePurpose::Thanksgiving => rules.thanksgiving_last_day,
            PeacePurpose::Vow | PeacePurpose::Freewill => rules.vow_last_day,
        };
        Some(if touched_unclean {
            PeacePortion::Burn
        } else if day <= last {
            PeacePortion::Eat
        } else if day == 3 && attempted_to_eat {
            PeacePortion::NotAccepted
        } else {
            PeacePortion::Burn
        })
    }

    pub fn sin_portion(&self, blood: BloodDestination) -> Option<SinPortion> {
        self.sin_portion_rule_established.then_some(match blood {
            BloodDestination::OuterAltar => SinPortion::EatAtSanctuary,
            BloodDestination::InsideTent => SinPortion::Burn,
        })
    }

    /// Acts on the particular bright spot of Lev 13:3–6, not every condition in the chapter.
    pub fn inspect_bright_spot(
        &self,
        deeper: bool,
        white_hair: bool,
        spread: bool,
        faded_after_recheck: bool,
    ) -> Option<Inspection> {
        let days = self.inspection_interval_days?;
        Some(if (deeper && white_hair) || spread {
            Inspection::Unclean
        } else if faded_after_recheck {
            Inspection::Clean
        } else {
            Inspection::ReinspectAfter(days)
        })
    }

    /// Only the conjunction named in Lev 11:3 is applied to land animals here.
    pub fn land_animal_edible(&self, divided_hoof: bool, chews_cud: bool) -> Option<bool> {
        self.dietary_rules_given
            .then_some(divided_hoof && chews_cud)
    }

    pub fn fish_edible(&self, fins: bool, scales: bool) -> Option<bool> {
        self.dietary_rules_given.then_some(fins && scales)
    }

    pub fn postpartum_durations(&self, male_child: bool) -> Option<(u8, u8)> {
        Some(self.postpartum_days?[usize::from(!male_child)])
    }

    /// The statute is a constraint, not an event that changes the current calendar.
    pub fn allows_sanctuary_entry_for_atonement(
        &self,
        priest: Id,
        month: u8,
        day: u8,
        incense_present: bool,
    ) -> Option<bool> {
        let rule = self.atonement?;
        Some(
            self.high_priest_in_service == Some(priest)
                && self.priests_in_service.contains(priest)
                && rule.month == month
                && rule.day == day
                && (!rule.incense_required_within_veil || incense_present),
        )
    }

    pub fn jubilee_treatment(&self, estate: Estate) -> Option<JubileeTreatment> {
        self.jubilee?;
        Some(match estate {
            Estate::WalledHouse => JubileeTreatment::DoesNotReturn,
            Estate::LevitePasture => JubileeTreatment::MayNotBeSold,
            Estate::Field | Estate::UnwalledHouse | Estate::LeviteHouse => {
                JubileeTreatment::Returns
            }
        })
    }

    /// Retain the fraction on prorated redemptions: (numerator, denominator).
    pub fn service_redemption(
        &self,
        paid_gerahs: u32,
        years_sold: u8,
        years_left: u8,
    ) -> Option<(u64, u8)> {
        let rule = self.jubilee?;
        if years_sold == 0 || years_sold >= rule.jubilee_year || years_left > years_sold {
            return None;
        }
        Some((u64::from(paid_gerahs) * u64::from(years_left), years_sold))
    }

    /// Lev 27 age bands, in completed months; priestly hardship valuation is separate.
    pub fn standard_vow_gerahs(&self, age_months: u16, band: VowSchedule) -> Option<u32> {
        let unit = u32::from(self.valuation_gerahs_per_shekel?);
        let (male, female) = match age_months {
            0 => return None,
            1..60 => (5, 3),
            60..240 => (20, 10),
            240..720 => (50, 30),
            _ => (15, 10),
        };
        Some(
            unit * match band {
                VowSchedule::Male => male,
                VowSchedule::Female => female,
            },
        )
    }

    /// Select successive tenths of a real sequence, without ranking or exchanging animals.
    pub fn livestock_tithe<T>(&self, herd: impl IntoIterator<Item = T>) -> Option<Vec<T>> {
        let every = usize::from(self.livestock_tithe_interval?);
        let skip = every.checked_sub(1)?;
        Some(herd.into_iter().skip(skip).step_by(every).collect())
    }

    pub fn redemption_gerahs(&self, valuation_shekels: u32) -> Option<u64> {
        self.restitution_with(
            valuation_shekels,
            self.valuation_gerahs_per_shekel?,
            self.redemption_extra_fraction_denominator?,
        )
    }

    fn restitution_with(&self, shekels: u32, unit: u8, denominator: u8) -> Option<u64> {
        let value = u64::from(shekels) * u64::from(unit);
        let denominator = u64::from(denominator);
        (value.checked_rem(denominator)? == 0).then(|| value + value / denominator)
    }
}
