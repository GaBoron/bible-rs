use super::trace_verses;
use crate::wilderness::encamp;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch20.txt"), t, |verse| match verse {
        1 => {
            encamp(w, "Kadesh");
            w.move_to("Moses’s sister", "Kadesh");
            w.die("Moses’s sister");
            w.numbers.miriam_buried_at = Some("Kadesh");
        }
        2 => {
            w.exodus.wilderness_water_drinkable = Some(false);
        }
        11 => {
            w.numbers.meribah_water_supplied = true;
            w.exodus.wilderness_water_drinkable = Some(true);
        }
        12 => {
            w.numbers.meribah_leaders_barred.extend(["Moses", "Aaron"]);
        }
        21 => {
            w.numbers.edom_passage_refused = true;
        }
        22 => {
            encamp(w, "Mount Hor");
        }
        27 => {
            w.relocate(&["Moses", "Aaron", "Eleazar"], "Mount Hor");
        }
        28 => {
            if w.leviticus.high_priest_in_service == Some("Aaron")
                && w.leviticus.priests_in_service.contains("Eleazar")
            {
                w.die("Aaron");
                w.leviticus.priests_in_service.remove("Aaron");
                w.leviticus.high_priest_in_service = Some("Eleazar");
                w.numbers.levites_under_priest = Some("Eleazar");
                w.relocate(&["Moses", "Eleazar"], "camp at Mount Hor");
            }
        }
        _ => {}
    });
}
