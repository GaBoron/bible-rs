use bible_rs::{CHAPTERS, World};
fn world(book: &str, chapter: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == book && c.number == chapter)
        .unwrap()
        .execute()
        .world
}

#[test]
fn first_census_does_not_invent_unnamed_people_or_a_second_tabernacle() {
    let before = world("Leviticus", 27);
    let after = world("Numbers", 1);
    let heads = &after.numbers.sinai_census_heads;
    assert_eq!(heads.len(), 12);
    let named_participants: std::collections::BTreeSet<_> = heads
        .values()
        .flat_map(|id| {
            after
                .person(id)
                .unwrap()
                .parents
                .iter()
                .copied()
                .chain([*id])
        })
        .collect();
    for (id, person) in before.people() {
        if !named_participants.contains(id) {
            assert_eq!(after.person(id), Some(person), "{id}");
        }
    }
    for id in after.people().keys() {
        assert!(
            before.person(id).is_some() || named_participants.contains(id),
            "{id}"
        );
    }
    assert_eq!(before.buildings, after.buildings);
    assert_eq!(before.leviticus, after.leviticus);
    let census = after.numbers.sinai_enrollment.unwrap();
    assert_eq!(census.total(), 603_550);
    assert_eq!(census.minimum_years, 20);
    assert!(!census.enrolled_by_tribe.contains_key("Levi"));
    assert_eq!(after.numbers.census_date, Some((2, 2, 1)));
}

#[test]
fn the_firstborn_payment_uses_the_attested_total_and_inherited_unit() {
    let w = world("Numbers", 3);
    let r = w.numbers.firstborn_substitution.unwrap();
    assert_eq!(
        w.numbers
            .levite_house_counts_at_one_month
            .values()
            .sum::<u32>(),
        22_300
    );
    assert_eq!(r.reported_levites, 22_000);
    assert_eq!(r.excess(), 273);
    assert_eq!(r.total_gerahs(), 27_300);
    assert_eq!(w.numbers.redemption_delivered_to, Some("Aaron"));
    assert!(!w.leviticus.priests_in_service.contains("Nadab"));
}

#[test]
fn transport_and_passover_use_earlier_book_state_without_resetting_dates() {
    let dedication = world("Numbers", 7);
    assert_eq!(dedication.numbers.altar_dedication_date, Some((2, 1, 1)));
    assert_eq!(dedication.numbers.census_date, Some((2, 2, 1)));
    assert_eq!(
        dedication.numbers.dedication_silver_gold_shekels,
        Some((2400, 120))
    );
    assert_eq!(dedication.numbers.transport_wagons_oxen["Kohath"], (0, 0));
    assert_eq!(dedication.numbers.transport_wagons_oxen["Merari"], (4, 8));
    let before = world("Numbers", 9);
    assert!(before.numbers.levites_serving);
    assert_eq!(before.numbers.levite_transport_ages, Some((30, 50)));
    assert_eq!(before.numbers.levite_service_ages, Some((25, 50)));
    assert_eq!(before.numbers.sinai_passover_date, Some((2, 1, 14)));
    assert_eq!(
        before.numbers.alternate_passover_for(false, true),
        Some((2, 14))
    );
    assert_eq!(before.numbers.alternate_passover_for(false, false), None);
    assert!(!before.exodus.camp_may_depart());
    let after = world("Numbers", 10);
    assert_eq!(after.numbers.departure_from_sinai, Some((2, 2, 20)));
    assert_eq!(after.exodus.camp, Some("wilderness of Paran"));
    assert_eq!(
        after.numbers.march_order,
        [
            "Judah",
            "Gershon and Merari",
            "Reuben",
            "Kohath",
            "Ephraim",
            "Dan"
        ]
    );
}

