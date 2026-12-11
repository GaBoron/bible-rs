//! Applicability of selected ancient civil ordinances, not historical judgments
//! or modern legal advice. No case evaluation mutates World.

use crate::world::ExodusState;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Livestock {
    Ox,
    Donkey,
    Sheep,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TheftOutcome {
    FoundAliveWithThief,
    KilledOrSold,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum OxLoss {
    Ordinary,
    KnownDangerNotConfined,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CustodyLoss {
    UnseenLossWithAcceptedOath,
    UnseenLossWithoutAcceptedOath,
    Stolen,
    TornWithEvidence,
    TornWithoutEvidence,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum BorrowedLoss {
    OwnerAbsent,
    OwnerPresent,
    Hired,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remedy {
    PitOwnerPaysAndTakesCarcass,
    DivideSaleProceedsAndCarcass,
    ReplaceOxAndKeepCarcass,
    NoRestitution,
    ThiefMakesRestitution,
    BorrowerMakesRestitution,
    GovernedByHire,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct SinaiCivilRules {
    pub uncovered_pit: Option<Remedy>,
    pub ox_kills_ox: Option<(Remedy, Remedy)>,
    pub entrusted_animals: Option<EntrustedAnimals>,
    pub borrowed_animals: Option<BorrowedAnimals>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct EntrustedAnimals {
    pub accepted_oath: Remedy,
    pub theft: Remedy,
    pub evidence_of_tearing: Remedy,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct BorrowedAnimals {
    pub absent_owner: Remedy,
    pub present_owner: Remedy,
    pub hired: Remedy,
}

impl SinaiCivilRules {
    /// Exodus 21:33–34 names a bull or a donkey, not every species.
    pub fn pit_loss(&self, uncovered: bool, animal: Livestock) -> Option<Remedy> {
        if uncovered && matches!(animal, Livestock::Ox | Livestock::Donkey) {
            self.uncovered_pit
        } else {
            None
        }
    }

    pub fn ox_loss(&self, case: OxLoss) -> Option<Remedy> {
        let (ordinary, known_danger) = self.ox_kills_ox?;
        Some(match case {
            OxLoss::Ordinary => ordinary,
            OxLoss::KnownDangerNotConfined => known_danger,
        })
    }

    pub fn custody_loss(&self, case: CustodyLoss) -> Option<Remedy> {
        let rules = self.entrusted_animals.as_ref()?;
        Some(match case {
            CustodyLoss::UnseenLossWithAcceptedOath => rules.accepted_oath,
            CustodyLoss::Stolen => rules.theft,
            CustodyLoss::TornWithEvidence => rules.evidence_of_tearing,
            // No automatic release where its stipulated oath or evidence is missing.
            CustodyLoss::UnseenLossWithoutAcceptedOath | CustodyLoss::TornWithoutEvidence => {
                return None;
            }
        })
    }

    pub fn borrowed_loss(&self, case: BorrowedLoss) -> Option<Remedy> {
        let rules = self.borrowed_animals.as_ref()?;
        Some(match case {
            BorrowedLoss::OwnerAbsent => rules.absent_owner,
            BorrowedLoss::OwnerPresent => rules.present_owner,
            BorrowedLoss::Hired => rules.hired,
        })
    }
}

impl ExodusState {
    /// Return a number of animals of the stolen kind. Does not infer a rate
    /// for a donkey killed or sold, and does not confiscate any actual herd.
    pub fn theft_restitution(
        &self,
        animal: Livestock,
        outcome: TheftOutcome,
        count: u32,
    ) -> Option<u32> {
        let multiplier = match outcome {
            TheftOutcome::FoundAliveWithThief => self.live_stock_recovery_multiplier?,
            TheftOutcome::KilledOrSold => *self.livestock_restitution.get(match animal {
                Livestock::Ox => "ox",
                Livestock::Sheep => "sheep",
                Livestock::Donkey => return None,
            })?,
        };
        count.checked_mul(u32::from(multiplier))
    }
}
