use super::trace_verses;
use crate::wilderness::{ScoutReport, encamp};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch13.txt"), t, |verse| match verse {
        16 => {
            for (tribe, id, parent) in [
                ("Reuben", "Shammua", "Zaccur"),
                ("Simeon", "Shaphat", "Hori"),
                ("Judah", "Caleb", "Jephunneh"),
                ("Issachar", "Igal", "Joseph (father of Igal)"),
                ("Ephraim", "Joshua", "Nun"),
                ("Benjamin", "Palti", "Raphu"),
                ("Zebulun", "Gaddiel", "Sodi"),
                ("Manasseh", "Gaddi", "Susi"),
                ("Dan", "Ammiel", "Gemalli"),
                ("Asher", "Sethur", "Michael"),
                ("Naphtali", "Nahbi", "Vophsi"),
                ("Gad", "Geuel", "Machi"),
            ] {
                w.record(parent, parent);
                w.born(id, id, &[parent]);
                w.numbers.scouts.insert(tribe, id);
            }
            // Exodus already called Hoshea by the later name Joshua. Keep the existing identity.
            w.rename("Joshua", "Joshua");
        }
        23 => {
            w.numbers
                .report_samples
                .extend(["grapes", "pomegranates", "figs"]);
        }
        25 => {
            w.numbers.scout_trip_days = Some(40);
        }
        26 => {
            encamp(w, "Kadesh");
            for id in w.numbers.scouts.values().copied().collect::<Vec<_>>() {
                w.move_to(id, "Kadesh");
            }
        }
        30 => {
            w.numbers
                .scout_reports
                .insert("Caleb", ScoutReport::Encouraging);
        }
        32 => {
            for id in w
                .numbers
                .scouts
                .values()
                .copied()
                .filter(|id| !matches!(*id, "Joshua" | "Caleb"))
            {
                w.numbers
                    .scout_reports
                    .insert(id, ScoutReport::Discouraging);
            }
        }
        _ => {}
    });
}
