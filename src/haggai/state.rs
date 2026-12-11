use crate::world::Id;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HaggaiState {
    pub builders_addressed: Option<(Id, Id)>,
    pub renewed_work_date: Option<(u8, u8, u8)>,
    pub signet_promise_given: bool,
}
