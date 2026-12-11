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

#[test]
fn the_schedule_inherits_passover_and_atonement_but_does_not_advance_time() {
    use bible_rs::levitical::CalendarRule;
    let lev22 = world("Leviticus", 22);
    let lev23 = world("Leviticus", 23);
    assert_eq!(lev23.exodus, lev22.exodus);
    assert_eq!(lev23.people(), lev22.people());
    let atonement = lev22.leviticus.atonement.unwrap();
    assert_eq!(
        lev23.leviticus.feasts["Day of Atonement"],
        CalendarRule::Date {
            month: atonement.month,
            day: atonement.day
        }
    );
    assert_eq!(
        lev23.leviticus.feasts["Passover at evening"],
        CalendarRule::Date { month: 1, day: 14 }
    );
    assert_eq!(
        lev23.leviticus.feasts["Weeks (Harvest)"],
        CalendarRule::AfterFirstSheaf { elapsed_days: 49 }
    );
}

#[test]
fn the_case_resolves_and_bread_uses_the_existing_tabernacle() {
    use bible_rs::{Life, levitical::Verdict};
    let before = world("Leviticus", 23);
    let after = world("Leviticus", 24);
    assert!(before.exodus.sanctuary_placements.contains_key("table"));
    assert!(before.leviticus.bread.is_none());
    let bread = after.leviticus.bread.unwrap();
    assert_eq!(bread.rows * bread.loaves_per_row, 12);
    assert_eq!(bread.flour_ephah_tenths(), 24);
    assert_eq!(
        after.leviticus.evening_to_morning_lamp_caretaker,
        Some("Aaron")
    );
    let id = after.leviticus.blasphemy_case_accused.unwrap();
    assert!(before.person(id).is_none());
    let person = after.person(id).unwrap();
    assert!(person.parents.contains("Shelomith"));
    assert_eq!(person.life, Life::Dead);
    assert_eq!(person.place, Some("outside Sinai camp"));
    assert_eq!(after.leviticus.blasphemy_case, Some(Verdict::CarriedOut));
    assert!(!after.captives.contains(id));
}

#[test]
fn jubilee_preserves_different_estates_and_redeems_unserved_years() {
    use bible_rs::levitical::{Estate, JubileeTreatment};
    let before = world("Leviticus", 24);
    let after = world("Leviticus", 25);
    let law = &after.leviticus;
    let rule = law.jubilee.unwrap();
    assert_eq!(
        Some(rule.land_sabbath_years),
        before.exodus.fallow_every_years
    );
    assert_eq!(rule.jubilee_year, rule.land_sabbath_years * rule.cycles + 1);
    assert_eq!(
        law.jubilee_proclamation,
        before.leviticus.feasts.get("Day of Atonement").copied()
    );
    assert_eq!(
        law.jubilee_treatment(Estate::Field),
        Some(JubileeTreatment::Returns)
    );
    assert_eq!(
        law.jubilee_treatment(Estate::WalledHouse),
        Some(JubileeTreatment::DoesNotReturn)
    );
    assert_eq!(
        law.jubilee_treatment(Estate::LeviteHouse),
        Some(JubileeTreatment::Returns)
    );
    assert_eq!(
        law.jubilee_treatment(Estate::LevitePasture),
        Some(JubileeTreatment::MayNotBeSold)
    );
    assert_eq!(law.service_redemption(280, 7, 2), Some((560, 7)));
    assert_eq!(law.service_redemption(280, 7, 8), None);
    assert_eq!(after.people(), before.people());
    assert_eq!(after.buildings, before.buildings);
}

#[test]
fn closing_rules_do_exact_arithmetic_without_executing_the_future() {
    use bible_rs::levitical::VowSchedule;
    let exodus = world("Exodus", 40);
    let before = world("Leviticus", 24);
    let after = world("Leviticus", 27);
    let law = &after.leviticus;
    assert_eq!(before.people(), after.people());
    assert_eq!(after.exodus, exodus.exodus);
    assert_eq!(after.covenants, before.covenants);
    assert_eq!(law.covenant_remembrance_promised_for.len(), 3);
    assert_eq!(law.standard_vow_gerahs(59, VowSchedule::Female), Some(60));
    assert_eq!(law.standard_vow_gerahs(60, VowSchedule::Female), Some(200));
    assert_eq!(law.standard_vow_gerahs(240, VowSchedule::Male), Some(1000));
    assert_eq!(law.standard_vow_gerahs(720, VowSchedule::Male), Some(300));
    assert_eq!(law.standard_vow_gerahs(0, VowSchedule::Male), None);
    assert_eq!(law.redemption_gerahs(13), Some(312));
    assert_eq!(law.livestock_tithe(1..24), Some(vec![10, 20]));
    assert!(law.commands_concluded_at_sinai);
}
