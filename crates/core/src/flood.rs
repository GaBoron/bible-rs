//! World state for the Genesis flood narrative. Dates are the text's
//! month/day designations within a year of Noah's life, not Gregorian dates.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FloodDate {
    pub year_of_noahs_life: u16,
    pub month: u8,
    pub day: u8,
}

impl FloodDate {
    pub const fn new(year_of_noahs_life: u16, month: u8, day: u8) -> Self {
        Self {
            year_of_noahs_life,
            month,
            day,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArkAnimal {
    Clean,
    NotClean,
    Bird,
}

/// A requirement per kind, not a fabricated count of all animals aboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BoardingRules {
    pub clean_pairs: u8,
    pub not_clean_pairs: u8,
    pub bird_pairs: u8,
}

impl BoardingRules {
    pub const fn pairs(self, animal: ArkAnimal) -> u8 {
        match animal {
            ArkAnimal::Clean => self.clean_pairs,
            ArkAnimal::NotClean => self.not_clean_pairs,
            ArkAnimal::Bird => self.bird_pairs,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DoveFinding {
    NoRestingPlace,
    FreshOliveLeaf,
    DidNotReturn,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct DoveFlight {
    pub days_since_first: u8,
    pub finding: DoveFinding,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FloodChronicle {
    pub began: Option<FloodDate>,
    pub rain_days_and_nights: Option<u8>,
    pub came_to_rest: Option<FloodDate>,
    pub mountain_tops_seen: Option<FloodDate>,
    pub surface_seen_dry: Option<FloodDate>,
    pub earth_reported_dry: Option<FloodDate>,
    pub dove_flights: Vec<DoveFlight>,
}

impl FloodChronicle {
    pub fn first_evidence_of_recession(&self) -> Option<DoveFlight> {
        self.dove_flights
            .iter()
            .copied()
            .find(|flight| flight.finding == DoveFinding::FreshOliveLeaf)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Food {
    GreenPlant,
    AnimalFlesh { blood_present: bool },
}
