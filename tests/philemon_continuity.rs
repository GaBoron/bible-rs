use bible_rs::CHAPTERS;
#[test]
fn the_request_records_no_invented_payment_or_amount() {
    let w = CHAPTERS
        .iter()
        .find(|c| c.book == "Philemon" && c.number == 1)
        .unwrap()
        .execute()
        .world;
    assert!(w.philemon.onesimus_commended && w.philemon.any_debt_offered_on_pauls_account);
    assert!(w.person("Onesimus").unwrap().assets.is_empty());
}
#[test]
fn greeting_request_and_blessing_are_separately_addressable() {
    use bible_rs::PassageKind::*;
    let execution = CHAPTERS
        .iter()
        .find(|c| c.book == "Philemon" && c.number == 1)
        .unwrap()
        .execute();
    let ranges = execution.trace.passages();
    assert_eq!(ranges[0].kind, Greeting);
    assert_eq!(ranges[2].kind, Exhortation);
    assert_eq!(ranges[2].first_verse, 8);
    assert_eq!(ranges.last().unwrap().kind, Blessing);
    assert_eq!(ranges.last().unwrap().last_verse, 25);
}
