use super::trace_verses;
use crate::levitical::{BloodDestination, Offering};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch09.txt"), t, |verse| match verse {
        1 => {
            if let Some(ordination) = &mut w.leviticus.ordination {
                if ordination.completed_days == ordination.required_days {
                    ordination.first_service_day = ordination.completed_days.checked_add(1);
                    w.leviticus
                        .priests_in_service
                        .clone_from(&w.leviticus.ordination_candidates);
                    if w.leviticus.priests_in_service.contains("Aaron") {
                        w.leviticus.high_priest_in_service = Some("Aaron");
                    }
                }
            }
        }
        8 => {
            if w.leviticus.high_priest_in_service == Some("Aaron") {
                w.leviticus.inaugural_offerings.insert(Offering::Sin);
            }
        }
        12 => {
            if w.leviticus.high_priest_in_service == Some("Aaron") {
                w.leviticus.inaugural_offerings.insert(Offering::Burnt);
            }
        }
        15 => {
            // The congregation's goat follows the outer-altar procedure just enacted (vv. 8–11).
            if w.leviticus.inaugural_offerings.contains(&Offering::Sin)
                && w.exodus.sanctuary_placements.contains_key("bronze altar")
            {
                w.leviticus.congregation_goat_blood = Some(BloodDestination::OuterAltar);
            }
        }
        17 => {
            if w.leviticus.high_priest_in_service == Some("Aaron") {
                w.leviticus.inaugural_offerings.insert(Offering::Grain);
            }
        }
        18 => {
            if w.leviticus.high_priest_in_service == Some("Aaron") {
                w.leviticus.inaugural_offerings.insert(Offering::Peace);
            }
        }
        23 => {
            if w.leviticus.high_priest_in_service == Some("Aaron") {
                w.relocate(&["Moses", "Aaron"], "Tent of Meeting entrance");
                w.leviticus.glory_seen_at_first_service = true;
            }
        }
        _ => {}
    });
}
