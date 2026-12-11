use bible_rs::{ArkStage, CHAPTERS, Heir, Life, Structure, Tree, World};
use std::process::Command;

fn after(number: u16) -> World {
    CHAPTERS
        .iter()
        .find(|ch| ch.book == "Genesis" && ch.number == number)
        .unwrap()
        .execute()
        .world
}

#[test]
fn creation_recount_does_not_reset_eden_or_the_family() {
    let creation = after(1).creation;
    assert_eq!(creation.completed_days, 6);
    let garden = after(2);
    assert!(garden.creation.seventh_day_rest);
    assert!(garden.eden.allows(Tree::Life));
    assert!(!garden.eden.allows(Tree::Knowledge));
    let fall = after(3);
    assert_eq!(fall.creation, garden.creation);
    assert_eq!(fall.eden.rivers, garden.eden.rivers);
    assert!(!fall.eden.allows(Tree::Life));
    assert_eq!(fall.person("Eve").unwrap().name, "Eve");
    assert!(fall.person("Adam").unwrap().knows_good_and_evil);
    let family = after(5);
    assert_eq!(family.person("Abel").unwrap().life, Life::Dead);
    assert!(family.person("Seth").unwrap().parents.contains("Eve"));
    assert!(
        family
            .person("Enoch (Cain)")
            .unwrap()
            .parents
            .contains("Cain")
    );
    assert_eq!(family.person("Enoch (Seth)").unwrap().life, Life::Taken);
    assert_eq!(family.person("Adam").unwrap().lifespan, Some(930));
}

#[test]
fn one_ark_is_prepared_floated_and_emptied_then_the_covenant_is_kept() {
    let plan = after(6);
    assert_eq!(plan.ark.stage, ArkStage::Prepared);
    assert!(!plan.covenants.noah_established);
    let flood = after(7);
    assert_eq!(flood.ark.stage, ArkStage::Afloat);
    assert_eq!(flood.ark.dimensions_cubits, plan.ark.dimensions_cubits);
    assert_eq!(flood.person("Noah").unwrap().place, Some("Ark"));
    assert_eq!(flood.ark.passengers.len(), 8);
    let landing = after(8);
    assert_eq!(landing.ark.stage, ArkStage::Emptied);
    assert_eq!(landing.ark.passengers, flood.ark.passengers);
    assert!(landing.ark.receding_observed);
    assert!(
        landing
            .ark
            .passengers
            .iter()
            .all(|id| landing.person(id).unwrap().place == Some("Ararat"))
    );
    let covenant = after(10);
    assert!(covenant.covenants.noah_established && covenant.covenants.noah_includes_creatures);
    assert_eq!(covenant.covenants.noah_sign, Some("bow in the cloud"));
    assert_eq!(covenant.person("Noah").unwrap().lifespan, Some(950));
    assert!(covenant.person("Canaan").unwrap().parents.contains("Ham"));
}

#[test]
fn babel_recount_and_abrahams_journeys_preserve_existing_objects() {
    let before = after(10);
    let after_babel = after(11);
    assert!(after_babel.babel.scattered && !after_babel.babel.building);
    assert_eq!(before.clan_children, after_babel.clan_children);
    assert_ne!(
        after_babel.person("Nahor (elder)").unwrap().parents,
        after_babel.person("Nahor (younger)").unwrap().parents
    );
    let egypt = after(12);
    assert!(egypt.buildings["Bethel–Ai"].contains(&("Abram’s altar", Structure::Altar)));
    let split = after(13);
    assert_eq!(split.person("Lot").unwrap().place, Some("Sodom"));
    let rescue = after(14);
    assert_eq!(
        rescue.person("Lot").unwrap().assets,
        split.person("Lot").unwrap().assets
    );
    assert!(rescue.captives.is_empty() && rescue.sequestered_goods.is_empty());
    assert_eq!(rescue.buildings["Bethel–Ai"], egypt.buildings["Bethel–Ai"]);
}

