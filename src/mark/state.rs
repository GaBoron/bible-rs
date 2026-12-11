#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct MarkState {
    pub baptism_recount: bool,
    pub feeding_baskets_reported: Option<u8>,
    pub crucifixion_recount: bool,
    pub tomb_announcement: bool,
    pub ascension_report: bool,
}
