use crate::world::Id;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct NehemiahState {
    pub travel_and_timber_letters: bool,
    pub wall_begun: bool,
    pub wall_elapsed_days: Option<u8>,
    pub wall_dedicated: bool,
    pub governor: Option<Id>,
    pub register_matches_ezra_total: bool,
    pub debt_restoration_sworn: bool,
    pub ezra_read_publicly: bool,
    pub covenant_signed: bool,
    pub sabbath_trade_restricted: bool,
    pub stores_refilled_after_room_cleansed: bool,
}
