use bible_rs::chapter;

#[test]
fn the_birthright_rule_is_proclaimed_without_distributing_an_estate() {
    let mut before = chapter("Deuteronomy", 20).unwrap().execute().world;
    assert_eq!(before.deuteronomy.inheritance_share(2, 1), None);
    let after = chapter("Deuteronomy", 21).unwrap().execute().world;
    before.deuteronomy.firstborn_portions = Some(2);
    assert_eq!(after, before);
    assert_eq!(after.deuteronomy.inheritance_share(2, 1), Some((2, 3)));
    assert_eq!(after.deuteronomy.inheritance_share(2, 2), Some((1, 3)));
}

#[test]
fn silent_replay_keeps_exact_shares_for_each_birth_rank() {
    let rules = chapter("Joshua", 1).unwrap().execute().world.deuteronomy;
    for sons in 2..=12 {
        let mut allocated = 0;
        for rank in 1..=sons {
            let (units, total) = rules.inheritance_share(sons, rank).unwrap();
            assert_eq!(units, if rank == 1 { 2 } else { 1 });
            assert_eq!(total, u64::from(sons) + 1);
            allocated += units;
        }
        assert_eq!(allocated, u64::from(sons) + 1);
    }
    assert_eq!(
        rules.inheritance_share(u32::MAX, 1),
        Some((2, u64::from(u32::MAX) + 1))
    );
}

#[test]
fn no_ruling_outside_the_competing_sons_case() {
    let mut rules = chapter("Deuteronomy", 21)
        .unwrap()
        .execute()
        .world
        .deuteronomy;
    for (sons, rank) in [(0, 0), (1, 1), (2, 0), (2, 3)] {
        assert_eq!(rules.inheritance_share(sons, rank), None);
    }
    for invalid in [0, 1] {
        rules.firstborn_portions = Some(invalid);
        assert_eq!(rules.inheritance_share(2, 1), None);
    }
}
