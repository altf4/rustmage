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
