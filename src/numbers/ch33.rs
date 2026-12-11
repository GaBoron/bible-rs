use super::trace_verses;
use crate::Life;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch33.txt"), t, |verse| match verse {
        39 => {
            if w.person("Aaron")
                .is_some_and(|p| p.life == Life::Dead && p.place == Some("Mount Hor"))
            {
                w.numbers.aaron_death_date = Some((40, 5, 1));
                w.age("Aaron", "death at Mount Hor", 123);
                w.person_mut("Aaron").lifespan = Some(123);
            }
        }
        48 => {
            w.numbers.retrospective_itinerary = vec![
                ("Rameses", "Succoth"),
                ("Succoth", "Etham"),
                ("Etham", "before Migdol"),
                ("before Migdol", "Marah"),
                ("Marah", "Elim"),
                ("Elim", "Red Sea"),
                ("Red Sea", "wilderness of Sin"),
                ("wilderness of Sin", "Dophkah"),
                ("Dophkah", "Alush"),
                ("Alush", "Rephidim"),
                ("Rephidim", "wilderness of Sinai"),
                ("wilderness of Sinai", "Kibroth Hattaavah"),
                ("Kibroth Hattaavah", "Hazeroth"),
                ("Hazeroth", "Rithmah"),
                ("Rithmah", "Rimmon Perez"),
                ("Rimmon Perez", "Libnah"),
                ("Libnah", "Rissah"),
                ("Rissah", "Kehelathah"),
                ("Kehelathah", "Mount Shepher"),
                ("Mount Shepher", "Haradah"),
                ("Haradah", "Makheloth"),
                ("Makheloth", "Tahath"),
                ("Tahath", "Terah"),
                ("Terah", "Mithkah"),
                ("Mithkah", "Hashmonah"),
                ("Hashmonah", "Moseroth"),
                ("Moseroth", "Bene Jaakan"),
                ("Bene Jaakan", "Hor Haggidgad"),
                ("Hor Haggidgad", "Jotbathah"),
                ("Jotbathah", "Abronah"),
                ("Abronah", "Ezion Geber"),
                ("Ezion Geber", "Kadesh"),
                ("Kadesh", "Mount Hor"),
                ("Mount Hor", "Zalmonah"),
                ("Zalmonah", "Punon"),
                ("Punon", "Oboth"),
                ("Oboth", "Iye Abarim"),
                ("Iye Abarim", "Dibon Gad"),
                ("Dibon Gad", "Almon Diblathaim"),
                ("Almon Diblathaim", "mountains of Abarim"),
                (
                    "mountains of Abarim",
                    "plains of Moab by the Jordan at Jericho",
                ),
            ];
        }
        _ => {}
    });
}
