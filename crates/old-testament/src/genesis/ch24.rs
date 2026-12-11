use bible_core::abraham::MarriageEmbassy;
use crate::world::SARAH;
use crate::{Life, Trace, World};

const ENVOY: &str = "Abraham’s senior servant";
const HOME_WELL: &str = "Spring outside Nahor’s city";

/// An entrusted journey has its own cargo and observations. The caravan count
/// is known; Abraham's total number of camels is not.
struct Embassy {
    camels: u8,
    watered_camels: u8,
    servant_watered: bool,
    candidate: Option<&'static str>,
}

impl Embassy {
    fn consider(&mut self, world: &World, candidate: &'static str) {
        let rebekah = world.person(candidate).expect("known candidate");
        let from_nahor = rebekah.parents.iter().any(|parent| {
            world
                .person(parent)
                .is_some_and(|p| p.parents.contains("Nahor (younger)"))
        });
        if self.servant_watered && self.watered_camels == self.camels && from_nahor {
            self.candidate = Some(candidate);
        }
    }
}

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Abraham is old, and the LORD has blessed him in every respect.",
    );
    w.born(ENVOY, ENVOY, &[]);
    t.note(
        2,
        "Abraham calls the senior servant who manages his household and asks him to take an oath.",
    );
    t.note(
        3,
        "He swears the servant by the LORD not to choose a Canaanite wife for Isaac.",
    );
    t.note(
        4,
        "The servant must go to Abraham's country and his own relatives to find her.",
    );
    t.note(
        5,
        "The servant asks whether Isaac should go there himself if the woman refuses to follow.",
    );
    t.note(6, "Abraham forbids taking Isaac back.");
    t.note(7,"God brought Abraham out of his father's house, promised this land to his descendants, and will guide the servant.");
    t.note(
        8,
        "If the woman refuses, the servant is released from the oath, but Isaac is not to go back.",
    );
    t.note(9, "The servant swears to these terms.");
    let mut embassy = Embassy {
        camels: 10,
        watered_camels: 0,
        servant_watered: false,
        candidate: None,
    };
    w.move_to(ENVOY, HOME_WELL);
    t.note(10,format!("The servant leaves for Nahor's city in Mesopotamia with {} of Abraham's camels and goods.",embassy.camels));
    t.note(
        11,
        "He stops by the well outside the city at evening, when women come to draw water.",
    );
    t.note(
        12,
        "He asks the LORD to give him success and show kindness to Abraham.",
    );
    t.note(
        13,
        "He waits beside the spring as the women of the city come to draw.",
    );
    t.note(
        14,
        "He asks for a sign: the woman who offers him a drink will also offer to water his camels.",
    );

    // Rebekah enters this scene as the same person first introduced in 22:23.
    w.move_to("Rebekah", HOME_WELL);
    t.note(15,"Before he finishes, Rebekah comes carrying a jar; Bethuel, the son of Milcah and Nahor, is her father.");
    t.note(
        16,
        "Rebekah, an unmarried young woman, goes down to the spring and fills her jar.",
    );
    t.note(
        17,
        "The servant runs to meet her and asks for a little water.",
    );
    embassy.servant_watered = true;
    t.note(18, "She lowers her jar at once and gives him a drink.");
    t.note(
        19,
        "She offers to draw for the camels until they finish drinking.",
    );
    embassy.watered_camels = embassy.camels;
    t.note(
        20,
        "She empties the jar into the trough and returns to the well to water the whole caravan.",
    );
    t.note(21,"The servant watches quietly, waiting to know whether the LORD has made his way successful.");
    t.note(22,"When the camels finish, he takes a half-shekel gold ring and two gold bracelets weighing ten shekels.");
    t.note(
        23,
        "He asks who her father is and whether his household can lodge them.",
    );
    embassy.consider(w, "Rebekah");
    t.note(
        24,
        "She identifies herself as Bethuel's daughter, descended from Nahor and Milcah.",
    );
    t.note(25, "She says the house has room, straw, and feed.");
    t.note(26, "The servant bows and worships the LORD.");
    t.note(
        27,
        "He blesses Abraham's God for leading him to his master's family.",
    );
    w.move_to("Rebekah", "Bethuel’s household");
    t.note(28, "Rebekah runs to tell her mother's household.");
    w.born("Laban", "Laban", &["Bethuel"]);
    t.note(29, "Her brother Laban runs to meet the man at the spring.");
    w.possessions("Rebekah", &["gold ring", "gold bracelets"]);
    t.note(30,"Having seen the ring and bracelets and heard Rebekah, Laban comes to the spring and finds the man with the camels.");
    t.note(
        31,
        "He welcomes the servant and says the house and room for the camels are ready.",
    );
    w.move_to(ENVOY, "Bethuel’s household");
    t.note(32,"The caravan is unloaded at the house; there is feed and water to wash the travelers' feet.");
    t.note(
        33,
        "The servant refuses the meal until he tells his errand. Laban invites him to speak.",
    );

    // 24:34–49 is the servant's account of the same journey and gifts, not a second trip.
    t.note(34, "He identifies himself as Abraham's servant.");
    t.note(35,"He says the LORD has made his master wealthy in flocks, herds, silver, gold, servants, camels, and donkeys.");
    t.note(36,"He reports that Sarah bore Isaac in Abraham's old age and that Abraham has given Isaac all that he has.");
    t.note(37, "He recounts his oath not to choose a Canaanite wife.");
    t.note(
        38,
        "His charge was to choose one from his master's father's house and relatives.",
    );
    t.note(
        39,
        "He recalls asking what he should do if the woman would not come.",
    );
    t.note(
        40,
        "Abraham had said the LORD would send his angel and prosper the journey to his kin.",
    );
    t.note(
        41,
        "He would be released from the oath if the family would not give her.",
    );
    t.note(
        42,
        "He tells them he asked Abraham's God to make his journey succeed at the spring.",
    );
    t.note(
        43,
        "He recounts that he waited to ask the girl drawing water for a drink.",
    );
    t.note(
        44,
        "The response he sought was willingness to water his camels too.",
    );
    t.note(
        45,
        "Before the prayer ended, Rebekah arrived with her jar and drew; he asked to drink.",
    );
    t.note(46, "She gave him a drink and watered all the camels.");
    t.note(
        47,
        "He recounts asking her ancestry and giving her the ring and bracelets.",
    );
    t.note(
        48,
        "He says he worshiped the LORD for leading him to his master's relatives for Isaac.",
    );
    t.note(
        49,
        "He asks the household for a clear answer, so he knows whether to continue or turn aside.",
    );
    let selected = embassy
        .candidate
        .expect("sign and kinship established before the household agrees");
    t.note(
        50,
        "Laban and Bethuel say this comes from the LORD and is not for them to judge good or bad.",
    );
    t.note(
        51,
        "They say Rebekah may go and become his master's son's wife.",
    );
    t.note(52, "The servant bows to the ground before the LORD.");
    w.possessions(selected, &["silver jewels", "gold jewels", "clothing"]);
    t.note(53,"He gives Rebekah silver, gold, and clothing, and gives costly gifts to her brother and mother.");
    t.note(54,"The travelers eat and stay the night. In the morning the servant asks to return to his master.");
    t.note(
        55,
        "Rebekah's brother and mother ask for a delay of some days, at least ten.",
    );
    t.note(
        56,
        "The servant asks them not to delay a journey the LORD has prospered.",
    );
    t.note(57, "They decide to ask Rebekah herself.");
    w.marriage_embassy = Some(MarriageEmbassy {
        envoy: ENVOY, caravan_camels: embassy.camels, watered_camels: embassy.watered_camels,
        selected, personally_consented: true,
    });
    t.note(
        58,
        "Asked whether she will go with the servant, Rebekah says she will.",
    );
    t.note(
        59,
        "They send her and her nurse away with the servant and the other travelers.",
    );
    t.note(
        60,
        "They bless her with many descendants and victory over those who hate them.",
    );
    w.relocate(&[selected, ENVOY], "Road to the Negev");
    t.note(
        61,
        "Rebekah and her women ride the camels and follow the servant.",
    );
    w.move_to("Isaac", "Negev");
    t.note(
        62,
        "Isaac, who lives in the Negev, comes from the direction of Beer Lahai Roi.",
    );
    t.note(
        63,
        "Toward evening Isaac goes out into the field and sees camels approaching.",
    );
    t.note(64, "Rebekah sees Isaac and dismounts.");
    t.note(
        65,
        "The servant identifies Isaac, and Rebekah covers herself with her veil.",
    );
    t.note(66, "The servant tells Isaac what he has done.");
    w.move_to(selected, w.person("Isaac").unwrap().place.unwrap());
    w.marry("Isaac", selected);
    if w.person(SARAH).is_some_and(|p| p.life == Life::Dead) {
        t.note(67,"Isaac brings Rebekah into his mother's tent. They marry, and his love for her comforts him after his mother's death.");
    } else {
        t.note(
            67,
            "Isaac brings Rebekah into his mother's tent. They marry, and he loves her.",
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watering_alone_does_not_apply_the_oath_to_a_non_relative() {
        let mut w = World::default();
        w.born("Visitor", "Visitor", &[]);
        let mut e = Embassy {
            camels: 10,
            watered_camels: 10,
            servant_watered: true,
            candidate: None,
        };
        e.consider(&w, "Visitor");
        assert!(e.candidate.is_none());
    }
}
