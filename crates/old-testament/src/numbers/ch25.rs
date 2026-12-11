use super::trace_verses;
use bible_core::wilderness::encamp;
use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    trace_verses(VERSES, t, |verse| match verse {
        1 => {
            encamp(w, "Shittim");
        }
        3 => {
            w.numbers.baal_peor_joined = true;
        }
        9 => {
            w.numbers.recorded_plague_deaths.insert("Baal Peor", 24000);
        }
        13 => {
            w.numbers.phinehas_priesthood_covenant = w
                .person("Phinehas")
                .is_some_and(|p| p.parents.contains("Eleazar"));
        }
        15 => {
            // Names are supplied after the deaths are narrated.
            w.record("Salu", "Salu");
            w.record("Zur (Midianite)", "Zur");
            for (id, parent) in [("Zimri", "Salu"), ("Cozbi", "Zur (Midianite)")] {
                w.born(id, id, &[parent]);
                w.move_to(id, "Shittim");
                w.die(id);
            }
        }
        _ => {}
    });
}

// Source verse order; state transitions remain indexed in run().
const VERSES: &[&str] = &[
    "Israel stayed in Shittim; and the people began to play the prostitute with the daughters of Moab;",
    "for they called the people to the sacrifices of their gods. The people ate and bowed down to their gods.",
    "Israel joined himself to Baal Peor, and the LORD’s anger burned against Israel.",
    "The LORD said to Moses, “Take all the chiefs of the people, and hang them up to the LORD before the sun, that the fierce anger of the LORD may turn away from Israel.”",
    "Moses said to the judges of Israel, “Everyone kill his men who have joined themselves to Baal Peor.”",
    "Behold, one of the children of Israel came and brought to his brothers a Midianite woman in the sight of Moses, and in the sight of all the congregation of the children of Israel, while they were weeping at the door of the Tent of Meeting.",
    "When Phinehas, the son of Eleazar, the son of Aaron the priest, saw it, he rose up from the middle of the congregation, and took a spear in his hand.",
    "He went after the man of Israel into the pavilion, and thrust both of them through, the man of Israel, and the woman through her body. So the plague was stopped among the children of Israel.",
    "Those who died by the plague were twenty-four thousand.",
    "The LORD spoke to Moses, saying,",
    "“Phinehas, the son of Eleazar, the son of Aaron the priest, has turned my wrath away from the children of Israel, in that he was jealous with my jealousy among them, so that I didn’t consume the children of Israel in my jealousy.",
    "Therefore say, ‘Behold, I give to him my covenant of peace.",
    "It shall be to him, and to his offspring after him, the covenant of an everlasting priesthood, because he was jealous for his God, and made atonement for the children of Israel.’”",
    "Now the name of the man of Israel that was slain, who was slain with the Midianite woman, was Zimri, the son of Salu, a prince of a fathers’ house among the Simeonites.",
    "The name of the Midianite woman who was slain was Cozbi, the daughter of Zur. He was head of the people of a fathers’ house in Midian.",
    "The LORD spoke to Moses, saying,",
    "“Harass the Midianites, and strike them;",
    "for they harassed you with their wiles, wherein they have deceived you in the matter of Peor, and in the incident regarding Cozbi, the daughter of the prince of Midian, their sister, who was slain on the day of the plague in the matter of Peor.”",
];
