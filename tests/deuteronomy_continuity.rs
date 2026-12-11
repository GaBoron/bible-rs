use bible_rs::{CHAPTERS, Life, TabletState, World, deuteronomic::TitheRoute};

fn after(book: &str, verse: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == book && c.number == verse)
        .unwrap()
        .execute()
        .world
}

fn moab(chapter: u16) -> World {
    after("Deuteronomy", chapter)
}

#[test]
fn remembered_journeys_do_not_replay_conquests_or_reopen_an_inheritance() {
    let before = after("Numbers", 36);
    let after = moab(3);
    assert_eq!(after.numbers, before.numbers);
    assert_eq!(after.exodus.camp, before.exodus.camp);
    for person in ["Sihon", "Og", "Machir", "Mahlah"] {
        assert_eq!(after.person(person), before.person(person));
    }
    assert!(!after.numbers.eastern_service_fulfilled);
    assert_eq!(after.deuteronomy.address_date, Some((40, 11, 1)));
}

#[test]
fn recounting_sinai_and_the_wilderness_does_not_rebuild_the_ark_or_replace_its_priest() {
    let before = after("Numbers", 36);
    let recollection = moab(10);
    assert_eq!(recollection.buildings, before.buildings);
    assert_eq!(recollection.exodus.testimony_tablets, TabletState::InTheArk);
    assert_eq!(recollection.person("Aaron"), before.person("Aaron"));
    assert_eq!(
        recollection.leviticus.high_priest_in_service,
        Some("Eleazar")
    );
}

#[test]
fn eastern_refuges_are_real_but_western_refuges_are_only_ordered() {
    assert!(moab(3).deuteronomy.eastern_refuge_cities.is_empty());
    let marked = moab(4);
    assert_eq!(marked.deuteronomy.eastern_refuge_cities.len(), 3);
    assert!(marked.places.contains("Bezer"));
    assert_eq!(
        marked.deuteronomy.eligible_for_refuge(true, false),
        Some(true)
    );
    assert_eq!(
        marked.deuteronomy.eligible_for_refuge(true, true),
        Some(false)
    );
    let instructions = moab(19);
    assert_eq!(
        instructions.deuteronomy.eastern_refuge_cities,
        marked.deuteronomy.eastern_refuge_cities
    );
    assert_eq!(
        instructions.deuteronomy.western_refuge_cities_required,
        Some(3)
    );
    assert_eq!(
        instructions
            .deuteronomy
            .additional_refuge_cities_if_enlarged,
        Some(3)
    );
    assert_eq!(
        instructions.deuteronomy.enough_witnesses(false, 1),
        Some(false)
    );
    assert_eq!(
        instructions.deuteronomy.enough_witnesses(false, 2),
        Some(true)
    );
}

#[test]
fn tithe_destination_and_release_depend_on_the_case_and_year() {
    let rules = moab(15).deuteronomy;
    assert_eq!(rules.tithe_route(0, false), None);
    assert_eq!(
        rules.tithe_route(1, false),
        Some(TitheRoute::ChosenPlaceInKind)
    );
    assert_eq!(
        rules.tithe_route(1, true),
        Some(TitheRoute::ExchangeForMoney)
    );
    assert_eq!(
        rules.tithe_route(3, true),
        Some(TitheRoute::LocalDistribution)
    );
    assert_eq!(rules.remits_claim(6, true), Some(false));
    assert_eq!(rules.remits_claim(7, false), Some(false));
    assert_eq!(rules.remits_claim(7, true), Some(true));
    assert_eq!(rules.law_reading_due(7, "Booths"), None);
    let reading = moab(31).deuteronomy;
    assert_eq!(reading.public_reading_interval, rules.debt_release_interval);
    assert_eq!(reading.law_reading_due(7, "Weeks"), Some(false));
    assert_eq!(reading.law_reading_due(7, "Booths"), Some(true));
}

#[test]
fn moab_covenant_exists_without_replacing_sinai_or_enacting_the_curses() {
    let before = moab(27);
    let words = moab(28);
    let covenant = moab(30);
    assert_eq!(words.people(), before.people());
    assert_eq!(words.destroyed_places, before.destroyed_places);
    assert_eq!(words.buildings, before.buildings);
    assert_eq!(covenant.exodus, before.exodus);
    assert_eq!(covenant.covenants, before.covenants);
    assert_eq!(covenant.deuteronomy.moab_covenant_place, before.exodus.camp);
    assert!(covenant.deuteronomy.covenant_includes_absent);
    assert!(covenant.deuteronomy.covenant_choice_proclaimed);
    assert!(!covenant.buildings.contains_key("Mount Ebal"));
}

#[test]
fn joshua_inherits_leadership_only_after_moses_dies_and_is_mourned() {
    let commissioned = moab(31);
    assert!(commissioned.numbers.joshua_commissioned_with_eleazar);
    assert_eq!(commissioned.deuteronomy.tent_commission, Some("Joshua"));
    assert_eq!(commissioned.deuteronomy.recognized_leader, None);
    assert!(commissioned.deuteronomy.law_to_be_set_beside_ark);
    let ordered = moab(32);
    assert!(ordered.deuteronomy.song_taught);
    assert_eq!(ordered.deuteronomy.song_reciters.len(), 2);
    assert_eq!(ordered.deuteronomy.moses_ascent_command, Some("Mount Nebo"));
    assert_ne!(ordered.person("Moses").unwrap().place, Some("Mount Nebo"));
    assert_ne!(moab(33).person("Moses").unwrap().life, Life::Dead);
    let done = moab(34);
    let moses = done.person("Moses").unwrap();
    assert_eq!(moses.life, Life::Dead);
    assert_eq!(moses.lifespan, Some(120));
    assert_eq!(moses.place, Some("Mount Nebo"));
    assert_eq!(done.deuteronomy.mourning_days_for_moses, Some(30));
    assert_eq!(
        done.deuteronomy.moses_burial_region,
        Some("valley in Moab opposite Beth Peor")
    );
    assert_eq!(done.person("Joshua"), commissioned.person("Joshua"));
    assert!(done.person("Joshua").unwrap().parents.contains("Nun"));
    assert_eq!(done.deuteronomy.recognized_leader, Some("Joshua"));
    assert_eq!(done.exodus.camp, commissioned.exodus.camp);
    assert_eq!(done.numbers, commissioned.numbers);
}
