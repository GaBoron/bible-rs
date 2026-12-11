use super::trace_verses;
use crate::levitical::CalendarRule;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch23.txt"), t, |verse| match verse {
        5 => {
            if w.exodus.passover_memorial_established {
                w.leviticus.feasts.insert(
                    "Passover at evening",
                    CalendarRule::Date { month: 1, day: 14 },
                );
            }
        }
        6 => {
            if w.exodus.annual_festivals.contains("Unleavened Bread") {
                w.leviticus
                    .feasts
                    .insert("Unleavened Bread", CalendarRule::Date { month: 1, day: 15 });
            }
        }
        16 => {
            if w.exodus.annual_festivals.contains("Weeks (Harvest)") {
                // The day of the sheaf counts as day one; the fiftieth day starts 49 elapsed days later.
                w.leviticus.feasts.insert(
                    "Weeks (Harvest)",
                    CalendarRule::AfterFirstSheaf { elapsed_days: 49 },
                );
            }
        }
        22 => {
            // Reaffirm the protection from ch. 19 without recording a second harvest.
            w.leviticus.gleaning_for_poor_and_sojourner = true;
        }
        24 => {
            w.leviticus
                .feasts
                .insert("Trumpets", CalendarRule::Date { month: 7, day: 1 });
        }
        27 => {
            if let Some(rule) = w.leviticus.atonement {
                w.leviticus.feasts.insert(
                    "Day of Atonement",
                    CalendarRule::Date {
                        month: rule.month,
                        day: rule.day,
                    },
                );
            }
        }
        34 => {
            if w.exodus.annual_festivals.contains("Ingathering") {
                w.leviticus.feasts.insert(
                    "Booths (Ingathering)",
                    CalendarRule::Date { month: 7, day: 15 },
                );
            }
        }
        _ => {}
    });
}
