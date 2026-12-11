use crate::world::Id;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EstherState {
    /// This court account supplies its own frame; it does not rewind Jerusalem.
    pub queen: Option<Id>,
    pub mordecai_warning_recorded: bool,
    pub decree_against_jews: bool,
    pub warning_rewarded: bool,
    pub esther_petition_heard: bool,
    pub haman_estate_steward: Option<Id>,
    pub counter_decree_sent: bool,
    pub purim_days_of_adar: Option<(u8, u8)>,
    pub second_to_ahasuerus: Option<Id>,
}
