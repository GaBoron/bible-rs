use crate::world::Id;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SamuelOneState {
    pub hannah_vow: bool,
    pub samuel_entrusted_to_eli: bool,
    pub samuel_recognized_prophet: bool,
    pub eli_house_judgment_announced: bool,
    pub ark_captured: bool,
    pub ark_returned: bool,
    pub ark_keeper: Option<Id>,
    pub king_requested: bool,
    pub royal_anointing: Option<Id>,
    pub king_of_israel: Option<Id>,
    pub saul_rejected: bool,
    pub david_anointed: bool,
    pub saul_food_oath: bool,
    pub jonathan_redeemed_by_people: bool,
    pub jonathan_house_covenant: bool,
    pub abiathar_with_david: bool,
    pub saul_spared_times: u8,
    pub ziklag_grant: bool,
    pub ziklag_captives_recovered: bool,
    pub equal_share_rule: bool,
    pub gilboa_reported_deaths: bool,
}

impl SamuelOneState {
    /// 30:24. This rule compares entitlement; it does not assume a known haul.
    pub fn shares_equal(&self, guarded_baggage: bool, went_to_battle: bool) -> Option<bool> {
        self.equal_share_rule
            .then_some(guarded_baggage || went_to_battle)
    }
}
