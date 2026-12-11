use crate::world::Id;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct IsaiahState {
    pub vision_commission: bool,
    pub sign_child: Option<Id>,
    pub sign_years: Option<u8>,
    pub assyrian_challenge_reported: bool,
    pub assyrian_departure_reported: bool,
    pub hezekiah_extension_reported: Option<u8>,
    pub babylon_envoys_reported: bool,
}
