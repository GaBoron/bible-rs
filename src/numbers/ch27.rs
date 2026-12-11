use super::trace_verses;
use crate::wilderness::DAUGHTERS;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(include_str!("ch27.txt"), t, |verse| match verse {
        3 => {
            w.die("Zelophehad");
        }
        7 => {
            w.numbers.zelophehad_heirs = w
                .children_of("Zelophehad")
                .filter(|id| DAUGHTERS.contains(id))
                .collect();
            for id in w.numbers.zelophehad_heirs.clone() {
                w.possessions(id, &["claim to Zelophehad's inheritance"]);
            }
        }
        11 => {
            w.numbers.inheritance_precedence =
                vec!["daughter", "brother", "father’s brother", "nearest kinsman"];
        }
        23 => {
            if w.leviticus.high_priest_in_service == Some("Eleazar")
                && w.person("Joshua")
                    .is_some_and(|p| p.parents.contains("Nun"))
            {
                w.numbers.joshua_commissioned_with_eleazar = true;
            }
        }
        _ => {}
    });
}
