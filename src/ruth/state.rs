use crate::world::Id;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RuthState {
    pub accompanied_naomi: bool,
    pub first_gleaning_about_ephah: Option<u8>,
    pub nearer_redeemer: bool,
    pub nearer_redeemer_declined: bool,
    pub elimelech_estate_redeemed_by: Option<Id>,
    pub obed_nursed_by: Option<Id>,
}
