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