#[test]
fn renaming_does_not_replace_family_state_or_create_the_promised_child_early() {
    let before = after(16);
    let promise = after(17);
    assert_eq!(promise.people().len(), before.people().len());
    assert_eq!(promise.person("Abram").unwrap().name, "Abraham");
    assert_eq!(promise.person("Sarai").unwrap().name, "Sarah");
    assert!(promise.person("Ishmael").unwrap().parents.contains("Abram"));
    assert_eq!(promise.person("Ishmael").unwrap().ages["covenant sign"], 13);
    assert_eq!(promise.covenants.abraham_heir, Some(Heir::Named("Isaac")));
    assert!(
        promise.person("Isaac").is_none(),
        "a promise is not a birth"
    );
    let sodom = after(19);
    assert!(sodom.destroyed_places.contains("Sodom") && sodom.spared_locations.contains("Zoar"));
    let gerar = after(20);
    assert_eq!(gerar.person("Sarai").unwrap().place, Some("Gerar"));
    assert!(gerar.person("Sarai").unwrap().spouses.contains("Abram"));
    assert!(gerar.gerar_household_healed);
}

#[test]
fn cli_runs_chapter_20_without_printing_the_replayed_chapters() {
    let out = Command::new(env!("CARGO_BIN_EXE_bible-rs"))
        .args(["Genesis", "20"])
        .output()
        .unwrap();
    assert!(out.status.success());
    let text = String::from_utf8(out.stdout).unwrap();
    assert_eq!(text.lines().count(), 19);
    assert!(text.starts_with("Genesis 20"));
    assert!(text.lines().skip(1).all(|line| line.starts_with("20:")));
}

#[test]
fn the_promised_child_is_born_only_at_the_appointed_chapter() {
    let promise = after(20);
    let birth = after(21);
    assert!(promise.person("Isaac").is_none());
    let isaac = birth.person("Isaac").unwrap();
    assert!(isaac.parents.contains("Sarai") && isaac.parents.contains("Abram"));
    assert!(isaac.covenant_sign);
    assert_eq!(
        birth.person("Ishmael").unwrap().place,
        Some("Wilderness of Paran")
    );
    assert!(
        birth
            .agreements
            .contains(&("Abram", "Abimelech", "Beersheba"))
    );
}

#[test]
fn earlier_birth_and_death_change_the_marriage_chapter() {
    let before = after(22);
    assert!(
        before
            .person("Rebekah")
            .unwrap()
            .parents
            .contains("Bethuel")
    );
    assert_eq!(before.person("Isaac").unwrap().life, Life::Alive);
    assert!(!before.person("Isaac").unwrap().spouses.contains("Rebekah"));
    let funeral = after(23);
    let deed = &funeral.burial_deeds["Machpelah"];
    assert_eq!(deed.price_shekels, 400);
    assert_eq!(deed.owner, "Abram");
    assert!(deed.buried.contains("Sarai"));
    let marriage = after(24);
    assert_eq!(marriage.burial_deeds["Machpelah"], *deed);
    assert_eq!(marriage.person("Sarai").unwrap().life, Life::Dead);
    assert!(
        marriage
            .person("Isaac")
            .unwrap()
            .spouses
            .contains("Rebekah")
    );
    assert!(
        marriage
            .person("Rebekah")
            .unwrap()
            .assets
            .contains("gold ring")
    );
}

#[test]
fn abrahams_purchased_plot_is_reused_and_his_estate_passes_to_isaac() {
    let prior = after(24);
    let next = after(25);
    assert!(prior.burial_deeds["Machpelah"].buried.contains("Sarai"));
    assert!(!prior.burial_deeds["Machpelah"].buried.contains("Abram"));
    assert!(next.burial_deeds["Machpelah"].buried.contains("Abram"));
    assert_eq!(next.burial_deeds["Machpelah"].price_shekels, 400);
    assert!(
        next.person("Isaac")
            .unwrap()
            .assets
            .is_superset(&prior.person("Abram").unwrap().assets)
    );
    assert_eq!(next.isaac_birthright_holder, Some("Jacob"));
    assert!(next.person("Esau").unwrap().parents.contains("Isaac"));
}

