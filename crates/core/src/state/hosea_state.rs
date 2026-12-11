use crate::world::Id;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HoseaState {
    pub named_children: Vec<Id>,
    /// The narrative does not identify the woman in chapter 3 by name.
    pub silver_payment_shekels: Option<u8>,
}
