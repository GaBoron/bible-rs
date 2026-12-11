//! Historical events in the Passion narratives, separated from their witnesses.

use crate::{Life, World};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PassionEvent {
    JesusArrested,
    BarabbasReleased,
    JesusDied,
    JesusBuried,
    JesusRose,
    JesusAscended,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Gospel {
    Matthew,
    Mark,
    Luke,
    John,
}

impl Gospel {
    pub const fn book(self) -> &'static str {
        match self {
            Self::Matthew => "Matthew",
            Self::Mark => "Mark",
            Self::Luke => "Luke",
            Self::John => "John",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WitnessBook {
    Gospel(Gospel),
    Acts,
}

impl WitnessBook {
    pub const fn name(self) -> &'static str {
        match self {
            Self::Gospel(gospel) => gospel.book(),
            Self::Acts => "Acts",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum AscensionDetail {
    NearBethany,
    DisciplesReturnFromOlivet,
    CloudObscuresSight,
    AtGodsRightHand,
    AppearedOverDays(u8),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct DetailEvidence {
    /// May differ from the verse that narrates the departure.
    pub verse: u16,
    pub detail: AscensionDetail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum ArrestDetail {
    GethsemaneNamed,
    MountOfOlivesNamed,
    GardenAcrossKidron,
    TakenToCaiaphas,
    TakenToAnnasFirst,
    SentFromAnnasToCaiaphas,
    ServantHealed,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct ArrestEvidence {
    pub verse: u16,
    pub detail: ArrestDetail,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum JesusCustody {
    UnderArrest,
    EndedAtDeath,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum WitnessKind {
    Narrated,
    Announcement,
    Encounter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Witness {
    pub book: WitnessBook,
    pub chapter: u16,
    pub verse: u16,
    pub kind: WitnessKind,
}

impl Witness {
    pub const fn new(gospel: Gospel, chapter: u16, verse: u16, kind: WitnessKind) -> Self {
        Self {
            book: WitnessBook::Gospel(gospel),
            chapter,
            verse,
            kind,
        }
    }

    pub const fn acts(chapter: u16, verse: u16, kind: WitnessKind) -> Self {
        Self {
            book: WitnessBook::Acts,
            chapter,
            verse,
            kind,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct EventRecord {
    pub applied_at: Option<Witness>,
    pub witnesses: BTreeSet<Witness>,
    pub arrest_details: BTreeMap<Witness, BTreeSet<ArrestEvidence>>,
    pub ascension_details: BTreeMap<Witness, BTreeSet<DetailEvidence>>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PassionHistory {
    events: BTreeMap<PassionEvent, EventRecord>,
    pub jesus_custody: Option<JesusCustody>,
    pub barabbas_in_custody: Option<bool>,
}

impl PassionHistory {
    pub fn event(&self, id: PassionEvent) -> Option<&EventRecord> {
        self.events.get(&id)
    }

    pub fn events(&self) -> impl Iterator<Item = (PassionEvent, &EventRecord)> {
        self.events.iter().map(|(&key, record)| (key, record))
    }
}

impl World {
    pub fn attest_arrest(&mut self, witness: Witness, details: &[ArrestEvidence]) {
        self.attest_passion(PassionEvent::JesusArrested, witness);
        if let Some(record) = self.passion.events.get_mut(&PassionEvent::JesusArrested) {
            record
                .arrest_details
                .entry(witness)
                .or_default()
                .extend(details.iter().copied());
        }
    }

    pub fn attest_ascension(&mut self, witness: Witness, details: &[DetailEvidence]) {
        self.attest_passion(PassionEvent::JesusAscended, witness);
        if let Some(record) = self.passion.events.get_mut(&PassionEvent::JesusAscended) {
            record
                .ascension_details
                .entry(witness)
                .or_default()
                .extend(details.iter().copied());
        }
    }

    /// Reading a later account adds evidence, not a second transition. The
    /// first applied citation is a canonical playback point, not a date.
    pub fn attest_passion(&mut self, event: PassionEvent, witness: Witness) {
        let record = self.passion.events.entry(event).or_default();
        record.witnesses.insert(witness);
        if record.applied_at.is_some() || witness.kind == WitnessKind::Announcement {
            return;
        }
        let known_dead = self.person("Jesus").is_some_and(|p| p.life == Life::Dead);
        if matches!(event, PassionEvent::JesusBuried | PassionEvent::JesusRose) && !known_dead {
            return;
        }
        if matches!(
            event,
            PassionEvent::JesusArrested | PassionEvent::JesusAscended
        ) && !self
            .person("Jesus")
            .is_some_and(|person| person.life == Life::Alive)
        {
            return;
        }
        if let Some(record) = self.passion.events.get_mut(&event) {
            record.applied_at = Some(witness);
        }
        match event {
            PassionEvent::JesusArrested => {
                self.passion.jesus_custody = Some(JesusCustody::UnderArrest)
            }
            PassionEvent::BarabbasReleased => self.passion.barabbas_in_custody = Some(false),
            PassionEvent::JesusDied => {
                self.record("Jesus", "Jesus");
                self.move_to("Jesus", "Golgotha");
                self.die("Jesus");
                if self.passion.jesus_custody == Some(JesusCustody::UnderArrest) {
                    self.passion.jesus_custody = Some(JesusCustody::EndedAtDeath);
                }
            }
            PassionEvent::JesusBuried => {
                self.move_to("Jesus", "tomb of Joseph of Arimathea");
            }
            PassionEvent::JesusRose => {
                let person = self.person_mut("Jesus");
                person.life = Life::Alive;
                // The encounter does not place him inside the tomb or yet in Galilee.
                person.place = None;
            }
            PassionEvent::JesusAscended => {
                // Keep life unchanged. The witnesses no longer describe an earthly location.
                self.person_mut("Jesus").place = None;
            }
        }
    }
}
