use bible_core::abraham::{WaterProvision, WellWitness, WildernessProvision};
use crate::world::{ABRAHAM, SARAH};
use crate::{Heir, Life, Structure, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    // 21:1–5 fulfills the promise carried forward from chapters 17–18.
    let isaac = world.promised_children[SARAH];
    assert!(world.covenants.isaac_birth_promised);
    assert_eq!(world.covenants.abraham_heir, Some(Heir::Named(isaac)));
    assert!(world.person(isaac).is_none());
    t.note(1, "The LORD visits Sarah and does what he promised.");
    world.born(isaac, isaac, &[ABRAHAM, SARAH]);
    world.move_to(isaac, world.person(SARAH).unwrap().place.unwrap());
    t.note(
        2,
        "Sarah conceives and bears Abraham a son at the appointed time.",
    );
    t.note(3, format!("Abraham names Sarah's son {isaac}."));
    let sign_day = world.covenants.abraham_sign_age_days.unwrap();
    world.person_mut(isaac).covenant_sign = true;
    t.note(
        4,
        format!("Abraham gives Isaac the covenant sign at {sign_day} days old as commanded."),
    );
    world.age(ABRAHAM, "Isaac born", 100);
    t.note(
        5,
        format!(
            "Abraham is {} years old when Isaac is born.",
            world.person(ABRAHAM).unwrap().ages["Isaac born"]
        ),
    );
    t.note(
        6,
        "Sarah says God has made her laugh, and those who hear will laugh with her.",
    );
    t.note(
        7,
        "She marvels that she would nurse a child and bear Abraham a son in his old age.",
    );
    t.note(
        8,
        "Isaac grows and is weaned. Abraham holds a great feast that day.",
    );
    let ishmael = world.promised_children["Hagar"];
    assert!(world.person(ishmael).unwrap().parents.contains("Hagar"));
    t.note(9, "Sarah sees Hagar's son by Abraham mocking.");
    t.note(
        10,
        "Sarah demands that Hagar and her son leave rather than inherit with Isaac.",
    );
    t.note(11, "Abraham is grieved on his son's account.");
    assert_eq!(world.covenants.abraham_heir, Some(Heir::Named(isaac)));
    t.note(12,"God tells Abraham not to grieve over Hagar and the boy and to listen to Sarah: the named line will be through Isaac.");
    assert!(world.person(ishmael).unwrap().parents.contains(ABRAHAM));
    t.note(
        13,
        "God also promises to make Hagar's son a nation because he is Abraham's child.",
    );
    world.possessions("Hagar", &["bread", "water in a skin"]);
    world.hagar_wilderness_provision = Some(WildernessProvision {
        parent: "Hagar", child: ishmael, region: "Wilderness of Beersheba",
        water: vec![WaterProvision::TakenOnDeparture],
    });
    world.relocate(&["Hagar", ishmael], "Wilderness of Beersheba");
    t.note(14,"Abraham gives Hagar bread and a skin of water and sends her away with the boy. They wander in the wilderness of Beersheba.");
    assert!(world.person_mut("Hagar").assets.remove("water in a skin"));
    if let Some(provision) = &mut world.hagar_wilderness_provision { provision.water.push(WaterProvision::Spent); }
    t.note(
        15,
        "The water runs out and Hagar places the boy beneath a shrub.",
    );
    t.note(
        16,
        "She sits some distance away so as not to watch him die, and weeps.",
    );
    t.note(
        17,
        "God hears the boy, and his angel calls from heaven, telling Hagar not to fear.",
    );
    t.note(
        18,
        "She is told to lift and hold him; he is to become a great nation.",
    );
    assert!(
        !world
            .person("Hagar")
            .unwrap()
            .assets
            .contains("water in a skin")
    );
    world.possessions("Hagar", &["water in a skin"]);
    if let Some(provision) = &mut world.hagar_wilderness_provision { provision.water.push(WaterProvision::RefilledAndShared); }
    t.note(
        19,
        "God opens her eyes to a well. Hagar refills the skin and gives the boy a drink.",
    );
    assert_eq!(world.person(ishmael).unwrap().life, Life::Alive);
    t.note(
        20,
        "God is with Ishmael as he grows up in the wilderness and becomes an archer.",
    );
    world.move_to(ishmael, "Wilderness of Paran");
    world.born("Ishmael’s wife", "Ishmael’s wife", &[]);
    world.move_to("Ishmael’s wife", "Egypt");
    world.marry(ishmael, "Ishmael’s wife");
    t.note(
        21,
        "Ishmael lives in Paran, and Hagar finds him a wife from Egypt.",
    );

    // Abimelech is the same ruler met in chapter 20; the treaty is a new event.
    assert!(world.gerar_household_healed && world.person("Abimelech").is_some());
    world.born("Phicol", "Phicol", &[]);
    t.note(
        22,
        "Abimelech and his commander Phicol tell Abraham that God is with him in all he does.",
    );
    t.note(23,"They ask him to swear not to deal falsely with Abimelech or his descendants, and to return their kindness.");
    t.note(24, "Abraham agrees to swear.");
    t.note(
        25,
        "Abraham raises the matter of the well taken by Abimelech's servants.",
    );
    t.note(
        26,
        "Abimelech says he was not told and does not know who did it.",
    );
    t.note(
        27,
        "Abraham gives sheep and cattle to Abimelech, and they make a covenant.",
    );
    let witnesses = 7;
    world.beersheba_well_witness = Some(WellWitness {
        claimant: ABRAHAM, counterpart: "Abimelech", place: "Beersheba",
        ewe_lambs_set_apart: witnesses, designated_as_testimony: false,
    });
    t.note(28, format!("Abraham sets apart {witnesses} ewe lambs."));
    t.note(29, "Abimelech asks why they have been set apart.");
    world.build("Beersheba", "Abraham’s well", Structure::Well);
    world.well_claims.insert("Beersheba", ABRAHAM);
    if let Some(pledge) = &mut world.beersheba_well_witness { pledge.designated_as_testimony = true; }
    t.note(
        30,
        format!("Abraham says the {witnesses} ewe lambs will witness that he dug the well."),
    );
    t.note(
        31,
        "The place is called Beersheba because both men swore an oath there.",
    );
    world.agreements.insert((ABRAHAM, "Abimelech", "Beersheba"));
    world.relocate(&["Abimelech", "Phicol"], "Land of the Philistines");
    t.note(32,"They make their covenant at Beersheba, and Abimelech and Phicol return to the Philistine country.");
    world.move_to(ABRAHAM, "Beersheba");
    t.note(
        33,
        "Abraham plants a tamarisk at Beersheba and calls on the LORD, the Everlasting God.",
    );
    t.note(
        34,
        "Abraham spends many days as a foreigner in the land of the Philistines.",
    );
}
