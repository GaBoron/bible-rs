use crate::world::{Id, Place};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SaulEstateOrder {
    #[default]
    Unstated,
    RestoredToJonathanSon,
    GrantedToZiba,
    DivideBetweenThem,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SamuelTwoState {
    /// The messenger's account is reported without overriding the previous scene.
    pub amalekite_claimed_to_kill_saul: bool,
    pub saul_lament: bool,
    pub king_of_judah: Option<Id>,
    pub ishbosheth_reign_years: Option<u8>,
    pub united_at_hebron: bool,
    pub capital: Option<Place>,
    pub ark_stay_months: Option<u8>,
    pub davidic_promise: bool,
    pub saul_estate_order: SaulEstateOrder,
    pub jonathan_son_at_royal_table: bool,
    pub uriah_death_order_sent: bool,
    pub nathan_confronted_david: bool,
    pub absalom_restored_to_court: bool,
    pub competing_claimant: Option<Id>,
    pub david_in_exile: bool,
    pub sheba_rebellion: bool,
    pub saul_bones_reinterred: bool,
    pub gibeon_oath_remembered: bool,
    pub jonathan_son_spared: bool,
    /// The two counts reported by Joab, not the entire population.
    pub reported_census: Option<(u32, u32)>,
    pub plague_relented: bool,
    pub threshing_floor_purchase_shekels: Option<u16>,
    pub plague_removed: bool,
}
