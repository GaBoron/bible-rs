use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    let owner = w
        .joseph_under_authority_of
        .expect("Joseph's sale at the end of Genesis 37");
    t.note(1,format!("Joseph arrives in Egypt in the authority of {owner}, who bought him from the merchants."));
    t.note(
        2,
        "The LORD is with Joseph, and he prospers in his master's household.",
    );
    t.note(
        3,
        "The master sees that Joseph prospers with the LORD's help.",
    );
    w.joseph_oversees = Some("Potiphar’s household");
    t.note(
        4,
        "Joseph finds favor; Potiphar puts him in charge of the house and possessions.",
    );
    t.note(
        5,
        "The household and fields are blessed for Joseph's sake from that time.",
    );
    t.note(
        6,
        "Potiphar leaves everything except his own meals in Joseph's keeping. Joseph is handsome.",
    );
    const WIFE: &str = "Potiphar’s wife";
    w.born(WIFE, WIFE, &[]);
    w.marry(owner, WIFE);
    w.possessions("Joseph", &["Joseph’s garment in Egypt"]);
    t.note(7, "Potiphar's wife asks Joseph to sleep with her.");
    t.note(
        8,
        "He refuses, saying that his master has entrusted the household to him.",
    );
    t.note(
        9,
        "He says her marriage puts this outside his authority and he will not sin against God.",
    );
    t.note(10, "He refuses day after day and will not be with her.");
    t.note(
        11,
        "One day Joseph enters for his work when no male household servants are inside.",
    );
    if w.person_mut("Joseph")
        .assets
        .remove("Joseph’s garment in Egypt")
    {
        w.possessions(WIFE, &["Joseph’s garment in Egypt"]);
    }
    w.move_to("Joseph", "Outside Potiphar’s house");
    t.note(
        12,
        "She seizes his garment and demands he lie with her. He leaves it in her hand and flees.",
    );
    t.note(13, "She sees he has escaped without the garment.");
    t.note(
        14,
        "She falsely tells the household servants that he approached her and that she cried out.",
    );
    t.note(
        15,
        "She says he fled at the sound of her voice and left his garment behind.",
    );
    t.note(16, "She keeps the garment until her husband comes home.");
    t.note(17, "She repeats her accusation to Potiphar.");
    t.note(
        18,
        "She says her cry drove him outside, leaving the garment.",
    );
    t.note(19, "Her account angers Potiphar.");
    w.captives.insert("Joseph");
    w.move_to("Joseph", "Royal prison");
    w.joseph_oversees = None;
    t.note(
        20,
        "Potiphar has Joseph put in confinement with the king's prisoners.",
    );
    t.note(
        21,
        "The LORD stays with Joseph and grants him favor in the keeper's sight.",
    );
    w.joseph_oversees = Some("Royal prisoners");
    t.note(
        22,
        "The keeper entrusts the people in prison and their work to Joseph.",
    );
    t.note(
        23,
        "The keeper does not check his charge, for the LORD prospers Joseph's work.",
    );
}
