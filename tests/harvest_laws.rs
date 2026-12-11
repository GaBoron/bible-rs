use bible_rs::{
    chapter,
    harvest::{Beneficiary, FruitUse, HarvestLaw, Remnant},
    ruth_state::HarvestSeason,
};
use std::num::NonZeroU16;

#[test]
fn planting_years_and_crop_remnants_are_decidable_after_the_law_is_given() {
    let year = |n| NonZeroU16::new(n).unwrap();
    let before = chapter("Leviticus", 18).unwrap().execute().world;
    assert_eq!(before.harvest.orchard_fruit(year(4)), None);
    let lev = chapter("Leviticus", 19).unwrap().execute().world;
    for n in 1..=3 {
        assert_eq!(
            lev.harvest.orchard_fruit(year(n)),
            Some(FruitUse::Forbidden)
        );
    }
    assert_eq!(
        lev.harvest.orchard_fruit(year(4)),
        Some(FruitUse::HolyForPraise)
    );
    assert_eq!(
        lev.harvest.orchard_fruit(year(5)),
        Some(FruitUse::MayBeEaten)
    );
    assert_eq!(lev.harvest.reserves(Remnant::ForgottenSheaf).count(), 0);
    let deut = chapter("Deuteronomy", 24).unwrap().execute().world;
    assert_eq!(
        deut.harvest
            .reserves(Remnant::ForgottenSheaf)
            .collect::<Vec<_>>(),
        [(
            HarvestLaw::ForgottenSheaf,
            &[
                Beneficiary::Foreigner,
                Beneficiary::Fatherless,
                Beneficiary::Widow
            ][..]
        )]
    );
    assert_eq!(deut.harvest.reserves(Remnant::VineyardGleanings).count(), 2);
    assert_eq!(deut.harvest.reserves(Remnant::FallenGrapes).count(), 1);
    assert_eq!(deut.ruth.first_gleaning_about_ephah, None);
}

#[test]
fn ruth_keeps_the_law_and_boazs_extra_permission_distinct() {
    let before = chapter("Ruth", 1).unwrap().execute().world;
    assert_eq!(before.ruth.gleaning_fieldholder, None);
    let world = chapter("Ruth", 2).unwrap().execute().world;
    assert!(
        world
            .harvest
            .reserves(Remnant::LooseGrain)
            .any(|(_, group)| group.contains(&Beneficiary::Foreigner))
    );
    assert_eq!(world.ruth.gleaning_fieldholder, Some("Boaz"));
    assert!(world.ruth.gleaning_among_sheaves_allowed);
    assert!(world.ruth.grain_from_bundles_ordered);
    assert_eq!(world.ruth.first_gleaning_about_ephah, Some(1));
    assert_eq!(
        world.ruth.harvests_gleaned_through,
        [HarvestSeason::Barley, HarvestSeason::Wheat]
    );
}

#[test]
fn atonement_prescription_and_reported_obedience_are_both_retained() {
    let prior = chapter("Leviticus", 15).unwrap().execute().world;
    assert!(!prior.leviticus.atonement_command_carried_out_reported);
    let atonement = chapter("Leviticus", 16).unwrap().execute();
    assert!(
        atonement
            .world
            .leviticus
            .atonement_command_carried_out_reported
    );
    assert_eq!(atonement.world.leviticus.atonement.unwrap().day, 10);
    assert!(
        atonement
            .trace
            .entries()
            .last()
            .unwrap()
            .line
            .ends_with("It was done as the LORD commanded Moses.")
    );
}
