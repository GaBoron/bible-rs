use bible_rs::{CHAPTERS, World};

fn world(book: &str, number: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == book && c.number == number)
        .unwrap()
        .execute()
        .world
}

#[test]
fn leviticus_reads_the_existing_sanctuary_and_keeps_exodus_state() {
    let ex = world("Exodus", 40);
    let lev = world("Leviticus", 1);
    assert_eq!(lev.exodus, ex.exodus);
    assert_eq!(lev.people(), ex.people());
    assert!(lev.leviticus.first_instruction_from_tent);
    use bible_rs::levitical::Animal;
    assert_eq!(
        ex.leviticus
            .burnt_offering_allowed(Animal::Cattle, true, true),
        None
    );
    assert_eq!(
        lev.leviticus
            .burnt_offering_allowed(Animal::Cattle, true, true),
        Some(true)
    );
    assert_eq!(
        lev.leviticus
            .burnt_offering_allowed(Animal::Cattle, false, true),
        Some(false)
    );
    assert_eq!(
        lev.leviticus
            .burnt_offering_allowed(Animal::YoungPigeon, false, false),
        Some(true)
    );
}

#[test]
fn confessing_and_repaying_use_the_rule_in_force() {
    use bible_rs::levitical::{BloodDestination, Means, SinPortion};
    let lev4 = world("Leviticus", 4);
    assert_eq!(lev4.leviticus.confession_offering(false, false), None);
    assert_eq!(
        lev4.leviticus.sin_portion(BloodDestination::InsideTent),
        None
    );
    let lev5 = world("Leviticus", 5).leviticus;
    assert_eq!(lev5.confession_offering(true, false), Some(Means::Flock));
    assert_eq!(lev5.confession_offering(false, true), Some(Means::Birds));
    assert_eq!(lev5.confession_offering(false, false), Some(Means::Flour));
    assert_eq!(lev5.restitution_gerahs(11, 20), Some(264));
    assert!(!lev5.restitution_for_wronging_neighbour);
    let lev6 = world("Leviticus", 6).leviticus;
    assert!(lev6.restitution_for_wronging_neighbour);
    assert!(lev6.continued_altar_fire);
    assert_eq!(
        lev6.sin_portion(BloodDestination::OuterAltar),
        Some(SinPortion::EatAtSanctuary)
    );
    assert_eq!(
        lev6.sin_portion(BloodDestination::InsideTent),
        Some(SinPortion::Burn)
    );
}

#[test]
fn thanksgiving_ends_earlier_than_vow_offerings_and_meat_can_be_disqualified() {
    use bible_rs::levitical::{PeacePortion, PeacePurpose};
    let law = world("Leviticus", 7).leviticus;
    assert_eq!(
        law.peace_portion(PeacePurpose::Thanksgiving, 1, false, true),
        Some(PeacePortion::Eat)
    );
    assert_eq!(
        law.peace_portion(PeacePurpose::Thanksgiving, 2, false, true),
        Some(PeacePortion::Burn)
    );
    assert_eq!(
        law.peace_portion(PeacePurpose::Vow, 2, false, true),
        Some(PeacePortion::Eat)
    );
    assert_eq!(
        law.peace_portion(PeacePurpose::Vow, 3, false, true),
        Some(PeacePortion::NotAccepted)
    );
    assert_eq!(
        law.peace_portion(PeacePurpose::Vow, 3, false, false),
        Some(PeacePortion::Burn)
    );
    assert_eq!(
        law.peace_portion(PeacePurpose::Freewill, 1, true, true),
        Some(PeacePortion::Burn)
    );
}

#[test]
fn ordination_begins_service_and_the_deaths_remove_two_officiants() {
    use bible_rs::{
        Life,
        levitical::{BloodDestination, Offering},
    };
    let lev8 = world("Leviticus", 8);
    assert!(lev8.leviticus.altar_purified);
    let days = lev8.leviticus.ordination.unwrap();
    assert_eq!(days.completed_days, 7);
    assert_eq!(days.first_service_day, None);
    assert!(lev8.leviticus.priests_in_service.is_empty());
    let lev9 = world("Leviticus", 9);
    assert_eq!(
        lev9.leviticus.ordination.unwrap().first_service_day,
        Some(8)
    );
    assert_eq!(lev9.leviticus.priests_in_service.len(), 5);
    assert_eq!(lev9.leviticus.inaugural_offerings.len(), 4);
    assert!(
        lev9.leviticus
            .inaugural_offerings
            .contains(&Offering::Peace)
    );
    assert_eq!(
        lev9.leviticus.congregation_goat_blood,
        Some(BloodDestination::OuterAltar)
    );
    assert!(!lev9.leviticus.congregation_goat_burned);
    let lev10 = world("Leviticus", 10);
    assert_eq!(
        lev10
            .leviticus
            .priests_in_service
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        ["Aaron", "Eleazar", "Ithamar"]
    );
    for id in ["Nadab", "Abihu"] {
        let p = lev10.person(id).unwrap();
        assert_eq!(p.life, Life::Dead);
        assert_eq!(p.place, Some("outside Sinai camp"));
        assert_eq!(p.parents, lev9.person(id).unwrap().parents);
    }
    assert_eq!(
        lev10.person("Mishael").unwrap().parents,
        lev9.person("Mishael").unwrap().parents
    );
    assert!(lev10.leviticus.moses_accepts_aarons_explanation);
}

#[test]
fn ritual_inspection_uses_the_observed_case_and_does_not_invent_camp_incidents() {
    use bible_rs::levitical::Inspection;
    let lev10 = world("Leviticus", 10);
    let lev15 = world("Leviticus", 15);
    assert_eq!(lev15.people(), lev10.people());
    assert_eq!(lev15.buildings, lev10.buildings);
    let law = lev15.leviticus;
    assert_eq!(law.land_animal_edible(true, false), Some(false));
    assert_eq!(law.fish_edible(true, true), Some(true));
    assert_eq!(law.postpartum_durations(true), Some((7, 33)));
    assert_eq!(law.postpartum_durations(false), Some((14, 66)));
    assert_eq!(
        law.inspect_bright_spot(false, false, false, false),
        Some(Inspection::ReinspectAfter(7))
    );
    assert_eq!(
        law.inspect_bright_spot(true, true, false, false),
        Some(Inspection::Unclean)
    );
    assert_eq!(
        law.inspect_bright_spot(false, false, true, true),
        Some(Inspection::Unclean)
    );
    assert_eq!(
        law.inspect_bright_spot(false, false, false, true),
        Some(Inspection::Clean)
    );
}

#[test]
fn the_entry_rule_remembers_the_deaths_without_enacting_an_annual_ritual() {
    let lev15 = world("Leviticus", 15);
    let lev16 = world("Leviticus", 16);
    assert_eq!(lev16.people(), lev15.people());
    assert_eq!(lev16.exodus, lev15.exodus);
    let law = lev16.leviticus;
    assert!(law.atonement_addresses_priestly_deaths);
    assert_eq!(
        law.allows_sanctuary_entry_for_atonement("Aaron", 7, 10, true),
        Some(true)
    );
    for (person, month, day, incense) in [
        ("Aaron", 7, 11, true),
        ("Aaron", 7, 10, false),
        ("Eleazar", 7, 10, true),
        ("Nadab", 7, 10, true),
    ] {
        assert_eq!(
            law.allows_sanctuary_entry_for_atonement(person, month, day, incense),
            Some(false)
        );
    }
}
