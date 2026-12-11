use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    super::trace_verses(VERSES, t, |verse| match verse {
        1 => {
            // Moses goes up; the camp itself stays on the plains.
            w.move_to("Moses", bible_core::deuteronomic::NEBO);
            w.deuteronomy.moses_saw_promised_land = true;
        }
        5 => w.die("Moses"),
        6 => {
            w.places.insert(bible_core::deuteronomic::MOAB_VALLEY);
            w.deuteronomy.moses_burial_region = Some(bible_core::deuteronomic::MOAB_VALLEY);
        }
        7 => {
            w.age("Moses", "death", 120);
            w.person_mut("Moses").lifespan = Some(120);
        }
        8 => w.deuteronomy.mourning_days_for_moses = Some(30),
        9 => {
            // Recognition follows the existing appointment and the actual vacancy.
            if w.person("Moses")
                .is_some_and(|p| p.life == crate::Life::Dead)
            {
                w.deuteronomy.recognized_leader = w.deuteronomy.tent_commission;
            }
        }
        _ => {}
    });
}

// Public-domain World English Bible (engwebp), in source verse order.
const VERSES: &[&str] = &[
    "Moses went up from the plains of Moab to Mount Nebo, to the top of Pisgah, that is opposite Jericho. The LORD showed him all the land of Gilead to Dan,",
    "and all Naphtali, and the land of Ephraim and Manasseh, and all the land of Judah, to the Western Sea,",
    "and the south, and the Plain of the valley of Jericho the city of palm trees, to Zoar.",
    "The LORD said to him, “This is the land which I swore to Abraham, to Isaac, and to Jacob, saying, ‘I will give it to your offspring.’ I have caused you to see it with your eyes, but you shall not go over there.”",
    "So Moses the servant of the LORD died there in the land of Moab, according to the LORD’s word.",
    "He buried him in the valley in the land of Moab opposite Beth Peor, but no man knows where his tomb is to this day.",
    "Moses was one hundred twenty years old when he died. His eye was not dim, nor his strength gone.",
    "The children of Israel wept for Moses in the plains of Moab thirty days, until the days of weeping in the mourning for Moses were ended.",
    "Joshua the son of Nun was full of the spirit of wisdom, for Moses had laid his hands on him. The children of Israel listened to him, and did as the LORD commanded Moses.",
    "Since then, there has not arisen a prophet in Israel like Moses, whom the LORD knew face to face,",
    "in all the signs and the wonders which the LORD sent him to do in the land of Egypt, to Pharaoh, and to all his servants, and to all his land,",
    "and in all the mighty hand, and in all the awesome deeds, which Moses did in the sight of all Israel.",
];
