use super::trace_verses;
use crate::levitical::{BreadRule, Verdict};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch24.txt"), t, |verse| match verse {
        3 => {
            if w.exodus.sanctuary_lamps_lit && w.leviticus.high_priest_in_service == Some("Aaron") {
                w.leviticus.evening_to_morning_lamp_caretaker = w.leviticus.high_priest_in_service;
            }
        }
        8 => {
            if w.exodus.sanctuary_placements.contains_key("table") {
                w.leviticus.bread = Some(BreadRule {
                    rows: 2,
                    loaves_per_row: 6,
                    ephah_tenths_per_loaf: 2,
                    renew_on_sabbath: true,
                });
            }
        }
        11 => {
            const SON: &str = "Shelomith's son";
            w.record("Dibri", "Dibri");
            w.born("Shelomith", "Shelomith", &["Dibri"]);
            w.record(
                "Egyptian father of Shelomith's son",
                "Unnamed Egyptian father",
            );
            w.born(
                SON,
                "Unnamed son of Shelomith",
                &["Shelomith", "Egyptian father of Shelomith's son"],
            );
            w.move_to(SON, "Sinai camp");
            w.leviticus.blasphemy_case_accused = Some(SON);
        }
        12 => {
            if let Some(accused) = w.leviticus.blasphemy_case_accused {
                w.capture(accused);
                w.leviticus.blasphemy_case = Some(Verdict::AwaitingInstruction);
            }
        }
        14 => {
            if w.leviticus.blasphemy_case == Some(Verdict::AwaitingInstruction) {
                w.leviticus.blasphemy_case = Some(Verdict::Ordered);
            }
        }
        22 => {
            w.leviticus.same_judgment_for_resident_and_native = true;
        }
        23 => {
            if w.leviticus.blasphemy_case == Some(Verdict::Ordered)
                && let Some(accused) = w.leviticus.blasphemy_case_accused
            {
                w.free(accused); // Removes him from custody before the narrated sentence.
                w.move_to(accused, "outside Sinai camp");
                w.die(accused);
                w.leviticus.blasphemy_case = Some(Verdict::CarriedOut);
            }
        }
        _ => {}
    });
}
