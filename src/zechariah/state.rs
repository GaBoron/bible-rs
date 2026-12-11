use crate::world::Id;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ZechariahState {
    pub priest_in_vision: Option<Id>,
    pub builder_named: Option<Id>,
    pub priest_crowned_in_sign: Option<Id>,
}
