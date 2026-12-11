use crate::world::{Id, Place};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChroniclesTwoState {
    /// Facts about the first Temple in the retrospective account, not a second building.
    pub first_temple_site: Option<Place>,
    pub dedication_fire_reported: bool,
    pub levites_moved_to_judah: bool,
    pub asa_covenant_reported: bool,
    pub jehoshaphat_judges_appointed: bool,
    pub jehoiada_covenant_reported: bool,
    pub jehoiada_repaired_temple: bool,
    pub hezekiah_doors_reopened: bool,
    pub hezekiah_passover: Option<(u8, u8)>,
    pub manasseh_humbled: bool,
    pub manasseh_restored_reported: bool,
    pub law_book_read_to_josiah: bool,
    pub josiah_passover: Option<(u8, u8)>,
    pub exile_until_persia_reported: bool,
    pub rebuild_permission_from: Option<Id>,
    pub rebuild_permission_for: Option<Place>,
}
