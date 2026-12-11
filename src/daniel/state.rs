use crate::world::Id;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct DanielState {
    pub trainees: Vec<Id>,
    pub trial_days: Option<u8>,
    pub daniel_governor_in_babylon: bool,
    pub companions_delivered: bool,
    pub belshazzar_vessels_reported: bool,
    pub ruler_in_account: Option<Id>,
    pub daniel_in_lions_den: bool,
    pub daniel_released: bool,
    pub recorded_vision_reigns: Vec<Id>,
}
