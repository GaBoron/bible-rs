use bible_core::abraham::{LotResidence, LotRescue, RescueStage, SalemEncounter};
use crate::world::ABRAHAM;
use crate::{Trace, World};

const INVADERS: [(&str, &str); 4] = [
    ("Amraphel", "Shinar"),
    ("Arioch", "Ellasar"),
    ("Chedorlaomer", "Elam"),
    ("Tidal", "Goiim"),
];
const CITIES: [&str; 5] = ["Sodom", "Gomorrah", "Admah", "Zeboiim", "Bela (Zoar)"];
const ALLIES: [&str; 3] = ["Aner", "Eshcol", "Mamre"];

pub fn run(world: &mut World, t: &mut Trace) {
    let kings = INVADERS
        .iter()
        .map(|(king, land)| format!("{king} of {land}"))
        .collect::<Vec<_>>()
        .join(", ");
    t.note(1, format!("The four allied rulers are {kings}."));
    t.note(2,format!("They war with Bera, Birsha, Shinab, Shemeber, and the king of Bela, rulers respectively of {}.",CITIES.join(", ")));
    t.note(
        3,
        "They gather in the valley of Siddim, also called the Salt Sea.",
    );
    t.note(
        4,
        "The local kings serve Chedorlaomer for twelve years and rebel in the thirteenth.",
    );
    t.note(5,"In the fourteenth year the allied kings overcome the Rephaim at Ashteroth Karnaim, the Zuzim at Ham, and the Emim at Shaveh Kiriathaim.");
    t.note(
        6,
        "They overcome the Horites in Mount Seir as far as El Paran beside the wilderness.",
    );
    t.note(7,"Returning to En Mishpat, or Kadesh, they strike the Amalekite country and the Amorites at Hazazon Tamar.");
    t.note(
        8,
        "The local kings go out against them in the valley of Siddim.",
    );
    t.note(
        9,
        format!("{} kings against {}.", INVADERS.len(), CITIES.len()),
    );
    t.note(10,"Siddim is full of tar pits. Among those who flee, some fall there and others escape to the hills.");
    t.note(
        11,
        "The invaders seize the goods and food of Sodom and Gomorrah.",
    );
    // 14:12–16 changes the fate of a named captive as well as the captured property.
    assert_eq!(world.person("Lot").unwrap().place, Some("Sodom"));
    world.lot_residence = Some(LotResidence::InSodom);
    world.lot_rescue = Some(LotRescue {
        captive: "Lot", rescuing_household: ABRAHAM, stage: RescueStage::Captured,
        trained_household_members: None, neighbors_who_went: &ALLIES,
    });
    world.capture("Lot");
    world.move_to("Lot", "Captivity");
    t.note(
        12,
        "Lot, Abram's nephew who lives in Sodom, is taken with his possessions.",
    );
    assert_eq!(world.person(ABRAHAM).unwrap().place, Some("Mamre"));
    t.note(13,"An escapee brings news to Abram the Hebrew at the oaks of Mamre, whose household allies include Eshcol and Aner.");
    assert!(world.captives.contains("Lot"));
    if let Some(rescue) = &mut world.lot_rescue {
        rescue.stage = RescueStage::NewsReceived;
        rescue.trained_household_members = Some(318);
    }
    t.note(
        14,
        "On hearing this, Abram leads his 318 trained household men in pursuit to Dan.",
    );
    t.note(
        15,
        "Abram defeats the enemy and pursues them toward Hobah beyond Damascus.",
    );
    world.free("Lot");
    if let Some(rescue) = &mut world.lot_rescue {
        rescue.stage = RescueStage::Recovered;
    }
    world.move_to("Lot", "Sodom");
    t.note(
        16,
        "Abram brings back Lot, the other people, and the possessions.",
    );
    t.note(
        17,
        "The king of Sodom meets the returning Abram in Shaveh, the King's Valley.",
    );
    world.record("Melchizedek", "Melchizedek");
    world.places.insert("Salem");
    world.salem_encounter = Some(SalemEncounter {
        host: "Melchizedek", guest: ABRAHAM, host_city: "Salem",
        food_brought: ["bread", "wine"], contribution_denominator: None,
    });
    t.note(
        18,
        "Melchizedek, king of Salem and priest of God Most High, brings bread and wine.",
    );
    t.note(
        19,
        "He blesses Abram by God Most High, possessor of heaven and earth.",
    );
    if let Some(meeting) = &mut world.salem_encounter {
        meeting.contribution_denominator = Some(10);
    }
    t.note(
        20,
        "He blesses God for delivering the enemies into Abram's hand, and Abram gives him a tenth.",
    );
    t.note(
        21,
        "The king of Sodom asks for the people back and offers Abram the goods.",
    );
    t.note(
        22,
        "Abram has sworn to the LORD God Most High, possessor of heaven and earth.",
    );
    t.note(
        23,
        "He refuses even thread or sandal strap, so the king cannot claim to have made him rich.",
    );
    t.note(
        24,
        format!(
            "Abram excepts what the men have eaten and the rightful shares of {}.",
            ALLIES.join(", ")
        ),
    );
    assert!(!world.captives.contains("Lot"));
}
