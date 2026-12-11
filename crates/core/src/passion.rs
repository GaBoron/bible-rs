//! Historical events in the Passion narratives, separated from their witnesses.

use crate::{Life, World};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum PassionEvent {
    BarabbasReleased,
    JesusDied,
    JesusBuried,
    JesusRose,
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
pub enum WitnessKind {
    Narrated,
    Announcement,
    Encounter,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Witness {
    pub gospel: Gospel,
    pub chapter: u16,
    pub verse: u16,
    pub kind: WitnessKind,
}

impl Witness {
    pub const fn new(gospel: Gospel, chapter: u16, verse: u16, kind: WitnessKind) -> Self {
        Self {
            gospel,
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
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PassionHistory {
    events: BTreeMap<PassionEvent, EventRecord>,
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
        if let Some(record) = self.passion.events.get_mut(&event) {
            record.applied_at = Some(witness);
        }
        match event {
            PassionEvent::BarabbasReleased => self.passion.barabbas_in_custody = Some(false),
            PassionEvent::JesusDied => {
                self.record("Jesus", "Jesus");
                self.move_to("Jesus", "Golgotha");
                self.die("Jesus");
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
        }
    }
}
