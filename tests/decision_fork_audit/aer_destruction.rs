//! A replacement-library entry suspends with the participating shuffle still owed.
use super::*;

#[test]
fn aer_entry_copy_replays_the_revealed_entrant_and_the_later_shuffle() {
    const REPLACE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
            &[
                Instruction::DestroyTargetsRememberActualControllers,
                Instruction::ReplaceRememberedDestructionsFromLibraries(1 | 16),
            ],
        ),
        ..CardRules::EMPTY
    };

    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Grizzly Bears", "Hill Giant", "Murder"])
        .top(&["Island", "Mirror Image", "Forest"])
        .rules("Murder", &REPLACE)
        .start(&mut audit);
    trial.resolve("Grizzly Bears");
    trial.resolve("Hill Giant");
    trial.cast("Murder", Some(trial.target("Grizzly Bears")));
    let before = trial.game().state.rng;
    trial.pass();
    assert_eq!(trial.kind(), K::EntryCopy);
    assert_eq!(trial.game().state.rng, before);
    let copy = trial.id("Mirror Image");
    let donor = trial.id("Hill Giant");
    assert_eq!(trial.game().object_view(copy).zone, Zone::Exile);
    let object = Some(trial.game().object_ref(donor));
    trial.act(Action::ChooseEntryCopy { object });
    let shown = trial.game().object_view(copy);
    assert_eq!(shown.zone, Zone::Battlefield);
    assert_eq!(shown.card, named("Hill Giant"));
    assert_ne!(trial.game().state.rng, before);
    drop(trial);
    audit.check(&[K::EntryCopy]);
}

#[test]
fn aer_grouped_sacrifice_replays_the_first_pick_before_a_shared_move() {
    const GROUPS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::ChooseObjects {
                kind: EffectChoiceKind::SacrificeArtifactAndNonartifactCreatures,
                players: PlayerSet::Controller,
                filter: SacrificeFilter {
                    keywords: Keywords::NONE,
                    source_only: false,
                    kinds: 1,
                    nonland: false,
                    other: false,
                    tokens: None,
                    artifact_enchantment_or_token: false,
                    subtype: None,
                },
                amount: 2,
                optional_skip: None,
            }],
        ),
        ..CardRules::EMPTY
    };

    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Gingerbrute", "Grizzly Bears", "Murder"])
        .rules("Murder", &GROUPS)
        .start(&mut audit);
    trial.resolve("Gingerbrute");
    trial.resolve("Grizzly Bears");
    let artifact = trial.id("Gingerbrute");
    let plain = trial.id("Grizzly Bears");
    trial.resolve("Murder");
    assert_eq!(trial.kind(), K::EffectChoice);
    let object = trial.game().object_ref(artifact);
    trial.act(Action::Sacrifice { object });
    assert!(trial.game().on_battlefield(artifact));
    let object = trial.game().object_ref(plain);
    trial.act(Action::Sacrifice { object });
    assert_eq!(trial.game().object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(trial.game().object_view(plain).zone, Zone::Graveyard);
    drop(trial);
    audit.check(&[K::EffectChoice]);
}
