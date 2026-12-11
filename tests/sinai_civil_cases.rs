use bible_rs::{
    Replay, chapter,
    sinai_cases::{BorrowedLoss, CustodyLoss, Livestock, OxLoss, Remedy, TheftOutcome},
};

#[test]
fn the_civil_cases_distinguish_applicability_and_missing_evidence() {
    let mut replay = Replay::default();
    replay.seek("Exodus", 20).unwrap();
    assert_eq!(
        replay
            .world()
            .exodus
            .civil_rules
            .pit_loss(true, Livestock::Ox),
        None
    );
    replay.seek("Exodus", 21).unwrap();
    let rules = &replay.world().exodus.civil_rules;
    assert_eq!(
        rules.pit_loss(true, Livestock::Donkey),
        Some(Remedy::PitOwnerPaysAndTakesCarcass)
    );
    assert_eq!(rules.pit_loss(false, Livestock::Donkey), None);
    assert_eq!(rules.pit_loss(true, Livestock::Sheep), None);
    assert_eq!(
        rules.ox_loss(OxLoss::Ordinary),
        Some(Remedy::DivideSaleProceedsAndCarcass)
    );
    assert_eq!(
        rules.ox_loss(OxLoss::KnownDangerNotConfined),
        Some(Remedy::ReplaceOxAndKeepCarcass)
    );
    assert_eq!(rules.borrowed_loss(BorrowedLoss::OwnerAbsent), None);
    let people = replay.world().people().clone();
    replay.seek("Exodus", 22).unwrap();
    assert_eq!(replay.world().people(), &people);
    let rules = &replay.world().exodus.civil_rules;
    assert_eq!(
        rules.custody_loss(CustodyLoss::TornWithEvidence),
        Some(Remedy::NoRestitution)
    );
    assert_eq!(rules.custody_loss(CustodyLoss::TornWithoutEvidence), None);
    assert_eq!(
        rules.custody_loss(CustodyLoss::Stolen),
        Some(Remedy::ThiefMakesRestitution)
    );
    assert_eq!(
        rules.borrowed_loss(BorrowedLoss::OwnerAbsent),
        Some(Remedy::BorrowerMakesRestitution)
    );
    assert_eq!(
        rules.borrowed_loss(BorrowedLoss::OwnerPresent),
        Some(Remedy::NoRestitution)
    );
    assert_eq!(
        rules.borrowed_loss(BorrowedLoss::Hired),
        Some(Remedy::GovernedByHire)
    );
}

#[test]
fn restitution_rates_are_computed_without_inventing_an_unstated_rate() {
    use Livestock::*;
    use TheftOutcome::*;
    let state = chapter("Exodus", 22).unwrap().execute().world.exodus;
    assert_eq!(state.theft_restitution(Ox, KilledOrSold, 3), Some(15));
    assert_eq!(state.theft_restitution(Sheep, KilledOrSold, 2), Some(8));
    assert_eq!(state.theft_restitution(Donkey, KilledOrSold, 1), None);
    assert_eq!(
        state.theft_restitution(Donkey, FoundAliveWithThief, 2),
        Some(4)
    );
    assert_eq!(state.theft_restitution(Sheep, KilledOrSold, u32::MAX), None);
}