#[test]
fn the_later_well_and_new_oath_do_not_overwrite_the_original() {
    let siege = after(26);
    assert_eq!(siege.well_claims["Beersheba"], "Abram");
    assert_eq!(siege.well_claims["Shibah"], "Isaac");
    assert!(siege.disputed_wells.contains("Esek"));
    assert!(!siege.well_claims.contains_key("Esek"));
    assert!(
        siege
            .agreements
            .contains(&("Abram", "Abimelech", "Beersheba"))
    );
    assert!(
        siege
            .agreements
            .contains(&("Isaac", "Abimelech", "Beersheba"))
    );
}

#[test]
fn household_records_feed_the_next_generation_without_reassigning_parentage() {
    let before = after(29);
    assert_eq!(before.servants_of["Bilhah"], "Rachel");
    assert!(before.person("Joseph").is_none());
    let next = after(30);
    assert!(next.person("Dan").unwrap().parents.contains("Bilhah"));
    assert!(next.person("Joseph").unwrap().parents.contains("Rachel"));
    assert_eq!(
        next.person("Judah").unwrap().parents,
        before.person("Judah").unwrap().parents
    );
    assert!(
        next.person("Jacob")
            .unwrap()
            .assets
            .contains("spotted goats")
    );
    assert!(
        !next
            .person("Laban")
            .unwrap()
            .assets
            .contains("unmarked goats")
    );
    use bible_rs::abraham::{Coat, FlockSpecies};
    let initial = next.jacob_initial_flock_wage.unwrap();
    assert!(initial.accepts(FlockSpecies::Goat, Coat::Speckled));
    assert!(!initial.accepts(FlockSpecies::Goat, Coat::Plain));
    let report = after(31);
    assert_eq!(report.jacob_initial_flock_wage, Some(initial));
    let service = report.jacob_laban_service_report.unwrap();
    assert_eq!(service.total_years(), 20);
    assert_eq!(service.wage_changes_reported, 10);
    assert_eq!(after(26).isaac_gerar_harvest_multiple, Some(100));
}

#[test]
fn esau_receives_the_prepared_gift_and_the_later_shechem_scene_uses_the_same_city() {
    let approach = after(32);
    assert!(approach.estranged_brothers.contains(&("Esau", "Jacob")));
    assert!(!approach.esau_gift_accepted);
    assert_eq!(approach.esau_gift["camel colts"], None);
    let reconciled = after(33);
    assert!(reconciled.esau_gift_accepted);
    assert!(reconciled.estranged_brothers.is_empty());
    assert_eq!(reconciled.esau_gift, approach.esau_gift);
    assert_eq!(reconciled.person("Dinah").unwrap().place, Some("Shechem"));
    let next = after(34);
    assert_eq!(next.shechem_parcel, reconciled.shechem_parcel);
    assert_eq!(
        next.person("Shechem (son of Hamor)").unwrap().life,
        Life::Dead
    );
    assert!(next.places.contains("Shechem"));
}

#[test]
fn patriarchal_names_and_the_report_of_josephs_death_are_not_identity_changes() {
    let peniel = after(32);
    let bethel = after(35);
    assert_eq!(peniel.person("Jacob").unwrap().name, "Israel");
    assert_eq!(
        bethel.person("Jacob").unwrap().parents,
        peniel.person("Jacob").unwrap().parents
    );
    assert_eq!(bethel.person("Rachel").unwrap().life, Life::Dead);
    assert!(
        bethel
            .person("Benjamin")
            .unwrap()
            .parents
            .contains("Rachel")
    );
    assert!(
        !bethel
            .person("Rachel")
            .unwrap()
            .assets
            .contains("Laban’s teraphim")
    );
    let egypt = after(37);
    assert!(egypt.jacob_believes_joseph_dead);
    assert_eq!(egypt.person("Joseph").unwrap().life, Life::Alive);
    assert_eq!(egypt.joseph_under_authority_of, Some("Potiphar"));
}

