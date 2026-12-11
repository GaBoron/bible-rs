use crate::world::Id;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Addressee {
    Person(Id),
    AssemblyInHouseOf(Id),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BasisForReception {
    BelovedBrother,
    AsTheSenderIfPartners,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OfferedObligation {
    IfAnyWrongOrDebt {
        account_of: Id,
        offered_to_repay: bool,
    },
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Appeal {
    pub concerns: Id,
    pub sent_back_by: Id,
    pub requested_reception: Vec<BasisForReception>,
    pub asks_for_voluntary_consent: bool,
    pub proposed_obligation: Option<OfferedObligation>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LetterToPhilemon {
    pub primary_sender: Id,
    pub associated_sender: Id,
    pub recipients: Vec<Addressee>,
    pub appeal: Option<Appeal>,
    pub guest_room_requested_for: Option<Id>,
    pub senders_of_greetings: Vec<Id>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PhilemonState {
    pub onesimus_commended: bool,
    pub any_debt_offered_on_pauls_account: bool,
    pub correspondence: Option<LetterToPhilemon>,
}
