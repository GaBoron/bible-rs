use bible_rs::{
    Replay,
    abraham::{EgyptEpisodeStage, EgyptianBenefit, HouseholdOrigin, LotResidence, RescueStage},
    chapter,
    references::{ReferenceRelation, ReferenceSource, SourceContext},
};

fn at(n: u16) -> bible_rs::World {
    chapter("Genesis", n).unwrap().execute().world
}

#[test]
fn sarai_returns_with_her_household_without_an_inferred_spouse() {
    let before = at(11);
    assert!(before.sarai_in_egypt.is_none());
    let after = at(12);
    let episode = after.sarai_in_egypt.as_ref().unwrap();
    assert_eq!(episode.stage, EgyptEpisodeStage::HouseholdEscortedOut);
    assert_eq!(episode.ruler, "Pharaoh (Abram)");
    assert!(episode.ruler_says_he_took_her_as_wife);
    assert!(episode.palace_affliction_reported);
    assert!(
        episode
            .benefits_to_abram
            .contains(&EgyptianBenefit::FemaleDonkeys)
    );
    assert_eq!(after.person("Sarai").unwrap().spouses.len(), 1);
    assert_eq!(
        after.person("Sarai").unwrap().place,
        after.person("Abram").unwrap().place
    );
}

#[test]
fn the_rescue_and_salem_encounter_are_not_replayed_in_hebrews() {
    let before = at(13);
    assert_eq!(before.lot_residence, Some(LotResidence::TentsTowardSodom));
    assert!(before.lot_rescue.is_none());
    let after = at(14);
    assert_eq!(after.lot_residence, Some(LotResidence::InSodom));
    let rescue = after.lot_rescue.as_ref().unwrap();
    assert_eq!(rescue.stage, RescueStage::Recovered);
    assert_eq!(rescue.trained_household_members, Some(318));
    assert!(!after.captives.contains("Lot"));
    assert_eq!(
        after
            .salem_encounter
            .as_ref()
            .unwrap()
            .contribution_denominator,
        Some(10)
    );
    let mut replay = Replay::default();
    replay.seek("Hebrews", 6).unwrap();
    let prior = replay.world().clone();
    let trace = replay.seek("Hebrews", 7).unwrap();
    assert_eq!(replay.world(), &prior);
    assert_eq!(
        trace.references()[0].relation,
        ReferenceRelation::ArgumentFromHistory
    );
    assert!(matches!(
        trace.references()[0].source,
        ReferenceSource::Matched {
            context: SourceContext::NarratedEvent,
            ..
        }
    ));
    assert_eq!(replay.world().salem_encounter, after.salem_encounter);
}

#[test]
fn promises_and_calculated_eligibility_do_not_execute_their_subject() {
    let promised = at(15);
    let exile = promised.covenants.abraham_exile_promise.as_ref().unwrap();
    assert_eq!(
        (
            exile.years_of_affliction_stated,
            exile.generation_of_return_stated
        ),
        (400, 4)
    );
    assert!(!promised.exodus.covenant_remembered);
    let hagar = at(16);
    assert_eq!(hagar.hagar_origin, Some("Egypt"));
    assert_eq!(hagar.hagar_served, Some("Sarai"));
    assert_eq!(hagar.hagar_marriage_years_in_canaan, Some(10));
    assert_eq!(
        hagar
            .covenants
            .abraham_sign_required(true, 8, HouseholdOrigin::BornInHouse),
        None
    );
    let rules = at(17).covenants;
    assert_eq!(
        rules.abraham_sign_required(true, 7, HouseholdOrigin::BornInHouse),
        Some(false)
    );
    assert_eq!(
        rules.abraham_sign_required(true, 8, HouseholdOrigin::AcquiredIntoHouse),
        Some(true)
    );
    assert_eq!(
        rules.abraham_sign_required(true, 8, HouseholdOrigin::OutsideHouse),
        Some(false)
    );
    assert_eq!(rules.abraham_household_sign_attested.len(), 2);
}

