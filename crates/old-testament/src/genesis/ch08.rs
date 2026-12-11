use crate::{ArkStage, Structure, Trace, World};

use bible_core::flood::{DoveFinding, DoveFlight, FloodDate};

pub fn run(world: &mut World, t: &mut Trace) {
    assert_eq!(world.ark.stage, ArkStage::Afloat);
    t.note(1, "God remembers Noah and the animals aboard; a wind passes over the earth and the water subsides.");
    t.note(
        2,
        "The fountains and sky windows close, and the rain is restrained.",
    );
    let flood_days = world.ark.flood_days.expect("Genesis 7 flood duration");
    t.note(
        3,
        format!("The waters continue to recede; the account marks {flood_days} days."),
    );
    world.ark.stage = ArkStage::Resting;
    world.ark.place = Some("Ararat");
    world.ark.flood.came_to_rest = Some(FloodDate::new(600, 7, 17));
    t.note(
        4,
        "On month 7, day 17, the ark rests on the mountains of Ararat.",
    );
    world.ark.flood.mountain_tops_seen = Some(FloodDate::new(600, 10, 1));
    t.note(5, "By month 10, day 1, the mountain tops are visible.");
    t.note(
        6,
        format!("After a period of forty days Noah opens the window he made in the ark."),
    );
    t.note(
        7,
        "Noah sends a raven, which goes back and forth until the water dries up.",
    );
    // 8:8–12: a fresh leaf is evidence of receding water, not permission to disembark.

    t.note(
        8,
        "Noah sends a dove to test whether the ground has emerged from the water.",
    );
    world.ark.flood.dove_flights.push(DoveFlight {
        days_since_first: 0, finding: DoveFinding::NoRestingPlace,
    });
    t.note(
        9,
        "With nowhere to rest, the dove returns and Noah takes her back into the ark.",
    );
    t.note(
        10,
        format!(
            "Noah waits {} days from the first dove flight and sends her out again.",
            7
        ),
    );
    world.ark.flood.dove_flights.push(DoveFlight {
        days_since_first: 7, finding: DoveFinding::FreshOliveLeaf,
    });
    world.ark.receding_observed = world.ark.flood.first_evidence_of_recession().is_some();
    t.note(
        11,
        "At evening the dove brings a fresh olive leaf; Noah knows the waters have receded.",
    );
    let elapsed = world.ark.flood.dove_flights.last().map_or(0, |flight| flight.days_since_first) + 7;
    world.ark.flood.dove_flights.push(DoveFlight {
        days_since_first: elapsed, finding: DoveFinding::DidNotReturn,
    });
    t.note(
        12,
        format!("The third release is {elapsed} days after the first; the dove does not return."),
    );
    world.age("Noah", "dry ground", 601);
    world.ark.flood.surface_seen_dry = Some(FloodDate::new(601, 1, 1));
    t.note(
        13,
        "In year 601, month 1, day 1, Noah lifts the cover and sees that the surface has dried.",
    );
    world.ark.flood.earth_reported_dry = Some(FloodDate::new(601, 2, 27));
    t.note(14, "By month 2, day 27, the earth is dry.");
    t.note(15, "God speaks to Noah.");
    t.note(
        16,
        "Noah, his wife, his sons, and their wives are told to leave the ark.",
    );
    t.note(
        17,
        "Bring out the birds, livestock, and moving things so they can multiply on the earth.",
    );
    assert_eq!(world.ark.stage, ArkStage::Resting);
    let survivors: Vec<_> = world.ark.passengers.iter().copied().collect();
    let landing = world.ark.place.unwrap();
    world.relocate(&survivors, landing);
    world.ark.stage = ArkStage::Emptied;
    t.note(18, "Noah and his household leave.");
    t.note(
        19,
        "The animals, creeping things, and birds go out by families.",
    );
    world.build(world.ark.place.unwrap(), "Noah’s altar", Structure::Altar);
    t.note(
        20,
        "Noah builds an altar and offers representatives of the clean animals and birds.",
    );
    t.note(21, "The LORD receives the aroma and resolves not to repeat this destruction or curse the ground because of humanity.");
    t.note(22, "While earth remains, sowing and harvest, cold and heat, summer and winter, day and night will not cease.");
}
