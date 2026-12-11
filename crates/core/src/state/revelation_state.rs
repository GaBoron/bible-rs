use crate::world::Place;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct RevelationState {
    pub witness_location: Option<Place>,
    pub addressed_assemblies: Vec<&'static str>,
    pub throne_vision: bool,
    pub seventh_seal_seen: bool,
    pub seventh_trumpet_heard: bool,
    pub bowls_seen: Option<u8>,
    pub holy_city_seen: bool,
    /// The vision reports these; neither field is a survey of physical Jerusalem.
    pub city_measure_stadia: Option<u32>,
    pub final_invitation: bool,
}
