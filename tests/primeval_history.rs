use bible_rs::{
    ArkStage, Structure, chapter,
    flood::{ArkAnimal, DoveFinding, FloodDate, Food},
};

fn at(number: u16) -> bible_rs::World {
    chapter("Genesis", number).unwrap().execute().world
}

#[test]
fn the_flood_distinguishes_boarding_rain_observations_and_disembarkation() {
    let planned = at(6);
    assert_eq!(planned.ark.construction_material, Some("gopher wood"));
    assert_eq!(planned.ark.animal_boarding_rules, None);
    let flooding = at(7);
    let animal_rules = flooding.ark.animal_boarding_rules.unwrap();
    assert_eq!(animal_rules.pairs(ArkAnimal::Clean), 7);
    assert_eq!(animal_rules.pairs(ArkAnimal::NotClean), 1);
    assert_eq!(animal_rules.pairs(ArkAnimal::Bird), 7);
    assert_eq!(flooding.ark.flood.began, Some(FloodDate::new(600, 2, 17)));
    assert_eq!(flooding.ark.flood.rain_days_and_nights, Some(40));
    assert_eq!(flooding.ark.flood_days, Some(150));
    assert_eq!(flooding.ark.flood.first_evidence_of_recession(), None);
    assert_eq!(flooding.person("Noah").unwrap().place, Some("Ark"));
    let ended = at(8);
    let observations = &ended.ark.flood;
    assert_eq!(observations.came_to_rest, Some(FloodDate::new(600, 7, 17)));
    assert_eq!(
        observations.mountain_tops_seen,
        Some(FloodDate::new(600, 10, 1))
    );
    assert_eq!(
        observations.surface_seen_dry,
        Some(FloodDate::new(601, 1, 1))
    );
    assert_eq!(
        observations.earth_reported_dry,
        Some(FloodDate::new(601, 2, 27))
    );
    assert_eq!(
        observations.dove_flights[0].finding,
        DoveFinding::NoRestingPlace
    );
    assert_eq!(
        observations
            .first_evidence_of_recession()
            .unwrap()
            .days_since_first,
        7
    );
    assert_eq!(
        observations.dove_flights[2].finding,
        DoveFinding::DidNotReturn
    );
    assert_eq!(observations.dove_flights[2].days_since_first, 14);
    assert_eq!(ended.ark.stage, ArkStage::Emptied);
    assert_eq!(ended.person("Noah").unwrap().place, Some("Ararat"));
}

#[test]
fn noahs_food_rule_is_callable_only_after_its_promulgation() {
    let bloodless = Food::AnimalFlesh {
        blood_present: false,
    };
    assert_eq!(at(8).covenants.noah_food_rule(bloodless), None);
    let rules = at(9).covenants;
    assert_eq!(rules.noah_food_rule(bloodless), Some(true));
    assert_eq!(
        rules.noah_food_rule(Food::AnimalFlesh {
            blood_present: true
        }),
        Some(false)
    );
    assert_eq!(rules.noah_food_rule(Food::GreenPlant), Some(true));
}

#[test]
fn genealogy_and_spatial_evidence_do_not_imply_a_finished_tower() {
    assert_eq!(at(2).eden.gardener, Some("Adam"));
    assert_eq!(at(3).eden.gardener, None);
    let cain = at(4);
    let wife = cain.person("Cain's wife").unwrap();
    assert!(wife.parents.is_empty());
    assert!(wife.spouses.contains("Cain"));
    assert!(
        cain.person("Enoch (Cain)")
            .unwrap()
            .parents
            .contains("Cain's wife")
    );

    let nations = at(10);
    assert!(
        nations
            .person("Nimrod")
            .unwrap()
            .parents
            .contains("Cush (Ham)")
    );
    assert!(nations.kingdom_seats["Nimrod"].contains("Babel"));
    assert!(!nations.kingdom_seats["Nimrod"].contains("Nineveh"));
    let babel = at(11);
    let project = babel.babel.project.unwrap();
    assert!(project.halted);
    assert!(project.intended_works.contains(&Structure::Tower));
    assert!(
        !babel.buildings[project.site]
            .iter()
            .any(|(_, kind)| *kind == Structure::Tower)
    );
    assert_eq!(nations.kingdom_seats, babel.kingdom_seats);
}
