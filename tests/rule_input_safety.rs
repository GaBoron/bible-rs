use bible_rs::{
    chapter, deuteronomic::DeuteronomyState, levitical::LeviticusState, wilderness::NumbersState,
};

#[test]
fn unset_or_invalid_rule_denominators_do_not_panic_or_authorize_an_action() {
    let debt = DeuteronomyState {
        local_tithe_interval: Some(0),
        debt_release_interval: Some(0),
        public_reading_interval: Some(0),
        ..Default::default()
    };
    assert_eq!(debt.tithe_route(1, false), None);
    assert_eq!(debt.remits_claim(7, true), None);
    assert_eq!(debt.law_reading_due(7, "Booths"), None);

    let wilderness = NumbersState {
        levite_tithe_denominator: Some(0),
        ..Default::default()
    };
    assert_eq!(wilderness.levite_tithe_share(20), None);

    let law = LeviticusState {
        livestock_tithe_interval: Some(0),
        ..Default::default()
    };
    assert_eq!(law.livestock_tithe(1..=20), None);
}

#[test]
fn valid_statutes_evaluate_the_supplied_year_or_sequence() {
    let w = chapter("Deuteronomy", 31).unwrap().execute().world;
    assert_eq!(w.deuteronomy.law_reading_due(0, "Booths"), None);
    assert_eq!(w.deuteronomy.law_reading_due(7, "Passover"), Some(false));
    assert_eq!(w.deuteronomy.law_reading_due(7, "Booths"), Some(true));
    assert_eq!(w.leviticus.livestock_tithe(1..=25), Some(vec![10, 20]));
}
