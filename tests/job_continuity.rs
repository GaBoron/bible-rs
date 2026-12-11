use bible_rs::{CHAPTERS, Life, World};
fn at(n: u16) -> World {
    CHAPTERS
        .iter()
        .find(|c| c.book == "Job" && c.number == n)
        .unwrap()
        .execute()
        .world
}
#[test]
fn speeches_do_not_apply_accusations_and_restoration_does_not_erase_the_loss() {
    let loss = at(1);
    assert_eq!(loss.job.livestock.unwrap().sheep, 0);
    assert_eq!(loss.job.children_lost, Some((7, 3)));
    assert_eq!(at(37).job.livestock, loss.job.livestock);
    let restored = at(42);
    assert_eq!(
        restored.job.livestock,
        loss.job.opening_livestock.map(|h| h.doubled())
    );
    assert_eq!(restored.job.children_lost, loss.job.children_lost);
    assert_eq!(restored.job.children_in_later_household, Some((7, 3)));
    assert!(restored.person("Jemimah").unwrap().parents.contains("Job"));
    assert_eq!(restored.person("Job").unwrap().life, Life::Dead);
    assert_eq!(restored.person("Job").unwrap().lifespan, None);
}
