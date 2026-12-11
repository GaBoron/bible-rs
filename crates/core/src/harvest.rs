//! The grain, vineyard, olive, and orchard prescriptions are rules, not farm transactions.

use std::collections::BTreeSet;
use std::num::NonZeroU16;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Remnant {
    FieldEdge,
    LooseGrain,
    ForgottenSheaf,
    VineyardGleanings,
    FallenGrapes,
    OlivesAfterBeating,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Beneficiary {
    Poor,
    Foreigner,
    Fatherless,
    Widow,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum HarvestLaw {
    FieldMargins,
    VineyardGleaning,
    ForgottenSheaf,
    OliveBranches,
    VineyardSecondPass,
    Orchard,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FruitUse {
    Forbidden,
    HolyForPraise,
    MayBeEaten,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HarvestLaws {
    proclaimed: BTreeSet<HarvestLaw>,
}

impl HarvestLaw {
    pub const fn reference(self) -> (&'static str, u16, u16, u16) {
        match self {
            Self::FieldMargins => ("Leviticus", 19, 9, 10),
            Self::VineyardGleaning => ("Leviticus", 19, 10, 10),
            Self::ForgottenSheaf => ("Deuteronomy", 24, 19, 19),
            Self::OliveBranches => ("Deuteronomy", 24, 20, 20),
            Self::VineyardSecondPass => ("Deuteronomy", 24, 21, 21),
            Self::Orchard => ("Leviticus", 19, 23, 25),
        }
    }

    fn beneficiaries(self, remnant: Remnant) -> &'static [Beneficiary] {
        use Beneficiary::*;
        use Remnant::*;
        match (self, remnant) {
            (Self::FieldMargins, FieldEdge | LooseGrain)
            | (Self::VineyardGleaning, VineyardGleanings | FallenGrapes) => &[Poor, Foreigner],
            (Self::ForgottenSheaf, ForgottenSheaf)
            | (Self::OliveBranches, OlivesAfterBeating)
            | (Self::VineyardSecondPass, VineyardGleanings) => &[Foreigner, Fatherless, Widow],
            _ => &[],
        }
    }
}

impl HarvestLaws {
    pub fn proclaim(&mut self, law: HarvestLaw) {
        self.proclaimed.insert(law);
    }

    /// List each applicable prohibition on the landholder taking the remnant.
    /// Separate statutes stay separate even if they cover the same crop.
    pub fn reserves(
        &self,
        remnant: Remnant,
    ) -> impl Iterator<Item = (HarvestLaw, &'static [Beneficiary])> + '_ {
        self.proclaimed.iter().filter_map(move |&law| {
            let group = law.beneficiaries(remnant);
            (!group.is_empty()).then_some((law, group))
        })
    }

    /// Query a year counted from planting; this never creates a field or a harvest.
    pub fn orchard_fruit(&self, year: NonZeroU16) -> Option<FruitUse> {
        self.proclaimed
            .contains(&HarvestLaw::Orchard)
            .then_some(match year.get() {
                1..=3 => FruitUse::Forbidden,
                4 => FruitUse::HolyForPraise,
                _ => FruitUse::MayBeEaten,
            })
    }
}
