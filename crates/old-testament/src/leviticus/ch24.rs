use super::trace_verses;
use bible_core::levitical::{BreadRule, Verdict};
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(VERSES, t, |verse| match verse {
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

// Source verse order; state transitions remain indexed in run().
const VERSES: &[&str] = &[
    "The LORD spoke to Moses, saying,",
    "“Command the children of Israel, that they bring to you pure olive oil beaten for the light, to cause a lamp to burn continually.",
    "Outside of the veil of the Testimony, in the Tent of Meeting, Aaron shall keep it in order from evening to morning before the LORD continually. It shall be a statute forever throughout your generations.",
    "He shall keep in order the lamps on the pure gold lamp stand before the LORD continually.",
    "“You shall take fine flour, and bake twelve cakes of it: two tenths of an ephah shall be in one cake.",
    "You shall set them in two rows, six on a row, on the pure gold table before the LORD.",
    "You shall put pure frankincense on each row, that it may be to the bread for a memorial, even an offering made by fire to the LORD.",
    "Every Sabbath day he shall set it in order before the LORD continually. It is an everlasting covenant on the behalf of the children of Israel.",
    "It shall be for Aaron and his sons. They shall eat it in a holy place; for it is most holy to him of the offerings of the LORD made by fire by a perpetual statute.”",
    "The son of an Israelite woman, whose father was an Egyptian, went out among the children of Israel; and the son of the Israelite woman and a man of Israel strove together in the camp.",
    "The son of the Israelite woman blasphemed the Name, and cursed; and they brought him to Moses. His mother’s name was Shelomith, the daughter of Dibri, of the tribe of Dan.",
    "They put him in custody until the LORD’s will should be declared to them.",
    "The LORD spoke to Moses, saying,",
    "“Bring him who cursed out of the camp; and let all who heard him lay their hands on his head, and let all the congregation stone him.",
    "You shall speak to the children of Israel, saying, ‘Whoever curses his God shall bear his sin.",
    "He who blasphemes the LORD’s name, he shall surely be put to death. All the congregation shall certainly stone him. The foreigner as well as the native-born shall be put to death when he blasphemes the Name.",
    "“‘He who strikes any man mortally shall surely be put to death.",
    "He who strikes an animal mortally shall make it good, life for life.",
    "If anyone injures his neighbor, it shall be done to him as he has done:",
    "fracture for fracture, eye for eye, tooth for tooth. It shall be done to him as he has injured someone.",
    "He who kills an animal shall make it good; and he who kills a man shall be put to death.",
    "You shall have one kind of law for the foreigner as well as the native-born; for I am the LORD your God.’”",
    "Moses spoke to the children of Israel; and they brought him who had cursed out of the camp, and stoned him with stones. The children of Israel did as the LORD commanded Moses.",
];
