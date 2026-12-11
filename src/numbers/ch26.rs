use super::trace_verses;
use crate::wilderness::{Census, DAUGHTERS, MOAB, encamp};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch26.txt"), t, |verse| match verse {
        3 => {
            encamp(w, MOAB);
        }
        33 => {
            for (parent, id) in [
                ("Machir", "Gilead (Manasseh)"),
                ("Gilead (Manasseh)", "Hepher"),
                ("Hepher", "Zelophehad"),
            ] {
                w.parentage(
                    parent,
                    id,
                    match id {
                        "Gilead (Manasseh)" => "Gilead",
                        _ => id,
                    },
                );
            }
            for (&id, name) in DAUGHTERS
                .iter()
                .zip(["Mahlah", "Noah", "Hoglah", "Milcah", "Tirzah"])
            {
                w.born(id, name, &["Zelophehad"]);
            }
        }
        51 => {
            w.numbers.moab_enrollment = Some(Census::new(
                20,
                &[
                    ("Reuben", 43730),
                    ("Simeon", 22200),
                    ("Gad", 40500),
                    ("Judah", 76500),
                    ("Issachar", 64300),
                    ("Zebulun", 60500),
                    ("Manasseh", 52700),
                    ("Ephraim", 32500),
                    ("Benjamin", 45600),
                    ("Dan", 64400),
                    ("Asher", 53400),
                    ("Naphtali", 45400),
                ],
            ));
        }
        55 => {
            w.numbers.inheritance_by_lot = w.numbers.moab_enrollment.is_some();
        }
        62 => {
            w.numbers.moab_levites_count_at_one_month = Some(23000);
        }
        65 => {
            if w.numbers.sinai_enrollment.is_some() {
                w.numbers
                    .census_continuity_attested
                    .clone_from(&w.numbers.entry_exemptions);
            }
        }
        _ => {}
    });
}