#[test]
fn agreed_thresholds_do_not_report_a_headcount_and_refuge_is_not_the_city() {
    let agreed = at(18);
    let plea = agreed.sodom_appeal.unwrap();
    assert_eq!(plea.agreed_counts, [50, 45, 40, 30, 20, 10]);
    assert_eq!(plea.condition_met(10), Some(true));
    assert_eq!(plea.condition_met(9), Some(false));
    assert!(agreed.destroyed_places.is_empty());
    let fled = at(19);
    assert_eq!(fled.sodom_departure.led_out.len(), 4);
    assert_eq!(fled.sodom_departure.arrival_named_at_refuge, Some("Lot"));
    assert_eq!(fled.sodom_departure.later_companions_in_cave.len(), 2);
    assert_eq!(fled.sodom_departure.granted_refuge, Some("Zoar"));
    assert!(fled.spared_locations.contains("Zoar"));
    assert!(fled.destroyed_places.contains("Sodom"));
}

#[test]
fn gerar_is_not_egypt_and_the_well_lambs_are_testimony_not_a_price() {
    use bible_rs::abraham::WaterProvision::*;
    let gerar = at(20);
    let episode = gerar.sarah_in_gerar.as_ref().unwrap();
    assert_eq!(episode.ruler, "Abimelech");
    assert_ne!(gerar.sarai_in_egypt.as_ref().unwrap().ruler, episode.ruler);
    assert_eq!(episode.restored_to, Some("Abram"));
    assert_eq!(episode.silver_pieces_reported, Some(1000));
    assert!(gerar.beersheba_well_witness.is_none());
    let recovered = at(21);
    let witness = recovered.beersheba_well_witness.as_ref().unwrap();
    assert_eq!(witness.ewe_lambs_set_apart, 7);
    assert_eq!(witness.counterpart, episode.ruler);
    assert!(witness.designated_as_testimony);
    assert_eq!(
        recovered.hagar_wilderness_provision.as_ref().unwrap().water,
        [TakenOnDeparture, Spent, RefilledAndShared]
    );
    let later = at(26);
    assert_eq!(
        later.beersheba_well_witness,
        recovered.beersheba_well_witness
    );
}

#[test]
fn altar_substitution_consent_and_birthright_are_distinct_completed_events() {
    use bible_rs::Life;
    assert!(at(21).moriah_outcome.is_none());
    let spared = at(22);
    assert_eq!(spared.moriah_outcome.unwrap().substitute, "ram");
    assert_eq!(spared.person("Isaac").unwrap().life, Life::Alive);
    let story = at(25);
    let embassy = story.marriage_embassy.as_ref().unwrap();
    assert_eq!((embassy.caravan_camels, embassy.watered_camels), (10, 10));
    assert_eq!(embassy.selected, "Rebekah");
    assert!(embassy.personally_consented);
    assert_eq!(story.isaac_birthright_transfer.unwrap().from, "Esau");
    assert_eq!(story.isaac_birthright_holder, Some("Jacob"));
    assert_eq!(story.primary_blessing_recipient, None);
    assert!(story.person("Esau").unwrap().aliases.contains("Edom"));
    assert!(story.person("Sarai").unwrap().aliases.contains("Sarai"));
    let bin = env!("CARGO_BIN_EXE_bible-rs");
    let lookup = std::process::Command::new(bin)
        .args(["--person", "Genesis", "25", "Edom"])
        .output()
        .unwrap();
    assert!(lookup.status.success());
    assert!(
        String::from_utf8(lookup.stdout)
            .unwrap()
            .starts_with("Esau:")
    );
}

#[test]
fn stephens_burial_recollection_does_not_overwrite_the_existing_deed() {
    let mut replay = Replay::default();
    replay.seek("Acts", 6).unwrap();
    let before = replay.world().burial_deeds.clone();
    let trace = replay.seek("Acts", 7).unwrap();
    assert_eq!(replay.world().burial_deeds, before);
    assert_eq!(
        trace
            .references()
            .iter()
            .filter(|link| link.relation == ReferenceRelation::RelatedAccountWithDifferentDetails)
            .count(),
        2
    );
}
