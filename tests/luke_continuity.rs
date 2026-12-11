use bible_rs::{CHAPTERS, Life};
#[test]
fn the_birth_account_enriches_johns_family_without_resurrecting_him() {
    let w = CHAPTERS
        .iter()
        .find(|c| c.book == "Luke" && c.number == 24)
        .unwrap()
        .execute()
        .world;
    let p = w.person("John the Baptizer").unwrap();
    assert_eq!(p.life, Life::Dead);
    assert!(p.parents.contains("Elizabeth (mother of John)"));
    assert!(w.luke.emmaus_appearance_reported && w.luke.ascension_reported);
}