#[test]
fn egypts_reserve_and_authority_follow_the_cupbearers_delayed_report() {
    let prison = after(40);
    assert!(prison.captives.contains("Joseph"));
    assert!(prison.cupbearer_restored && prison.cupbearer_recall_pending);
    assert!(prison.egyptian_grain.is_none());
    let rule = after(41);
    assert!(!rule.captives.contains("Joseph"));
    assert!(!rule.cupbearer_recall_pending);
    assert_eq!(rule.person("Joseph").unwrap().name, "Zaphenath-Paneah");
    assert_eq!(
        rule.person("Joseph").unwrap().parents,
        prison.person("Joseph").unwrap().parents
    );
    let grain = rule.egyptian_grain.unwrap();
    assert!(grain.stores_filled && grain.open_for_sale);
    assert_eq!(grain.levy_denominator, 5);
}

#[test]
fn custody_and_belief_change_on_different_events_during_the_grain_journeys() {
    let first = after(42);
    assert!(first.egypt_requires_benjamin && first.captives.contains("Simeon"));
    assert!(!first.grain_sack_refunds.is_empty());
    let second = after(43);
    assert!(!second.captives.contains("Simeon") && !second.egypt_requires_benjamin);
    assert_eq!(second.benjamin_guarantor, Some("Judah"));
    let cup = after(44);
    assert!(cup.captives.contains("Benjamin") && !cup.captives.contains("Judah"));
    assert!(cup.jacob_believes_joseph_dead);
    let reunion = after(45);
    assert!(!reunion.captives.contains("Benjamin"));
    assert!(!reunion.jacob_believes_joseph_dead && reunion.joseph_identified_to_brothers);
    assert_eq!(
        reunion.egyptian_grain.unwrap().famine_years_elapsed,
        Some(2)
    );
    assert!(reunion.goshen_offer);
}

#[test]
fn the_migration_counts_exclude_egypt_born_relatives_and_the_dead() {
    let migration = CHAPTERS
        .iter()
        .find(|chapter| chapter.number == 46)
        .unwrap()
        .execute();
    assert!(migration.trace.entries()[25].line.starts_with("66 direct"));
    assert!(migration.trace.entries()[26].line.ends_with("70."));
    assert_eq!(
        migration.world.person("Jacob").unwrap().place,
        Some("Goshen")
    );
    assert_eq!(migration.world.person("Er").unwrap().life, Life::Dead);
}

#[test]
fn the_final_oaths_have_different_outcomes_at_the_end_of_genesis() {
    let prior = after(49);
    assert!(prior.jacob_burial_oath && !prior.joseph_bones_oath);
    assert!(!prior.burial_deeds["Machpelah"].buried.contains("Jacob"));
    let end = after(50);
    assert!(end.burial_deeds["Machpelah"].buried.contains("Jacob"));
    assert!(end.burial_deeds["Machpelah"].buried.contains("Sarai"));
    assert!(end.joseph_bones_oath && end.joseph_coffined_in_egypt);
    assert_eq!(end.person("Joseph").unwrap().place, Some("Egypt"));
    assert_eq!(end.person("Joseph").unwrap().life, Life::Dead);
    assert_eq!(end.jacob_inheritance_priority, vec!["Ephraim", "Manasseh"]);
    assert!(end.person("Ephraim").unwrap().parents.contains("Joseph"));
    assert!(!end.person("Ephraim").unwrap().parents.contains("Jacob"));
}

#[test]
fn the_genesis_registry_runs_through_50_and_no_further() {
    let chapters: Vec<_> = CHAPTERS
        .iter()
        .filter(|chapter| chapter.book == "Genesis")
        .map(|chapter| chapter.number)
        .collect();
    assert_eq!(chapters, (1..=50).collect::<Vec<_>>());
}

fn after_exodus(number: u16) -> World {
    CHAPTERS
        .iter()
        .find(|chapter| chapter.book == "Exodus" && chapter.number == number)
        .expect("implemented Exodus chapter")
        .execute()
        .world
}

