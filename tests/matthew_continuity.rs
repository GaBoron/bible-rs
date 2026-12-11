use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Matthew" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn resurrection_follows_death_without_erasing_the_burial_or_replacing_the_person() {
    let buried = at(27);
    assert_eq!(buried.person("Jesus").unwrap().life, Life::Dead);
    let done = at(28);
    assert_eq!(done.person("Jesus").unwrap().life, Life::Alive);
    assert_eq!(
        done.person("Jesus").unwrap().parents,
        buried.person("Jesus").unwrap().parents
    );
    assert!(done.matthew.risen && done.matthew.crucifixion_recorded && done.matthew.tomb_empty);
    assert_eq!(done.matthew.burial_place, buried.matthew.burial_place);
    assert_eq!(done.matthew.twelve.len(), 12);
    assert_eq!(done.person("John the Baptizer").unwrap().life, Life::Dead);
}
#[test]
fn genealogies_parables_and_prayers_have_distinct_spans() {
    use bible_rs::PassageKind::*;
    let c = |n| {
        CHAPTERS
            .iter()
            .find(|c| c.book == "Matthew" && c.number == n)
            .unwrap()
            .execute()
    };
    let opening = c(1).trace;
    assert_eq!(opening.passages()[0].kind, Genealogy);
    assert_eq!(opening.passages()[0].last_verse, 17);
    assert_eq!(opening.passages()[1].kind, Narrative);
    assert!(
        c(6).trace
            .passages()
            .iter()
            .any(|unit| unit.kind == Prayer && unit.first_verse == 9)
    );
    assert!(
        c(13)
            .trace
            .passages()
            .iter()
            .any(|unit| unit.kind == Parable)
    );
}
