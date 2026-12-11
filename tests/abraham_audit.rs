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