#[test]
fn exodus_inherits_the_covenant_without_resurrecting_the_immigrant_generation() {
    let egypt = after(50);
    let labor = after_exodus(1);
    assert_eq!(egypt.burial_deeds, labor.burial_deeds);
    assert!(labor.joseph_bones_oath && labor.exodus.forced_labor);
    assert_eq!(labor.person("Joseph").unwrap().life, Life::Dead);
    assert_eq!(labor.person("Levi").unwrap().life, Life::Dead);
    let escape = after_exodus(2);
    let m = escape.person("Moses").unwrap();
    assert!(
        m.parents.contains("Moses’s mother")
            && m.adoptive_parents.contains("Pharaoh’s daughter (Moses)")
    );
    assert_eq!(m.place, Some("Midian"));
    assert!(escape.exodus.covenant_remembered);
    let call = after_exodus(3);
    assert_eq!(call.person("Moses").unwrap().place, Some("Horeb"));
    assert_eq!(call.person("Moses").unwrap().spouses, m.spouses);
    assert!(call.exodus.moses_commissioned);
}

#[test]
fn later_genealogy_names_existing_people_and_labor_policy_has_consequences() {
    let public_signs = after_exodus(4);
    assert_eq!(public_signs.exodus.spokesman, Some("Aaron"));
    assert!(public_signs.exodus.israel_receptive);
    let quota = after_exodus(5).exodus.brick_policy.unwrap();
    assert!(!quota.state_supplies_straw && quota.existing_quota_retained);
    let genealogy = after_exodus(6);
    assert!(!genealogy.exodus.israel_receptive);
    let original = public_signs.person("Moses").unwrap();
    let named = genealogy.person("Moses").unwrap();
    assert_eq!(original.parents, named.parents);
    assert_eq!(original.adoptive_parents, named.adoptive_parents);
    assert_eq!(genealogy.person("Moses’s mother").unwrap().name, "Jochebed");
    assert!(
        genealogy
            .person("Moses’s father")
            .unwrap()
            .parents
            .contains("Kohath")
    );
}

#[test]
fn locusts_consume_what_the_previous_plague_left_instead_of_resetting_crops() {
    let hail = after_exodus(9);
    assert!(hail.exodus.struck_crops.contains("barley"));
    assert!(hail.exodus.surviving_crops.contains("wheat"));
    let locusts = after_exodus(10);
    assert!(locusts.exodus.surviving_crops.is_empty());
    assert!(
        locusts
            .exodus
            .struck_crops
            .is_superset(&hail.exodus.surviving_crops)
    );
    assert_eq!(locusts.exodus.plagues_seen.len(), 9);
    assert!(!locusts.exodus.release_granted);
}

#[test]
fn warning_does_not_release_israel_but_the_passover_does() {
    let warned = after_exodus(11);
    assert!(warned.exodus.final_plague_announced);
    assert!(!warned.exodus.release_granted);
    assert_eq!(warned.exodus.plagues_seen.len(), 9);
    assert!(warned.exodus.departure_gifts_received.is_empty());

    let departed = after_exodus(12);
    assert!(departed.exodus.passover_observed_in_egypt);
    assert!(departed.exodus.release_granted);
    assert!(!departed.exodus.forced_labor);
    assert_eq!(departed.exodus.plagues_seen.len(), 10);
    assert_eq!(departed.exodus.camp, Some("Succoth"));
    assert!(
        departed
            .exodus
            .departure_gifts_received
            .is_superset(&warned.exodus.departure_gifts_requested)
    );
}

#[test]
fn exodus_carries_josephs_genesis_oath_into_the_wilderness() {
    let genesis = after(50);
    let succoth = after_exodus(12);
    let etham = after_exodus(13);
    assert!(genesis.joseph_bones_oath);
    assert!(!succoth.exodus.joseph_bones_carried);
    assert!(etham.exodus.joseph_bones_carried);
    assert!(etham.exodus.pillar_guidance);
    assert_eq!(etham.exodus.camp, Some("Etham"));
}

#[test]
fn the_song_does_not_replay_the_crossing_or_hold_israel_at_the_sea() {
    assert!(!after_exodus(13).exodus.crossed_sea);
    let crossed = after_exodus(14);
    let elim = after_exodus(15);
    assert!(crossed.exodus.crossed_sea);
    assert!(!crossed.exodus.egyptian_pursuit);
    assert!(elim.exodus.crossed_sea);
    assert_eq!(elim.exodus.camp, Some("Elim"));
    assert_eq!(elim.exodus.wilderness_water_drinkable, Some(true));
}

