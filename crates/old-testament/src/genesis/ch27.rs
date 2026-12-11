use crate::{Trace, World};

pub fn run(w: &mut World, t: &mut Trace) {
    t.note(
        1,
        "Now old and unable to see clearly, Isaac calls his elder son Esau.",
    );
    t.note(
        2,
        "Isaac tells him that he does not know the day of his death.",
    );
    t.note(3, "He asks Esau to hunt game for him.");
    t.note(
        4,
        "He will eat the savory food he loves and bless Esau before he dies.",
    );
    w.move_to("Esau", "The field");
    t.note(5, "Rebekah overhears Isaac's request. Esau goes hunting.");
    t.note(
        6,
        "Rebekah tells Jacob what she heard Isaac say to his brother.",
    );
    t.note(
        7,
        "Isaac asked for game and a meal before giving his blessing in the LORD's presence.",
    );
    t.note(8, "Rebekah tells Jacob to do as she directs.");
    t.note(
        9,
        "He is to bring two young goats, which she will prepare to Isaac's taste.",
    );
    t.note(
        10,
        "Jacob is to take the meal in and receive the blessing before Isaac dies.",
    );
    t.note(
        11,
        "Jacob objects that Esau is hairy, while his own skin is smooth.",
    );
    t.note(
        12,
        "If his father touches him and learns of the deception, Jacob fears a curse instead.",
    );
    t.note(
        13,
        "Rebekah takes that risk upon herself and tells him to fetch the goats.",
    );
    t.note(14, "Jacob brings them, and Rebekah cooks the savory food.");
    w.possessions("Jacob", &["Esau’s clothes"]);
    t.note(15, "Rebekah dresses Jacob in Esau's best clothes.");
    w.possessions("Jacob", &["goatskin disguise"]);
    t.note(
        16,
        "She covers Jacob's smooth hands and neck with the skins.",
    );
    w.possessions("Jacob", &["savory meal", "bread"]);
    t.note(17, "She puts the prepared food and bread in his hands.");
    w.move_to("Jacob", "Isaac’s tent");
    t.note(
        18,
        "Jacob enters and calls to his father. Isaac asks which son has come.",
    );
    t.note(
        19,
        "Jacob claims to be Esau, the firstborn, and asks Isaac to eat and bless him.",
    );
    t.note(
        20,
        "Isaac asks why he returned so quickly; Jacob credits the LORD.",
    );
    t.note(21, "Isaac calls him close so he can check by touch.");
    t.note(
        22,
        "The voice sounds like Jacob's, but the hands feel like Esau's.",
    );
    if w.person("Jacob")
        .unwrap()
        .assets
        .contains("goatskin disguise")
    {
        t.note(
            23,
            "The disguise keeps Isaac from recognizing him, so he proceeds with the blessing.",
        );
    } else {
        t.note(
            23,
            "Without the disguise, Isaac has no reason to accept the feel of the hands as Esau's.",
        );
    }
    t.note(
        24,
        "Isaac asks once more whether he is Esau, and Jacob says yes.",
    );
    w.person_mut("Jacob").assets.remove("savory meal");
    w.person_mut("Jacob").assets.remove("bread");
    t.note(25, "Isaac eats the food and drinks the wine Jacob brings.");
    t.note(26, "Isaac asks his son to come near and kiss him.");
    let claimant = w.person("Jacob").unwrap();
    let accepted =
        claimant.assets.contains("Esau’s clothes") && claimant.assets.contains("goatskin disguise");
    if accepted {
        // The recipient is the actual visitor, not the person Isaac thinks he sees.
        w.primary_blessing_recipient = Some("Jacob");
    }
    t.note(27,"Isaac smells the clothes at the kiss, and likens his son's scent to a field the LORD has blessed.");
    t.note(
        28,
        "He asks God to grant heaven's dew, rich soil, grain, and new wine.",
    );
    t.note(29,"Peoples and brothers are to bow to him; curses and blessings will return to those who speak them.");
    w.person_mut("Jacob").assets.remove("Esau’s clothes");
    w.person_mut("Jacob").assets.remove("goatskin disguise");
    w.move_to("Jacob", "Isaac’s camp");
    w.move_to("Esau", "Isaac’s tent");
    t.note(30, "Jacob has just left when Esau returns from hunting.");
    t.note(
        31,
        "Esau cooks and takes his father the game, asking for the blessing.",
    );
    t.note(
        32,
        "Isaac asks who he is. He identifies himself as Esau, the firstborn.",
    );
    t.note(33,"Isaac trembles. Another brought the food first, and he has pronounced a blessing that will stand.");
    t.note(34, "Esau gives a bitter cry and begs to be blessed too.");
    t.note(
        35,
        "Isaac tells him his brother came by deceit and took the blessing.",
    );
    // Genesis 25 gives Jacob the birthright. It didn't assign Genesis 27's blessing.
    let holder = w.isaac_birthright_holder.unwrap();
    let blessed = w
        .primary_blessing_recipient
        .expect("Isaac already blessed his visitor");
    t.note(36,format!("Esau complains that {holder} took his birthright and {blessed} took his blessing, and asks for one still reserved."));
    t.note(37,"Isaac says he has made the recipient lord over his brothers and sustained him with grain and wine.");
    t.note(
        38,
        "Esau asks again whether his father has only one blessing, and weeps.",
    );
    t.note(
        39,
        "Isaac speaks of a dwelling of the earth's richness and the dew above.",
    );
    t.note(
        40,
        "Esau will live by his sword and serve his brother; in time he will shake off the yoke.",
    );
    w.estranged_brothers.insert(("Esau", "Jacob"));
    t.note(
        41,
        "Esau hates Jacob for the blessing and plans to kill him after their father's mourning.",
    );
    t.note(42, "Rebekah hears of Esau's plan and warns Jacob.");
    t.note(43, "She tells him to flee to her brother Laban at Haran.");
    t.note(44, "He is to stay until Esau's fury cools.");
    t.note(
        45,
        "Then she can call him back instead of losing both sons in one day.",
    );
    t.note(46,"Rebekah tells Isaac she is worn out by Hittite marriages and cannot bear Jacob making another.");
}