#[test]
fn the_scouts_report_changes_their_futures_but_not_the_previous_census() {
    use bible_rs::Life;
    let before = world("Numbers", 13);
    let after = world("Numbers", 14);
    assert_eq!(
        before.person("Joshua").unwrap().parents,
        world("Exodus", 40).person("Joshua").unwrap().parents
    );
    assert_eq!(before.numbers.scouts.len(), 12);
    for id in after.numbers.scouts.values() {
        let expected = if matches!(*id, "Joshua" | "Caleb") {
            Life::Alive
        } else {
            Life::Dead
        };
        assert_eq!(after.person(id).unwrap().life, expected);
    }
    assert_eq!(
        after.numbers.wandering_years_declared,
        before.numbers.scout_trip_days
    );
    assert_eq!(
        after.numbers.sinai_enrollment,
        before.numbers.sinai_enrollment
    );
    assert!(after.numbers.moab_enrollment.is_none());
}

#[test]
fn eleazar_succeeds_aaron_and_earlier_memorials_survive() {
    use bible_rs::Life;
    let before = world("Numbers", 19);
    let after = world("Numbers", 20);
    assert_eq!(before.leviticus.high_priest_in_service, Some("Aaron"));
    assert!(before.numbers.aaron_rod_stored);
    assert_eq!(before.numbers.corpse_cleansing_days, Some((3, 7)));
    assert_eq!(after.leviticus.high_priest_in_service, Some("Eleazar"));
    assert_eq!(after.numbers.levites_under_priest, Some("Eleazar"));
    assert_eq!(after.person("Aaron").unwrap().life, Life::Dead);
    assert_eq!(after.person("Moses’s sister").unwrap().life, Life::Dead);
    assert_eq!(after.person("Moses’s sister").unwrap().name, "Miriam");
    assert!(after.person("Miriam").is_none());
    assert_eq!(
        after.person("Moses’s sister").unwrap().parents,
        world("Exodus", 40)
            .person("Moses’s sister")
            .unwrap()
            .parents
    );
    assert_eq!(after.numbers.miriam_buried_at, Some("Kadesh"));
    assert!(after.numbers.meribah_leaders_barred.contains("Moses"));
    assert!(after.numbers.aaron_rod_stored);
    assert_eq!(after.numbers.aaron_death_date, None); // ch. 33 gives the date retrospectively.
}

#[test]
fn the_new_enrollment_and_inheritance_depend_on_surviving_people() {
    use bible_rs::Life;
    let before = world("Numbers", 26);
    let after = world("Numbers", 27);
    assert_eq!(
        before.numbers.sinai_enrollment.as_ref().unwrap().total(),
        603_550
    );
    assert_eq!(
        before.numbers.moab_enrollment.as_ref().unwrap().total(),
        601_730
    );
    assert_eq!(
        before.numbers.census_continuity_attested,
        before.numbers.entry_exemptions
    );
    assert_eq!(before.numbers.moab_levites_count_at_one_month, Some(23_000));
    assert!(before.numbers.zelophehad_heirs.is_empty());
    assert_eq!(after.person("Zelophehad").unwrap().life, Life::Dead);
    assert_eq!(after.numbers.zelophehad_heirs.len(), 5);
    for id in &after.numbers.zelophehad_heirs {
        let p = after.person(id).unwrap();
        assert!(p.parents.contains("Zelophehad"));
        assert!(p.assets.contains("claim to Zelophehad's inheritance"));
    }
    assert_eq!(
        after
            .numbers
            .inheritance_route(false, &["brother", "daughter"]),
        Some("daughter")
    );
    assert_eq!(
        after.numbers.inheritance_route(false, &["nearest kinsman"]),
        Some("nearest kinsman")
    );
    assert!(after.numbers.joshua_commissioned_with_eleazar);
    assert_ne!(after.person("Moses").unwrap().life, Life::Dead);
}

#[test]
fn a_third_blessing_and_phinehas_use_the_existing_identifiers() {
    let before = world("Numbers", 23);
    let after = world("Numbers", 25);
    assert_eq!(before.numbers.balaam_blessings.len(), 2);
    assert_eq!(
        after.numbers.balaam_blessings,
        ["high places of Baal", "field of Zophim", "top of Peor"]
    );
    assert_eq!(
        after.person("Phinehas").unwrap().parents,
        world("Exodus", 40).person("Phinehas").unwrap().parents
    );
    assert!(after.numbers.phinehas_priesthood_covenant);
    assert_eq!(after.numbers.recorded_plague_deaths["Baal Peor"], 24_000);
}

