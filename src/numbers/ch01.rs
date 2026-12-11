use super::trace_verses;
use crate::wilderness::{Census, encamp};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch01.txt"), t, |verse| match verse {
        1 => {
            w.numbers.census_date = Some((2, 2, 1));
        }
        46 => {
            w.numbers.sinai_enrollment = Some(Census::new(
                20,
                &[
                    ("Reuben", 46500),
                    ("Simeon", 59300),
                    ("Gad", 45650),
                    ("Judah", 74600),
                    ("Issachar", 54400),
                    ("Zebulun", 57400),
                    ("Ephraim", 40500),
                    ("Manasseh", 32200),
                    ("Benjamin", 35400),
                    ("Dan", 62700),
                    ("Asher", 41500),
                    ("Naphtali", 53400),
                ],
            ));
        }
        54 => {
            if w.exodus.sanctuary_erected {
                encamp(w, "Sinai camp");
            }
        }
        _ => {}
    });
}
