use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

const WARDEN: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    keywords: Keywords::FLASH,
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::InterveningIf {
            guard: StepGuard::SourceEnteredThisTurn(true),
            event: &TriggerCondition::PlayerDamaged {
                subject: DamageSubject::CreatureToController,
                combat_only: true,
                opponent_only: false,
                one_or_more: false,
            },
        },
        &[Instruction::ExileEventPermanentUntilSourceLeaves],
    )],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn the_exile_event_binds_each_exact_combat_dealer_and_returns_cards_to_their_owners() {
    let warden = Card::from_name("Hill Giant").unwrap();
    let _rules = fixture_rules::activate(&[(warden, &WARDEN)]);
    let attacking = Player::P0;
    let defending = attacking.other();
    let mut game = scenario(attacking);
    let source = put(&mut game, defending, "Hill Giant", Zone::Hand);
    let first = put(&mut game, attacking, "Grizzly Bears", Zone::Battlefield);
    let borrowed = put(&mut game, defending, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), attacking);
    game.state.objects[borrowed as usize].summoning_sick = false;
    let untouched = put(&mut game, attacking, "Grizzly Bears", Zone::Battlefield);

    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(&mut game);
    act(&mut game, Action::Attack { card: first });
    act(&mut game, Action::Attack { card: borrowed });
    act(&mut game, Action::FinishAttackers);
    act(&mut game, Action::Pass);
    game.state.players[defending.index()].mana = [8; 6];
    cast(&mut game, source, None);
    settle(&mut game);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(game.state.players[defending.index()].life, 16);
    if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    assert!(
        game.state
            .stack
            .iter()
            .all(|ability| ability.targets.is_empty())
    );

    let checkpoint = game.snapshot();

    let mut absent_source = game.clone();
    absent_source.move_object(source, Zone::Exile);
    settle(&mut absent_source);
    assert!(absent_source.on_battlefield(first) && absent_source.on_battlefield(borrowed));

    let mut replaced_dealer = game.clone();
    let exact = replaced_dealer.object_ref(first);
    replaced_dealer.move_object(first, Zone::Exile);
    replaced_dealer.move_object(first, Zone::Battlefield);
    assert_ne!(exact, replaced_dealer.object_ref(first));
    settle(&mut replaced_dealer);
    assert!(replaced_dealer.on_battlefield(first));
    assert_eq!(replaced_dealer.object_view(borrowed).zone, Zone::Exile);

    let mut indexed = game.clone();
    let actor = game.actor().unwrap();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::Pass)
        .unwrap();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(&mut game, Action::Pass);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&checkpoint).unwrap();
    assert_eq!(indexed.snapshot(), checkpoint);

    settle(&mut game);
    assert!(game.on_battlefield(untouched));
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(borrowed).zone, Zone::Exile);
    game.move_object(source, Zone::Exile);
    assert_eq!(game.object_view(first).controller, attacking);
    assert_eq!(game.object_view(borrowed).controller, defending);
    assert!(game.on_battlefield(first) && game.on_battlefield(borrowed));
}
