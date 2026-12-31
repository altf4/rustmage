use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const DELAY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::DelayNextInstantSorceryFromOwnHand { ability: 0 }],
    ),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::DelayedInstantSorceryCastFromOwnHand,
        &[Instruction::GrantCastRebound],
    )],
    ..CardRules::EMPTY
};

#[test]
fn rebound_waits_for_the_first_actual_instant_or_sorcery_cast_from_own_hand() {
    let source = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(source, &DELAY)]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let grant = spawn(&mut game, player, source, Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    assert_eq!(game.delayed_spell_copy_view().len(), 1);

    put(&mut game, player, "Island", Zone::Library);
    let flashback = put(&mut game, player, "Think Twice", Zone::Graveyard);
    act(&mut game, Action::AnnounceFlashback { card: flashback });
    pay(&mut game);
    let opposing = put(&mut game, opponent, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, opposing, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(game.delayed_spell_copy_view().len(), 1);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);

    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.delayed_spell_copy_view().len(), 1);

    let first = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, first, Some(Target::Player(opponent)));
    assert!(game.delayed_spell_copy_view().is_empty());
    let trigger = game.state.stack.last().unwrap();
    assert_eq!(trigger.kind, StackKind::TriggeredAbility { ability: 0 });
    let target = Target::Stack(trigger.id);

    let mut countered = game.clone();
    let counter = put(&mut countered, opponent, "Disallow", Zone::Hand);
    act(&mut countered, Action::Pass);
    cast(&mut countered, counter, Some(target));
    settle(&mut countered);
    assert_eq!(countered.object_view(first).zone, Zone::Graveyard);
    assert!(countered.delayed_spell_copy_view().is_empty());

    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    let later = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, later, Some(Target::Player(opponent)));
    settle(&mut game);
    assert_eq!(game.object_view(later).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 16);
}

#[test]
fn unused_same_turn_rebound_trigger_expires_during_cleanup() {
    let source = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(source, &DELAY)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let grant = spawn(&mut game, player, source, Zone::Hand);
    cast(&mut game, grant, None);
    settle(&mut game);
    assert_eq!(game.delayed_spell_copy_view().len(), 1);
    put(&mut game, player.other(), "Island", Zone::Library);
    game.state.step = Step::End;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.active, player.other());
    assert!(game.delayed_spell_copy_view().is_empty());
}
