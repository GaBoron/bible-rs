#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JohnState {
    pub cana_sign_reported: bool,
    pub lazarus_restored: bool,
    pub peter_denials_reported: Option<u8>,
    pub thomas_witness: bool,
    pub reported_fish: Option<u16>,
    pub peter_charged: bool,
}
