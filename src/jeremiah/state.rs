use crate::world::Place;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scroll {
    #[default]
    NotWritten,
    Written,
    Burned,
    Rewritten,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JeremiahState {
    pub commission: bool,
    pub exile_letter_sent: bool,
    pub field_price_shekels: Option<u8>,
    pub deed_held_by_baruch: bool,
    pub deed_to_be_preserved: bool,
    pub scroll: Scroll,
    /// The prophet's whereabouts inside this earlier account.
    pub scene: Option<Place>,
    pub prisoner: bool,
    pub jerusalem_fall_recount: bool,
    pub jehoiachin_release_recount: bool,
}
