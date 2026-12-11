//! Retrospective records supplement Samuel and Kings without rewinding their end state.
use crate::world::Id;
use std::collections::BTreeSet;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ChroniclesOneState {
    pub saul_house_genealogy_recorded: bool,
    pub gilboa_recount: bool,
    pub david_covenant_recount: bool,
    pub ark_stay_recorded_months: Option<u8>,
    pub ark_carriers: Option<&'static str>,
    pub appointed_singers: BTreeSet<Id>,
    pub davidic_promise_recount: bool,
    pub david_census_report: Option<(u32, u32)>,
    pub site_price_gold_shekels: Option<u16>,
    pub temple_site_identified: bool,
    pub levites_over_work: Option<u32>,
    pub singers_number: Option<u16>,
    pub oversight_reuben_gad_manasseh: Option<u16>,
    pub monthly_division_size: Option<u32>,
    pub temple_plan_recipient: Option<Id>,
    pub solomon_second_anointing_reported: bool,
}
