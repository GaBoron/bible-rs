use bible_core::abraham::{EgyptEpisode, EgyptEpisodeStage, EgyptianBenefit};
use crate::world::{ABRAHAM, SARAH};
use crate::{Structure, Trace, World};

pub fn run(world: &mut World, t: &mut Trace) {
    t.note(1, "The LORD calls Abram away from country, kin, and his father's house to a land he will show him.");
    t.note(
        2,
        "God promises a great nation, a blessing, and a great name; Abram is to become a blessing.",
    );
    t.note(3, "God will bless those who bless Abram and curse the one who despises him; all families on earth will be blessed through him.");
    assert_eq!(world.person(ABRAHAM).unwrap().place, Some("Haran"));
    world.age(ABRAHAM, "left Haran", 75);
    t.note(
        4,
        "Abram leaves Haran at seventy-five as the LORD directs, with Lot beside him.",
    );
    t.note(
        5,
        "Abram, Sarai, Lot, their possessions, and their household enter Canaan.",
    );
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Shechem");
    t.note(
        6,
        "They reach the oak of Moreh near Shechem; the Canaanites already inhabit the land.",
    );
    world.build("Shechem", "Abram’s altar", Structure::Altar);
    t.note(
        7,
        "The LORD appears, promising this land to Abram's offspring; Abram builds an altar.",
    );
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Bethel–Ai");
    world.build("Bethel–Ai", "Abram’s altar", Structure::Altar);
    t.note(8, "Abram makes camp east of Bethel with Ai to the east. He builds another altar and calls on the LORD.");
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Negev");
    t.note(9, "Abram travels farther south.");
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Egypt");
    t.note(
        10,
        "Severe famine drives Abram to live as a foreigner in Egypt.",
    );
    t.note(
        11,
        "On approaching Egypt, Abram tells Sarai he knows she is beautiful.",
    );
    t.note(
        12,
        "He fears the Egyptians will kill him as her husband and spare her.",
    );
    t.note(
        13,
        "He asks Sarai to say she is his sister so he will be treated well and survive.",
    );
    t.note(14, "In Egypt her beauty is noticed.");
    world.move_to(SARAH, "Pharaoh’s house");
    let ruler = "Pharaoh (Abram)";
    world.record(ruler, "Pharaoh");
    world.sarai_in_egypt = Some(EgyptEpisode {
        ruler,
        woman: SARAH,
        stage: EgyptEpisodeStage::SaraiTakenIntoPalace,
        ruler_says_he_took_her_as_wife: false,
        palace_affliction_reported: false,
        benefits_to_abram: &[],
    });
    t.note(
        15,
        "Pharaoh's officials praise her to him; she is taken into his house.",
    );
    world.possessions(
        ABRAHAM,
        &["sheep", "cattle", "donkeys", "servants", "camels"],
    );
    if let Some(episode) = &mut world.sarai_in_egypt {
        use EgyptianBenefit::*;
        episode.benefits_to_abram = &[Sheep, Cattle, MaleDonkeys, MaleServants, FemaleServants, FemaleDonkeys, Camels];
    }
    t.note(
        16,
        "For her sake Abram receives livestock, donkeys, servants, and camels.",
    );
    if let Some(episode) = &mut world.sarai_in_egypt {
        episode.palace_affliction_reported = true;
        t.note(17, "The LORD afflicts Pharaoh and his household with plagues because of Sarai, Abram's wife.");
    }
    t.note(
        18,
        "Pharaoh summons Abram and asks why he did not disclose that she was his wife.",
    );
    // 12:19–20 ends the palace episode by reuniting the pair, then expelling them.
    if let Some(episode) = &mut world.sarai_in_egypt {
        episode.ruler_says_he_took_her_as_wife = true;
        episode.stage = EgyptEpisodeStage::PharaohOrdersDeparture;
    }
    world.move_to(SARAH, "Egypt");
    t.note(19, "Pharaoh asks why Abram claimed she was his sister, then tells him to take his wife and leave.");
    world.relocate(&[ABRAHAM, SARAH, "Lot"], "Out of Egypt");
    if let Some(episode) = &mut world.sarai_in_egypt {
        episode.stage = EgyptEpisodeStage::HouseholdEscortedOut;
    }
    t.note(
        20,
        "Pharaoh orders an escort, and the men send Abram away with Sarai and all their possessions.",
    );
}