#[test]
fn the_tallies_are_computed_and_the_itinerary_never_replays_a_death() {
    use bible_rs::Life;
    let w = world("Numbers", 31);
    assert_eq!(w.numbers.midian_campaign_contingent, Some(12_000));
    assert_eq!(w.numbers.midian_priest_share.unwrap().sheep, 675);
    assert_eq!(w.numbers.midian_priest_share.unwrap().captives, 32);
    assert_eq!(w.numbers.midian_levite_share.unwrap().cattle, 720);
    assert_eq!(w.numbers.midian_levite_share.unwrap().captives, 320);
    assert_eq!(w.person("Balaam").unwrap().life, Life::Dead);
    let before = world("Numbers", 32);
    let after = world("Numbers", 33);
    assert_eq!(before.exodus.camp, after.exodus.camp);
    assert_eq!(before.leviticus, after.leviticus);
    assert_eq!(after.leviticus.high_priest_in_service, Some("Eleazar"));
    assert_eq!(after.person("Aaron").unwrap().life, Life::Dead);
    assert_eq!(after.person("Aaron").unwrap().lifespan, Some(123));
    assert_eq!(after.numbers.aaron_death_date, Some((40, 5, 1)));
    assert_eq!(after.numbers.retrospective_itinerary.len(), 41);
    assert_eq!(
        after.numbers.retrospective_itinerary.last().unwrap().1,
        after.exodus.camp.unwrap()
    );
}

#[test]
fn the_book_ends_with_the_planned_allotment_not_an_early_crossing() {
    let w = world("Numbers", 36);
    assert!(w.numbers.eastern_service_pledged);
    assert!(!w.numbers.eastern_service_fulfilled);
    assert_eq!(w.numbers.eastern_grant_tribes.len(), 3);
    assert_eq!(
        w.numbers
            .allotment_overseers
            .iter()
            .copied()
            .collect::<Vec<_>>(),
        ["Eleazar", "Joshua"]
    );
    assert_eq!(w.numbers.levite_city_total(), Some(48));
    assert_eq!(
        w.numbers.within_inherited_tribe("Manasseh", "Gad"),
        Some(false)
    );
    assert!(w.numbers.daughters_remained_in_manasseh);
    assert!(w.numbers.closes_on_plains_of_moab);
    assert_eq!(
        w.exodus.camp,
        Some("plains of Moab by the Jordan at Jericho")
    );
}

#[test]
fn dedication_tallies_the_gifts_and_preserves_the_separate_reported_total() {
    let state = world("Numbers", 7).numbers;
    assert_eq!(state.dedication_gifts.len(), 12);
    assert_eq!(state.dedication_gifts[0].prince, "Nahshon");
    assert_eq!(state.dedication_gifts[11].prince, "Ahira");
    assert_eq!(
        state.dedication_calculated_totals(),
        state.dedication_reported_totals
    );
    let mut without_census = state.clone();
    without_census.sinai_enrollment = None;
    assert_eq!(
        without_census.dedication_calculated_totals(),
        state.dedication_reported_totals
    );
    without_census.dedication_gifts.pop();
    assert_eq!(
        without_census
            .dedication_calculated_totals()
            .unwrap()
            .silver_shekels,
        2200
    );
    assert_eq!(
        state.dedication_reported_totals.unwrap().silver_shekels,
        2400
    );
}

#[test]
fn the_named_census_head_and_donor_share_an_identity() {
    let census = world("Numbers", 1);
    let id = census.numbers.sinai_census_heads["Reuben"];
    assert_eq!(id, "Elizur");
    assert!(census.person(id).unwrap().parents.contains("Shedeur"));
    let dedication = world("Numbers", 7);
    assert_eq!(dedication.numbers.dedication_gifts[3].prince, id);
    assert_eq!(dedication.person(id), census.person(id));
}
