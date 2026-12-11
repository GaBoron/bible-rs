use crate::world::Place;
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EzekielState {
    pub among_exiles_at: Option<Place>,
    pub first_vision: bool,
    pub watchman_commission: bool,
    pub wife_died: bool,
    pub fall_report_received: bool,
    pub restored_bones_seen_in_vision: bool,
    pub temple_seen_in_vision: bool,
    /// Dimensions of the city in the vision, never physical assets.
    pub vision_city_side_reeds: Option<u16>,
    pub vision_city_perimeter_reeds: Option<u32>,
}
