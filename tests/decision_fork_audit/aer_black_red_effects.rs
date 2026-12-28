//! Recover the exact captured rules name in an owned private library search.
use super::*;

#[test]
fn aer_exact_name_replays_a_private_library_search_and_public_reveal() {
    const SALVAGE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::Object {
                zone: TargetZone::Graveyard,
                kinds: 0,
                relation: 0,
                other: false,
                nonland: true,
                tapped: false,
                min_mana: 0,
                max_mana: u32::MAX,
            })),
            &[Instruction::ExileGraveTargetAndSearchOwnLibraryForSameName],
        ),
        ..CardRules::EMPTY
    };
    let mut audit = Audit::default();
    let mut trial = Deal::new(&["Shock", "Divination"])
        .top(&["Shock", "Forest", "Shock"])
        .rules("Divination", &SALVAGE)
        .start(&mut audit);
    let target = trial.id("Shock");
    trial.cast("Shock", Some(Target::Player(P1)));
    trial.pass();
    assert_eq!(trial.game().object_view(target).zone, Zone::Graveyard);
    trial.cast("Divination", Some(Target::Card(target)));
    trial.pass();
    assert_eq!(trial.kind(), K::EffectSearch);
    assert_eq!(trial.game().object_view(target).zone, Zone::Exile);
    assert!(trial.game().observe(P1).search_choice.is_none());
    let card = trial
        .game()
        .legal_actions()
        .into_iter()
        .find_map(|action| match action {
            Action::ChooseSearch { card } => Some(card),
            _ => None,
        })
        .unwrap();
    assert_eq!(trial.game().object_view(card).card, named("Shock"));
    trial.act(Action::ChooseSearch { card });
    assert!(trial.game().observe(P1).zone_reveals.is_empty());
    trial.act(Action::FinishSearch);
    assert_eq!(trial.game().object_view(card).zone, Zone::Hand);
    assert!(
        trial
            .game()
            .observe(P1)
            .known_hand
            .contains(&trial.game().object_ref(card))
    );
    drop(trial);
    audit.check(&[K::EffectSearch]);
}
