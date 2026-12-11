use super::trace_verses;
use crate::levitical::{CalendarRule, JubileeRule};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch25.txt"), t, |verse| match verse {
        9 => {
            if let Some(rule) = w.leviticus.atonement {
                w.leviticus.jubilee_proclamation = Some(CalendarRule::Date {
                    month: rule.month,
                    day: rule.day,
                });
            }
        }
        10 => {
            // The earlier fallow cycle now feeds the Jubilee rule; no land changes hands in this chapter.
            if let Some(land_sabbath_years) = w.exodus.fallow_every_years {
                let cycles = 7;
                if let Some(jubilee_year) = land_sabbath_years
                    .checked_mul(cycles)
                    .and_then(|n| n.checked_add(1))
                {
                    w.leviticus.jubilee = Some(JubileeRule {
                        land_sabbath_years,
                        cycles,
                        jubilee_year,
                    });
                }
            }
        }
        _ => {}
    });
}
