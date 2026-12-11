use super::trace_verses;
use crate::wilderness::FirstbornRedemption;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch03.txt"), t, |verse| match verse {
        9 => {
            // Ch. 3 recalls Nadab and Abihu; ch. 10 of Leviticus already removed them.
            w.numbers.levites_under_priest = w.leviticus.high_priest_in_service;
        }
        22 => {
            w.numbers
                .levite_house_counts_at_one_month
                .insert("Gershon", 7500);
        }
        28 => {
            w.numbers
                .levite_house_counts_at_one_month
                .insert("Kohath", 8600);
        }
        34 => {
            w.numbers
                .levite_house_counts_at_one_month
                .insert("Merari", 6200);
        }
        47 => {
            // The WEB's reported total (22,000) differs from the clan sum (22,300).
            // The redemption is explicitly based on the reported total, not the clan sum.
            if w.exodus.firstborn_consecration_established {
                if let Some(rate) = w.leviticus.valuation_gerahs_per_shekel {
                    w.numbers.firstborn_substitution = Some(FirstbornRedemption {
                        reported_levites: 22000,
                        firstborn: 22273,
                        gerahs_per_head: 5 * u32::from(rate),
                    });
                }
            }
        }
        51 => {
            if w.numbers.firstborn_substitution.is_some() {
                w.numbers.redemption_delivered_to = w.numbers.levites_under_priest;
            }
        }
        _ => {}
    });
}
