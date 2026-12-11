use super::ch06::NOAH_SONS;
use crate::{ArkStage, Structure, Trace, World};

fn permitted_food(moving_life: bool, blood_present: bool) -> bool {
    moving_life && !blood_present
}

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.ark.stage, ArkStage::Emptied);
    t.note(
        1,
        "God blesses Noah and his sons to multiply and fill the earth.",
    );
    t.note(2, "Land creatures, birds, creeping things, and fish are delivered into their hand and will fear them.");
    t.note(
        3,
        "Every moving living thing is now given for food, as green plants were before.",
    );
    assert!(permitted_food(true, false) && !permitted_food(true, true));
    t.note(
        4,
        "The permission has an exception: do not eat flesh with its life, its blood, still in it.",
    );
    t.note(
        5,
        "God requires an accounting for a human life from animal and human alike.",
    );
    t.note(
        6,
        "Human bloodshed is answered with bloodshed, for humanity bears God's image.",
    );
    t.note(
        7,
        "Noah's family is again charged to be fruitful and multiply.",
    );
    t.note(8, "God addresses Noah and his sons.");
    assert!(world.covenants.noah_promised);
    world.covenants.noah_established = true;
    t.note(
        9,
        "God establishes a covenant with Noah's family and their descendants.",
    );
    world.covenants.noah_includes_creatures = true;
    t.note(10, "Every creature that came out of the ark is also included, from birds and livestock to wild animals.");
    world.covenants.no_world_destroying_flood = true;
    t.note(
        11,
        "The waters will never again cut off all flesh in a flood that destroys the earth.",
    );
    t.note(
        12,
        "The sign stands for God's covenant with every creature across generations.",
    );
    world.covenants.noah_sign = Some("bow in the cloud");
    t.note(
        13,
        format!(
            "God sets the {} as the sign between himself and the earth.",
            world.covenants.noah_sign.unwrap()
        ),
    );
    t.note(14, "The bow will appear when clouds cover the earth.");
    t.note(15, "God will remember the covenant, and the waters will not again become a flood to destroy all flesh.");
    t.note(
        16,
        "The bow recalls God's everlasting covenant with every living creature.",
    );
    t.note(
        17,
        "God identifies it to Noah as the sign of the covenant with all flesh.",
    );
    let [shem, ham, japheth] = NOAH_SONS;
    world.parentage(ham, "Canaan", "Canaan");
    t.note(
        18,
        format!("{shem}, {ham}, and {japheth} leave the ark; {ham} is Canaan's father."),
    );
    t.note(19, "From these three sons the earth is populated.");
    world.build("Noah’s settlement", "Noah’s vineyard", Structure::Vineyard);
    t.note(20, "Noah becomes a farmer and plants a vineyard.");
    t.note(
        21,
        "Noah drinks the wine, gets drunk, and lies uncovered in his tent.",
    );
    t.note(
        22,
        "Ham sees his father uncovered and tells his brothers outside.",
    );
    t.note(
        23,
        "Shem and Japheth carry in a garment backward to cover Noah without looking.",
    );
    t.note(24, "Noah wakes and learns what his youngest son did.");
    // 9:25–27 is Noah's reported speech; Canaan, not Ham, is named in the curse.
    t.note(
        25,
        "Noah curses Canaan, saying he will be a servant of servants to his brothers.",
    );
    t.note(
        26,
        "Noah blesses the LORD, Shem's God, and says Canaan is to be Shem's servant.",
    );
    t.note(27, "Noah asks God to enlarge Japheth, let him dwell in Shem's tents, and make Canaan his servant.");
    let age_at_flood = world.person("Noah").unwrap().ages["flood"];
    let after = 350;
    t.note(28, format!("Noah lives {after} years after the flood."));
    // A closing lifespan notice does not kill Noah retroactively in subsequent genealogies.
    world.person_mut("Noah").lifespan = Some(age_at_flood + after);
    t.note(
        29,
        format!(
            "Noah lives {} years in all, then dies.",
            age_at_flood + after
        ),
    );
}
