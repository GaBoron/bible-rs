use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Acts" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn the_apostles_use_existing_identities_and_the_assembly_grows_after_the_ascension() {
    let a = at(1);
    assert!(a.acts.ascension);
    assert!(!a.acts.pentecost);
    assert!(a.acts.apostles_after_lot.contains("Matthias"));
    assert!(!a.acts.apostles_after_lot.contains("Judas Iscariot"));
    assert_eq!(at(2).acts.pentecost_added_about, Some(3000));
}
#[test]
fn the_appeal_leads_to_rome_without_inventing_pauls_end() {
    assert_eq!(at(23).acts.pauls_custody, Some("Caesarea"));
    let b = at(28);
    assert!(b.acts.caesar_appeal && b.acts.saul_baptized);
    assert_eq!(b.person("Saul of Tarsus").unwrap().name, "Paul");
    assert_eq!(b.person("Saul of Tarsus").unwrap().life, Life::Alive);
    assert_eq!(b.person("Saul of Tarsus").unwrap().place, Some("Rome"));
    assert_eq!(b.person("James (son of Zebedee)").unwrap().life, Life::Dead);
}
