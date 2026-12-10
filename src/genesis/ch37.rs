use crate::{Trace, World};

const TUNIC: &str = "Joseph’s distinctive tunic";
const BLOODIED: &str = "The bloodied tunic of Joseph";

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Jacob lives in Canaan, where his father had been a sojourner.",
    );
    w.age("Joseph", "with brothers’ flocks", 17);
    t.note(2,"At seventeen Joseph tends the flock with the sons of Bilhah and Zilpah and brings his father an unfavorable report.");
    w.possessions("Joseph", &[TUNIC]);
    t.note(
        3,
        "Israel favors Joseph, the son of his old age, and makes him a distinctive tunic.",
    );
    t.note(
        4,
        "His brothers see the favoritism, hate him, and cannot speak peaceably to him.",
    );
    t.note(5, "Joseph tells them a dream, increasing their hatred.");
    t.note(6, "He asks them to listen to what he dreamed.");
    t.note(
        7,
        "In the dream his upright sheaf is surrounded by his brothers' sheaves, which bow to it.",
    );
    t.note(
        8,
        "They ask whether he expects to rule them and hate him more for the dreams and his words.",
    );
    t.note(
        9,
        "In another dream the sun, moon, and eleven stars bow to Joseph.",
    );
    t.note(
        10,
        "His father rebukes him, asking if his parents and brothers will bow before him.",
    );
    t.note(
        11,
        "His brothers envy him, but his father keeps the saying in mind.",
    );
    let herders: Vec<_> = w
        .children_of("Jacob")
        .filter(|id| !matches!(*id, "Joseph" | "Benjamin" | "Dinah"))
        .collect();
    w.relocate(&herders, "Shechem");
    t.note(12, "The brothers take their father's flock to Shechem.");
    t.note(
        13,
        "Israel sends Joseph after them, and Joseph presents himself to go.",
    );
    w.move_to("Joseph", "Shechem");
    t.note(14,"He is sent from the valley of Hebron to check his brothers and the flock and bring back word.");
    t.note(
        15,
        "A man finds Joseph wandering in the field and asks what he seeks.",
    );
    t.note(16, "Joseph asks where his brothers are tending the flock.");
    w.relocate(&herders, "Dothan");
    w.move_to("Joseph", "Dothan");
    t.note(
        17,
        "The man tells him they went to Dothan. Joseph follows and finds them there.",
    );
    t.note(18, "They see him approaching and plot to kill him.");
    t.note(19, "They call him the dreamer.");
    t.note(20,"They propose killing him and falsely blaming a wild animal, to see what becomes of his dreams.");
    t.note(21, "Reuben opposes taking his life.");
    t.note(
        22,
        "Reuben urges them not to shed his blood; he intends to rescue him after the others leave.",
    );
    let stripped_tunic = w.person_mut("Joseph").assets.remove(TUNIC);
    t.note(23, "They strip off Joseph's distinctive tunic.");
    w.move_to("Joseph", "Dry pit near Dothan");
    t.note(24, "They throw him into an empty, dry pit.");
    t.note(
        25,
        "As they eat, they see a caravan from Gilead with spices, balm, and myrrh bound for Egypt.",
    );
    t.note(
        26,
        "Judah asks what they would gain by killing their brother and hiding his blood.",
    );
    t.note(
        27,
        "He proposes selling Joseph rather than killing their own flesh, and the others listen.",
    );
    let price = 20;
    w.joseph_sale_silver = Some(price);
    w.move_to("Joseph", "Route to Egypt");
    t.note(28,format!("The account describes Midianite merchants lifting Joseph out and selling him to Ishmaelites for {price} pieces of silver on the way to Egypt."));
    if w.person("Joseph").unwrap().place != Some("Dry pit near Dothan") {
        t.note(29, "Reuben returns to an empty pit and tears his clothes.");
    } else {
        t.note(29, "Reuben returns to the pit.");
    }
    t.note(
        30,
        "He tells his brothers the boy is gone and asks where he can go.",
    );
    t.note(31, "They dip Joseph's tunic in a goat's blood.");
    if stripped_tunic {
        w.possessions("Jacob", &[BLOODIED]);
    }
    t.note(
        32,
        "They bring it to their father as something they found and ask him to identify it.",
    );
    // A belief formed from evidence can be false without changing life status.
    w.jacob_believes_joseph_dead = w.person("Jacob").unwrap().assets.contains(BLOODIED);
    t.note(
        33,
        "Jacob recognizes the tunic and concludes that an animal killed Joseph.",
    );
    t.note(
        34,
        "He tears his clothes and mourns in sackcloth for many days.",
    );
    t.note(
        35,
        "He refuses consolation and says he will go down to Sheol mourning his son.",
    );
    w.born("Potiphar", "Potiphar", &[]);
    w.move_to("Potiphar", "Egypt");
    w.move_to("Joseph", "Potiphar’s household");
    w.joseph_under_authority_of = Some("Potiphar");
    t.note(36,"In Egypt the Midianites sell Joseph to Potiphar, Pharaoh's officer and captain of the guard.");
}
