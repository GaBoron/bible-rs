use super::trace_verses;
use crate::Life;
use crate::levitical::{Offering, Ordination};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch08.txt"), t, |verse| match verse {
        6 => {
            let candidates = w
                .exodus
                .priests_anointed
                .iter()
                .copied()
                .filter(|&id| {
                    w.person(id).is_some_and(|p| {
                        p.life == Life::Alive && (id == "Aaron" || p.parents.contains("Aaron"))
                    })
                })
                .collect::<Vec<_>>();
            if w.exodus.sanctuary_erected {
                w.relocate(&candidates, "Tent of Meeting entrance");
            }
        }
        15 => {
            w.leviticus.altar_purified = w.exodus.sanctuary_placements.contains_key("bronze altar");
        }
        22 => {
            w.leviticus
                .prescribed_offerings
                .insert(Offering::Ordination);
        }
        30 => {
            w.leviticus.ordination_candidates.extend(
                w.exodus
                    .priests_anointed
                    .iter()
                    .copied()
                    .filter(|&id| {
                        w.person(id).is_some_and(|p| {
                            p.life == Life::Alive && p.place == Some("Tent of Meeting entrance")
                        })
                    })
                    .collect::<Vec<_>>(),
            );
        }
        33 => {
            // This chapter reports faithful observance, while ch. 9 gives the next day explicitly.
            if let Some(required_days) = w.exodus.consecration_days_prescribed {
                w.leviticus.ordination = Some(Ordination {
                    required_days,
                    completed_days: 0,
                    first_service_day: None,
                });
            }
        }
        36 => {
            if !w.leviticus.ordination_candidates.is_empty() {
                if let Some(ordination) = &mut w.leviticus.ordination {
                    ordination.completed_days = ordination.required_days;
                }
            }
        }
        _ => {}
    });
}
