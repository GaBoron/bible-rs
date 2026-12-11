use crate::world::{Id, Place};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct JoshuaState {
    pub jordan_crossed: bool,
    pub jordan_water_restored: bool,
    pub crossing_month_day: Option<(u8, u8)>,
    pub ark_location: Option<Place>,
    pub gilgal_memorial_stones: Option<u8>,
    pub rahab_pledge: bool,
    pub rahab_marked_house: bool,
    pub rahab_protected: bool,
    pub gilgal_passover_day: Option<u8>,
    pub manna_ceased: bool,
    pub achan_concealed_goods: bool,
    pub achan_goods_recovered: bool,
    pub ebal_law_copied: bool,
    pub assembly_mountains: Option<(Place, Place)>,
    pub gibeon_oath: bool,
    pub gibeon_known_neighbor: bool,
    pub gibeon_spared: bool,
    pub gibeon_assisted: bool,
    pub campaign_rest: bool,
    pub still_unpossessed: bool,
    pub inheritances_west: BTreeSet<&'static str>,
    pub allotment_by_tribe: BTreeMap<&'static str, Place>,
    pub caleb_fields_retained: bool,
    pub sanctuary_location: Option<Place>,
    pub levite_cities_by_clan: BTreeMap<&'static str, u8>,
    pub refuge_cities: BTreeSet<Place>,
    pub former_high_priest: Option<Id>,
    pub witness_altar: Option<Place>,
    pub eastern_altar_dispute_resolved: bool,
    pub shechem_covenant: bool,
    pub joseph_reburied: bool,
}

/// Judges 1 recounts this same marriage; use the existing identities.
pub(crate) fn marry_othniel_and_achsah(w: &mut crate::World) {
    w.record("Kenaz (father of Othniel)", "Kenaz");
    w.parentage("Kenaz (father of Othniel)", "Othniel", "Othniel");
    w.parentage("Caleb", "Achsah", "Achsah");
    w.marry("Othniel", "Achsah");
}
