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

#[test]
fn letter_preserves_sender_recipients_conditions_and_pending_hospitality() {
    use bible_rs::{
        chapter,
        philemon_state::{Addressee, BasisForReception, OfferedObligation},
    };
    let before = chapter("Titus", 3).unwrap().execute().world;
    assert!(before.philemon.correspondence.is_none());
    let world = chapter("Philemon", 1).unwrap().execute().world;
    let letter = world.philemon.correspondence.as_ref().unwrap();
    assert_eq!(letter.primary_sender, "Saul of Tarsus");
    assert_eq!(world.person(letter.primary_sender).unwrap().name, "Paul");
    assert_eq!(letter.associated_sender, "Timothy");
    assert!(
        letter
            .recipients
            .contains(&Addressee::AssemblyInHouseOf("Philemon"))
    );
    assert_eq!(letter.recipients.len(), 4);
    let appeal = letter.appeal.as_ref().unwrap();
    assert!(appeal.asks_for_voluntary_consent);
    assert_eq!(
        appeal.requested_reception,
        [
            BasisForReception::BelovedBrother,
            BasisForReception::AsTheSenderIfPartners
        ]
    );
    assert_eq!(
        appeal.proposed_obligation,
        Some(OfferedObligation::IfAnyWrongOrDebt {
            account_of: "Saul of Tarsus",
            offered_to_repay: true,
        })
    );
    assert!(
        !world
            .person("Onesimus")
            .unwrap()
            .parents
            .contains("Saul of Tarsus")
    );
    assert!(world.person("Onesimus").unwrap().assets.is_empty());
    assert_eq!(letter.guest_room_requested_for, Some("Saul of Tarsus"));
    assert_eq!(before.buildings, world.buildings);
    assert_eq!(
        before.person("Saul of Tarsus"),
        world.person("Saul of Tarsus")
    );
}

#[test]
fn the_letters_senders_resolve_to_people_without_inventing_a_journey() {
    use bible_rs::{Life, chapter};

    let acts = chapter("Acts", 16).unwrap().execute().world;
    let world = chapter("Philemon", 1).unwrap().execute().world;
    let letter = world.philemon.correspondence.as_ref().unwrap();
    let timothy = acts.person(letter.associated_sender).unwrap();
    assert_eq!(timothy.life, Life::Alive);
    assert_eq!(world.person(letter.associated_sender), Some(timothy));

    assert_eq!(
        letter.senders_of_greetings,
        ["Epaphras", "Mark", "Aristarchus", "Demas", "Luke"]
    );
    for &id in &letter.senders_of_greetings {
        let person = world.person(id).unwrap();
        assert_eq!(person.name, id);
        assert_eq!(person.place, None);
    }
}
