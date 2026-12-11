#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct LukeState {
    pub temple_presentation_recount: bool,
    pub nain_son_raised: bool,
    pub zacchaeus_received_jesus: bool,
    pub zacchaeus_pledge: Option<(u8, u8)>,
    pub emmaus_appearance_reported: bool,
    pub ascension_reported: bool,
}
