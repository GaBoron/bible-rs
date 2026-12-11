use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Creation {
    pub completed_days: u8,
    pub seventh_day_rest: bool,
    pub light: bool,
    pub sky: bool,
    pub dry_land: bool,
    pub plants: Vec<&'static str>,
    pub lights: Vec<(&'static str, &'static str)>,
    pub habitats: Vec<(&'static str, &'static str)>,
    pub humans_in_divine_image: bool,
}

/// Canonical identity, separate from a changeable display name.
pub type Id = &'static str;
pub type Place = &'static str;
pub const ABRAHAM: Id = "Abram";
pub const SARAH: Id = "Sarai";
pub const LOT_WIFE: Id = "Lot's wife";
pub const ENOCH_CAIN: Id = "Enoch (Cain)";
pub const ENOCH_SETH: Id = "Enoch (Seth)";
pub const LAMECH_CAIN: Id = "Lamech (Cain)";
pub const LAMECH_SETH: Id = "Lamech (Seth)";

/// Taken models Genesis 5:24 without inventing a death.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Life {
    #[default]
    Unstated,
    Alive,
    Dead,
    Taken,
    Transformed,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Clothing {
    #[default]
    None,
    FigLeaves,
    Skins,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Person {
    pub name: &'static str,
    pub aliases: BTreeSet<&'static str>,
    pub life: Life,
    pub place: Option<Place>,
    /// Explicit observations, not a synchronized calendar for the whole cast.
    pub ages: BTreeMap<&'static str, u16>,
    /// A genealogy may close out a lifespan without advancing the current scene.
    pub lifespan: Option<u16>,
    pub parents: BTreeSet<Id>,
    pub adoptive_parents: BTreeSet<Id>,
    pub spouses: BTreeSet<Id>,
    pub assets: BTreeSet<&'static str>,
    pub clothing: Clothing,
    pub knows_good_and_evil: bool,
    pub covenant_sign: bool,
}

impl Person {
    fn new(name: &'static str) -> Self {
        Self {
            name,
            aliases: BTreeSet::new(),
            life: Life::Unstated,
            place: None,
            ages: BTreeMap::new(),
            lifespan: None,
            parents: BTreeSet::new(),
            adoptive_parents: BTreeSet::new(),
            spouses: BTreeSet::new(),
            assets: BTreeSet::new(),
            clothing: Clothing::None,
            knows_good_and_evil: false,
            covenant_sign: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Structure {
    Tent,
    City,
    Altar,
    Well,
    Vineyard,
    Pillar,
    House,
    LivestockShelter,
    Tower,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum ArkStage {
    #[default]
    NotBuilt,
    Prepared,
    Loaded,
    Sealed,
    Afloat,
    Resting,
    Emptied,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Ark {
    pub stage: ArkStage,
    pub dimensions_cubits: [u16; 3],
    pub decks: u8,
    pub pitch_inside_and_out: bool,
    pub construction_material: Option<&'static str>,
    pub roof_finish_cubits: Option<u8>,
    pub door_in_side: bool,
    pub animal_boarding_rules: Option<crate::flood::BoardingRules>,
    pub flood: crate::flood::FloodChronicle,
    pub passengers: BTreeSet<Id>,
    pub provisions: bool,
    pub place: Option<Place>,
    pub flood_days: Option<u16>,
    pub receding_observed: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tree {
    OrdinaryFruit,
    Knowledge,
    Life,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Eden {
    pub planted: bool,
    pub prohibition_given: bool,
    pub east_guard: bool,
    pub rivers: Vec<&'static str>,
    pub gardener: Option<Id>,
}
impl Eden {
    pub fn allows(&self, tree: Tree) -> bool {
        self.planted
            && match tree {
                Tree::OrdinaryFruit => true,
                Tree::Knowledge => !self.prohibition_given,
                Tree::Life => !self.east_guard,
            }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heir {
    Household,
    AbramOffspring,
    Named(Id),
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Covenants {
    pub noah_promised: bool,
    pub noah_food_rule_given: bool,
    pub noah_established: bool,
    pub noah_includes_creatures: bool,
    pub no_world_destroying_flood: bool,
    pub noah_sign: Option<&'static str>,
    pub abraham_heir: Option<Heir>,
    pub abraham_land: Option<(Place, Place)>,
    pub abraham_sign_age_days: Option<u8>,
    pub abraham_household_sign_attested: BTreeSet<crate::abraham::HouseholdOrigin>,
    pub abraham_exile_promise: Option<crate::abraham::ExilePromise>,
    pub ishmael_princes: Option<u8>,
    pub isaac_birth_promised: bool,
}

impl Covenants {
    /// What Genesis 9:3–4 permits, not a judgment that a meal took place.
    pub fn noah_food_rule(&self, food: crate::flood::Food) -> Option<bool> {
        use crate::flood::Food;
        self.noah_food_rule_given.then_some(match food {
            Food::GreenPlant => true,
            Food::AnimalFlesh { blood_present } => !blood_present,
        })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BabelProject {
    pub site: Place,
    pub masonry: &'static str,
    pub binder: &'static str,
    pub intended_works: [Structure; 2],
    pub halted: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Babel {
    pub shared_speech: bool,
    pub project: Option<BabelProject>,
    pub building: bool,
    pub scattered: bool,
}

/// Genesis 23 supplies the payment, not Abraham's previous silver balance.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BurialDeed {
    pub owner: Id,
    pub former_owner: Id,
    pub price_shekels: u16,
    pub contents: [&'static str; 3],
    pub buried: BTreeSet<Id>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GrainReserve {
    pub years_of_plenty: u8,
    pub years_of_famine: u8,
    pub levy_denominator: u8,
    pub stores_filled: bool,
    pub open_for_sale: bool,
    pub famine_years_elapsed: Option<u8>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BirthEdict {
    Midwives,
    Public,
}

/// The text specifies whether the quota changes, not its numeric size.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct BrickPolicy {
    pub state_supplies_straw: bool,
    pub existing_quota_retained: bool,
}

/// Events the narrative reports as occurring, distinct from threatened signs.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Plague {
    Blood,
    Frogs,
    Lice,
    Flies,
    LivestockDisease,
    Boils,
    Hail,
    Locusts,
    Darkness,
    Firstborn,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DepartureOffer {
    SacrificeInEgypt,
    NearWilderness,
    MenOnly,
    WithoutLivestock,
}

/// The revealed pattern is distinct from what the builders actually finish.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SanctuaryPlan {
    pub components: BTreeSet<&'static str>,
    pub lamp_count: Option<u8>,
    pub curtain_groups: BTreeMap<&'static str, (u8, u8)>,
    pub court_dimensions_cubits: Option<(u8, u8, u8)>,
    pub placement: BTreeMap<&'static str, &'static str>,
}

/// Successive states of the testimony; a broken pair cannot be installed.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum TabletState {
    #[default]
    NotGiven,
    FirstPairWithMoses,
    Broken,
    RenewedPairWithMoses,
    InTheArk,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExodusState {
    pub civil_rules: crate::sinai_cases::SinaiCivilRules,
    pub sanctuary_erected: bool,
    pub sanctuary_erection_date: Option<(u8, u8, u8)>,
    pub sanctuary_placements: BTreeMap<&'static str, &'static str>,
    pub sanctuary_consecrated: bool,
    pub sanctuary_lamps_lit: bool,
    pub priests_anointed: BTreeSet<Id>,
    pub cloud_over_sanctuary: Option<bool>,
    pub sanctuary_inspected: bool,
    pub made_court_dimensions_cubits: Option<(u8, u8, u8)>,
    pub sanctuary_accountant: Option<Id>,
    /// Recorded weights as (talents, sanctuary shekels).
    pub sanctuary_metal_account: BTreeMap<&'static str, (u32, u32)>,
    pub sanctuary_census_count: Option<u32>,
    pub census_silver_gerahs: Option<u64>,
    pub made_lamp_count: Option<u8>,
    pub sanctuary_material_surplus: bool,
    pub made_curtain_groups: BTreeMap<&'static str, (u8, u8)>,
    pub sanctuary_components_made: BTreeSet<&'static str>,
    pub sanctuary_materials: BTreeSet<&'static str>,
    pub sanctuary_offering_open: bool,
    pub sanctuary_teachers: BTreeSet<Id>,
    pub sinai_covenant_renewed: bool,
    pub israel_put_away_ornaments: bool,
    pub provisional_meeting_tent: Option<Place>,
    pub presence_promised_for_journey: Option<bool>,
    pub golden_calf_present: bool,
    pub sinai_covenant_violated: bool,
    pub sanctuary_artisans: BTreeSet<Id>,
    pub sabbath_covenant_sign: bool,
    pub testimony_tablets: TabletState,
    pub census_offering_gerahs: Option<u8>,
    pub census_minimum_age: Option<u8>,
    pub consecration_days_prescribed: Option<u8>,
    pub daily_lamb_offerings_prescribed: Option<u8>,
    pub priests_designated: BTreeSet<Id>,
    pub ephod_memorial_group_sizes: Option<(u8, u8)>,
    pub lamp_caretakers: BTreeSet<Id>,
    pub sanctuary_willing_offering_requested: bool,
    pub sanctuary_plan: Option<SanctuaryPlan>,
    pub sinai_book_written: bool,
    pub sinai_tribal_pillars: Option<u8>,
    pub sinai_covenant_ratified: bool,
    pub moses_deputies: BTreeSet<Id>,
    pub moses_on_sinai: bool,
    pub fallow_every_years: Option<u8>,
    pub annual_festivals: BTreeSet<&'static str>,
    pub sinai_guide_promised: bool,
    pub livestock_restitution: BTreeMap<&'static str, u8>,
    pub live_stock_recovery_multiplier: Option<u8>,
    pub interest_on_loans_to_poor_allowed: Option<bool>,
    pub servant_release_after_years: Option<u8>,
    pub goring_servant_compensation_shekels: Option<u8>,
    pub sinai_words_given: bool,
    pub sinai_mediator: Option<Id>,
    pub altar_materials_prescribed: BTreeSet<&'static str>,
    pub sinai_covenant_offered: bool,
    pub sinai_pledge: bool,
    pub sinai_boundary: bool,
    pub ruler: Option<Id>,
    pub forced_labor: bool,
    pub birth_edict: Option<BirthEdict>,
    pub covenant_remembered: bool,
    pub moses_commissioned: bool,
    pub spokesman: Option<Id>,
    pub israel_receptive: bool,
    pub release_granted: bool,
    pub brick_policy: Option<BrickPolicy>,
    pub plagues_seen: Vec<Plague>,
    pub departure_offer: Option<DepartureOffer>,
    pub nile_water_drinkable: Option<bool>,
    pub struck_crops: BTreeSet<&'static str>,
    pub surviving_crops: BTreeSet<&'static str>,
    pub final_plague_announced: bool,
    pub departure_gifts_requested: BTreeSet<&'static str>,
    pub passover_memorial_established: bool,
    pub passover_observed_in_egypt: bool,
    pub firstborn_consecration_established: bool,
    pub joseph_bones_carried: bool,
    pub pillar_guidance: bool,
    pub egyptian_pursuit: bool,
    pub crossed_sea: bool,
    pub amalek_defeated_at_rephidim: bool,
    pub wilderness_water_drinkable: Option<bool>,
    pub manna_daily_omers_per_person: Option<u8>,
    pub sabbath_manna_portion: Option<u8>,
    pub sabbath_observed: bool,
    pub manna_memorial_omers: Option<u8>,
    pub judicial_group_sizes: BTreeSet<u16>,
    pub hard_cases_referred_to: Option<Id>,
    pub departure_gifts_received: BTreeSet<&'static str>,
    pub camp: Option<Place>,
}

impl ExodusState {
    /// After the sanctuary is raised, only the lifting cloud releases the camp.
    pub fn camp_may_depart(&self) -> bool {
        self.sanctuary_erected && self.cloud_over_sanctuary == Some(false)
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct World {
    pub creation: Creation,
    pub exodus: ExodusState,
    pub harvest: crate::harvest::HarvestLaws,
    pub leviticus: crate::levitical::LeviticusState,
    pub numbers: crate::wilderness::NumbersState,
    pub deuteronomy: crate::deuteronomic::DeuteronomyState,
    pub joshua: crate::joshua_state::JoshuaState,
    pub judges: crate::judges_state::JudgesState,
    pub ruth: crate::ruth_state::RuthState,
    pub samuel1: crate::samuel1_state::SamuelOneState,
    pub samuel2: crate::samuel2_state::SamuelTwoState,
    pub kings1: crate::kings1_state::KingsOneState,
    pub kings2: crate::kings2_state::KingsTwoState,
    pub chronicles1: crate::chronicles1_state::ChroniclesOneState,
    pub chronicles2: crate::chronicles2_state::ChroniclesTwoState,
    pub ezra: crate::ezra_state::EzraState,
    pub nehemiah: crate::nehemiah_state::NehemiahState,
    pub esther: crate::esther_state::EstherState,
    pub job: crate::job_state::JobState,
    pub isaiah: crate::isaiah_state::IsaiahState,
    pub jeremiah: crate::jeremiah_state::JeremiahState,
    pub ezekiel: crate::ezekiel_state::EzekielState,
    pub daniel: crate::daniel_state::DanielState,
    pub hosea: crate::hosea_state::HoseaState,
    pub amos: crate::amos_state::AmosState,
    pub jonah: crate::jonah_state::JonahState,
    pub haggai: crate::haggai_state::HaggaiState,
    pub zechariah: crate::zechariah_state::ZechariahState,
    pub passion: crate::passion::PassionHistory,
    pub matthew: crate::matthew_state::MatthewState,
    pub mark: crate::mark_state::MarkState,
    pub luke: crate::luke_state::LukeState,
    pub john: crate::john_state::JohnState,
    pub acts: crate::acts_state::ActsState,
    pub philemon: crate::philemon_state::PhilemonState,
    pub revelation: crate::revelation_state::RevelationState,
    pub eden: Eden,
    pub ark: Ark,
    pub covenants: Covenants,
    pub babel: Babel,
    people: BTreeMap<Id, Person>,
    pub kingdom_seats: BTreeMap<Id, BTreeSet<Place>>,
    pub clan_children: BTreeMap<&'static str, Vec<&'static str>>,
    pub places: BTreeSet<Place>,
    pub buildings: BTreeMap<Place, BTreeSet<(&'static str, Structure)>>,
    pub destroyed_places: BTreeSet<Place>,
    pub cain_protection: Option<u8>,
    pub cursed_ground: BTreeSet<Id>,
    pub captives: BTreeSet<Id>,
    pub sequestered_goods: BTreeMap<Id, BTreeSet<&'static str>>,
    pub pregnancy: BTreeMap<Id, Id>,
    pub promised_children: BTreeMap<Id, Id>,
    pub sodom_appeal: Option<crate::abraham::SodomAppeal>,
    pub sodom_departure: crate::abraham::SodomDeparture,
    pub sarah_in_gerar: Option<crate::abraham::GerarHandover>,
    pub hagar_wilderness_provision: Option<crate::abraham::WildernessProvision>,
    pub beersheba_well_witness: Option<crate::abraham::WellWitness>,
    pub moriah_outcome: Option<crate::abraham::MoriahOutcome>,
    pub marriage_embassy: Option<crate::abraham::MarriageEmbassy>,
    pub isaac_birthright_transfer: Option<crate::abraham::BirthrightTransfer>,
    pub sarai_in_egypt: Option<crate::abraham::EgyptEpisode>,
    pub lot_residence: Option<crate::abraham::LotResidence>,
    pub lot_rescue: Option<crate::abraham::LotRescue>,
    pub salem_encounter: Option<crate::abraham::SalemEncounter>,
    pub hagar_origin: Option<Place>,
    pub hagar_served: Option<Id>,
    pub hagar_marriage_years_in_canaan: Option<u8>,
    pub spared_locations: BTreeSet<Place>,
    pub sodom_threshold: Option<u8>,
    pub gerar_household_healed: bool,
    pub agreements: BTreeSet<(Id, Id, Place)>,
    pub well_claims: BTreeMap<Place, Id>,
    pub burial_deeds: BTreeMap<Place, BurialDeed>,
    /// Title transferred by oath in Genesis 25, distinct from a blessing.
    pub isaac_birthright_holder: Option<Id>,
    pub primary_blessing_recipient: Option<Id>,
    pub estranged_brothers: BTreeSet<(Id, Id)>,
    pub disputed_wells: BTreeSet<Place>,
    pub bethel_vow: Option<Id>,
    pub jacob_service_years: u16,
    pub servants_of: BTreeMap<Id, Id>,
    pub esau_gift: BTreeMap<&'static str, Option<u16>>,
    pub esau_gift_accepted: bool,
    pub shechem_parcel: Option<(Id, u16)>,
    /// Jacob’s conclusion from the tunic is not Joseph’s life status.
    pub jacob_believes_joseph_dead: bool,
    pub joseph_sale_silver: Option<u16>,
    pub joseph_under_authority_of: Option<Id>,
    pub joseph_oversees: Option<&'static str>,
    pub cupbearer_restored: bool,
    pub cupbearer_recall_pending: bool,
    pub egyptian_grain: Option<GrainReserve>,
    pub grain_sack_refunds: BTreeSet<Id>,
    pub egypt_requires_benjamin: bool,
    pub benjamin_guarantor: Option<Id>,
    pub joseph_identified_to_brothers: bool,
    pub goshen_offer: bool,
    pub goshen_granted: bool,
    pub egypt_harvest_fifth: bool,
    pub priests_land_excepted: bool,
    pub jacob_burial_oath: bool,
    pub joseph_bones_oath: bool,
    pub joseph_coffined_in_egypt: bool,
    pub jacob_inheritance_priority: Vec<Id>,
    pub isaac_gerar_harvest_multiple: Option<u8>,
    pub jacob_initial_flock_wage: Option<crate::abraham::FlockWage>,
    pub jacob_laban_service_report: Option<crate::abraham::LabanServiceReport>,
    pub flock_terms: Option<(&'static str, &'static str)>,
}

impl World {
    pub fn person(&self, id: Id) -> Option<&Person> {
        self.people.get(id)
    }
    pub fn people(&self) -> &BTreeMap<Id, Person> {
        &self.people
    }

    pub fn record(&mut self, id: Id, name: &'static str) -> &mut Person {
        self.people.entry(id).or_insert_with(|| Person::new(name))
    }

    pub fn person_mut(&mut self, id: Id) -> &mut Person {
        self.people
            .get_mut(id)
            .unwrap_or_else(|| panic!("Unknown character {id}"))
    }

    pub fn born(&mut self, id: Id, name: &'static str, parents: &[Id]) {
        assert!(!parents.contains(&id));
        for parent in parents {
            assert!(
                self.person(parent).is_some(),
                "Unestablished parent {parent}"
            );
        }
        let p = self.record(id, name);
        // A restated birth must not revive someone.
        if p.life == Life::Unstated {
            p.life = Life::Alive;
        }
        p.parents.extend(parents);
    }

    pub fn parentage(&mut self, parent: Id, id: Id, name: &'static str) {
        assert_ne!(parent, id);
        assert!(self.person(parent).is_some());
        self.record(id, name).parents.insert(parent);
    }

    pub fn marry(&mut self, left: Id, right: Id) {
        assert_ne!(left, right);
        self.person_mut(left).spouses.insert(right);
        self.person_mut(right).spouses.insert(left);
    }

    pub fn move_to(&mut self, id: Id, to: Place) {
        self.places.insert(to);
        self.person_mut(id).place = Some(to);
    }

    pub fn relocate(&mut self, party: &[Id], to: Place) {
        for id in party {
            self.move_to(id, to);
        }
    }

    pub fn build(&mut self, place: Place, label: &'static str, kind: Structure) {
        self.places.insert(place);
        self.buildings
            .entry(place)
            .or_default()
            .insert((label, kind));
    }

    pub fn age(&mut self, id: Id, event: &'static str, years: u16) {
        let previous = self.person_mut(id).ages.insert(event, years);
        assert!(previous.is_none_or(|old| old == years));
    }

    pub fn rename(&mut self, id: Id, name: &'static str) {
        let person = self.person_mut(id);
        if person.name != name {
            person.aliases.insert(person.name);
            person.aliases.remove(name);
            person.name = name;
        }
    }

    pub fn possessions(&mut self, id: Id, assets: &[&'static str]) {
        self.person_mut(id).assets.extend(assets);
    }

    pub fn capture(&mut self, id: Id) {
        let goods = std::mem::take(&mut self.person_mut(id).assets);
        assert!(self.sequestered_goods.insert(id, goods).is_none());
        assert!(self.captives.insert(id));
    }

    pub fn free(&mut self, id: Id) {
        let goods = self
            .sequestered_goods
            .remove(id)
            .expect("no confiscated goods");
        assert!(self.captives.remove(id));
        self.person_mut(id).assets.extend(goods);
    }

    pub fn die(&mut self, id: Id) {
        self.person_mut(id).life = Life::Dead;
    }

    pub fn children_of(&self, parent: Id) -> impl Iterator<Item = Id> + '_ {
        self.people
            .iter()
            .filter(move |(_, p)| p.parents.contains(parent))
            .map(|(k, _)| *k)
    }

    pub fn apply_flood(&mut self) {
        for (id, p) in &mut self.people {
            if p.life == Life::Alive && !self.ark.passengers.contains(id) {
                p.life = Life::Dead;
            }
        }
    }
}
