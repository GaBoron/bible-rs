use crate::world::Id;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SecondTemple {
    #[default]
    NotBegun,
    Foundation,
    Halted,
    Resumed,
    Dedicated,
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EzraState {
    pub return_permission_reused: bool,
    pub first_assembly_reported: Option<u32>,
    pub first_return_leaders: Option<(Id, Id)>,
    pub altar_erected: bool,
    pub second_temple: SecondTemple,
    pub darius_confirmed_permission: bool,
    pub temple_completion: Option<(u8, u8, u8)>,
    pub ezra_arrived: bool,
    pub entrusted_goods_delivered: bool,
    pub marriage_inquiry_completed: bool,
}
