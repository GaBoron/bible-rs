#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JonahState {
    pub days_inside_fish: Option<u8>,
    pub released_to_dry_land: bool,
    pub warning_given: bool,
    pub nineveh_turned: bool,
    pub nineveh_spared_in_this_account: bool,
    pub shade_vine_withers: bool,
}