#[test]
fn manna_sabbath_ration_is_consumed_but_the_memorial_persists() {
    let w = after_exodus(16);
    assert_eq!(w.exodus.camp, Some("Wilderness of Sin"));
    assert_eq!(w.exodus.manna_daily_omers_per_person, Some(1));
    assert!(w.exodus.sabbath_observed);
    assert_eq!(w.exodus.sabbath_manna_portion, None);
    assert_eq!(w.exodus.manna_memorial_omers, Some(1));
}

#[test]
fn assent_and_prescriptions_precede_sinai_ratification_and_the_actual_altar() {
    let pledged = after_exodus(19);
    assert!(pledged.exodus.sinai_pledge);
    assert!(!pledged.exodus.sinai_covenant_ratified);
    let commands = after_exodus(20);
    assert!(!commands.buildings.contains_key("Sinai"));
    assert_eq!(commands.exodus.sinai_mediator, Some("Moses"));
    let covenant = after_exodus(24);
    assert!(covenant.exodus.sinai_covenant_ratified);
    assert_eq!(covenant.exodus.sinai_tribal_pillars, Some(12));
    assert!(covenant.buildings["Sinai"].contains(&("Covenant altar", Structure::Altar)));
    assert!(covenant.exodus.moses_deputies.contains("Aaron"));
}

#[test]
fn the_replacement_tablets_do_not_erase_the_first_pairs_destruction() {
    use bible_rs::TabletState;
    assert_eq!(
        after_exodus(31).exodus.testimony_tablets,
        TabletState::FirstPairWithMoses
    );
    let broken = after_exodus(32);
    assert_eq!(broken.exodus.testimony_tablets, TabletState::Broken);
    assert!(broken.exodus.sinai_covenant_violated);
    assert!(!broken.exodus.golden_calf_present);
    assert_eq!(
        after_exodus(33).exodus.testimony_tablets,
        TabletState::Broken
    );
    let renewed = after_exodus(34);
    assert_eq!(
        renewed.exodus.testimony_tablets,
        TabletState::RenewedPairWithMoses
    );
    assert!(renewed.exodus.sinai_covenant_renewed && renewed.exodus.sinai_covenant_violated);
}

#[test]
fn sanctuary_plan_becomes_materials_then_an_inspected_and_occupied_tent() {
    use bible_rs::TabletState;
    let planned = after_exodus(26);
    assert!(planned.exodus.sanctuary_components_made.is_empty());
    assert!(!planned.exodus.sanctuary_erected);
    assert!(after_exodus(35).exodus.sanctuary_offering_open);
    let built = after_exodus(36);
    assert!(!built.exodus.sanctuary_offering_open);
    assert!(built.exodus.sanctuary_material_surplus);
    let inspected = after_exodus(39);
    assert_eq!(inspected.exodus.census_silver_gerahs, Some(6_035_500));
    assert!(inspected.exodus.sanctuary_inspected);
    assert!(!inspected.exodus.sanctuary_erected);
    assert_eq!(
        inspected.exodus.testimony_tablets,
        TabletState::RenewedPairWithMoses
    );
    let final_world = after_exodus(40);
    let e = &final_world.exodus;
    assert_eq!(e.testimony_tablets, TabletState::InTheArk);
    assert_eq!(e.sanctuary_erection_date, Some((2, 1, 1)));
    assert_eq!(e.sanctuary_placements["ark"], "Most Holy Place");
    assert_eq!(
        e.sanctuary_placements["lampstand"],
        "south of the Holy Place"
    );
    assert_eq!(e.priests_anointed, e.priests_designated);
    assert!(e.sanctuary_lamps_lit && e.sanctuary_consecrated);
    assert_eq!(e.provisional_meeting_tent, Some("Outside Sinai camp"));
    assert!(!e.camp_may_depart());
    let mut lifted = e.clone();
    lifted.cloud_over_sanctuary = Some(false);
    assert!(lifted.camp_may_depart());
}
