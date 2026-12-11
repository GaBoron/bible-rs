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
fn first_census_is_an_enrollment_not_new_people_or_a_second_tabernacle() {
    let before = world("Leviticus", 27);
    let after = world("Numbers", 1);
    assert_eq!(before.people(), after.people());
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
