use crate::world::Id;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuthState {
    pub accompanied_naomi: bool,
    pub gleaning_fieldholder: Option<Id>,
    pub fieldholder_protected_ruth: bool,
    pub gleaning_among_sheaves_allowed: bool,
    pub grain_from_bundles_ordered: bool,
    pub harvests_gleaned_through: Vec<HarvestSeason>,
    pub first_gleaning_about_ephah: Option<u8>,
    pub nearer_redeemer: bool,
    pub nearer_redeemer_declined: bool,
    pub elimelech_estate_redeemed_by: Option<Id>,
    pub obed_nursed_by: Option<Id>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HarvestSeason {
    Barley,
    Wheat,
}
