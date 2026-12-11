use super::trace_verses;
use crate::wilderness::MidianInventory;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch31.txt"), t, |verse| match verse {
        5 => {
            w.numbers.midian_campaign_contingent = w
                .numbers
                .moab_enrollment
                .as_ref()
                .map(|c| 1000 * c.enrolled_by_tribe.len() as u32);
        }
        8 => {
            w.move_to("Balaam", "Midian");
            w.die("Balaam");
            if w.person("Zur (Midianite)").is_some() {
                w.die("Zur (Midianite)");
            }
        }
        35 => {
            w.numbers.midian_inventory = Some(MidianInventory {
                sheep: 675000,
                cattle: 72000,
                donkeys: 61000,
                captives: 32000,
            });
        }
        41 => {
            if w.leviticus.high_priest_in_service == Some("Eleazar") {
                w.numbers.midian_priest_share = w
                    .numbers
                    .midian_inventory
                    .and_then(|i| i.exact_share(2)?.exact_share(500));
            }
        }
        47 => {
            if w.numbers.levites_serving {
                w.numbers.midian_levite_share = w
                    .numbers
                    .midian_inventory
                    .and_then(|i| i.exact_share(2)?.exact_share(50));
            }
        }
        54 => {
            w.numbers.midian_memorial_gold_shekels = Some(16750);
        }
        _ => {}
    });
}
