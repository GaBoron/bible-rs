use super::trace_verses;
use crate::wilderness::ScoutReport;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch14.txt"), t, |verse| match verse {
        6 => {
            if w.numbers.scouts.get("Ephraim") == Some(&"Joshua") {
                w.numbers
                    .scout_reports
                    .insert("Joshua", ScoutReport::Encouraging);
            }
        }
        30 => {
            w.numbers
                .entry_exemptions
                .extend(w.numbers.scout_reports.iter().filter_map(|(&id, &report)| {
                    (report == ScoutReport::Encouraging && matches!(id, "Joshua" | "Caleb"))
                        .then_some(id)
                }));
        }
        34 => {
            w.numbers.wandering_years_declared = w.numbers.scout_trip_days;
        }
        37 => {
            let slain = w
                .numbers
                .scout_reports
                .iter()
                .filter_map(|(&id, &report)| (report == ScoutReport::Discouraging).then_some(id))
                .collect::<Vec<_>>();
            for id in slain {
                w.die(id);
            }
        }
        45 => {
            w.numbers.unauthorized_ascent_failed = w.numbers.wandering_years_declared.is_some();
        }
        _ => {}
    });
}
