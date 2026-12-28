//! Repeated attack callbacks can damage an exact previously targeted object.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CALLBACK: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            loyalty: Some(-2),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 1,
            relation: 1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        })),
        program: &[Instruction::ScheduleAttackTriggerWithTargetThisTurn { ability: 0 }],
        cycling: false,
        exhaust: false,
        sorcery: true,
        once_per_turn: false,
    }],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::DelayedTargetEvent,
        targets: TargetPlan::NONE,
        program: &[Instruction::DamageToEventObject {
            amount: AmountValue::Stat(StatValue::AllAttackingCreatures),
            remember_subtype: None,
        }],
    }],
    ..CardRules::EMPTY
};

const SOURCE: &str = "Chandra, Flameshaper";

fn setup(player: Player, loyalty: u64) -> (Game, CardId, CardId, [CardId; 3]) {
    let mut game = scenario(player);
    let source = put(&mut game, player, SOURCE, Zone::Battlefield);
    let target = put(&mut game, player.other(), "Aegis Turtle", Zone::Battlefield);
    let attackers = std::array::from_fn(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield));
    game.add_counter(source, CounterKind::Loyalty, loyalty);
    (game, source, target, attackers)
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(game: &mut Game, source: CardId, recipient: CardId, your_creature: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(game, target(your_creature));
    act(game, target(recipient));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    assert_eq!(game.state.stack.len(), 1);
}

fn select_attackers(game: &mut Game, player: Player, cards: &[CardId]) {
    game.state.active = player;
    game.state.priority = player;
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    game.state.attack_declared = false;
    game.state.attackers.clear();
    game.state.selected_attackers.clear();
    for &card in cards {
        game.state.objects[card as usize].tapped = false;
        act(game, Action::Attack { card });
    }
}

fn attack(game: &mut Game, player: Player, cards: &[CardId]) {
    select_attackers(game, player, cards);
    act(game, Action::FinishAttackers);
}

#[test]
fn repeated_attacks_use_live_counts_and_the_departed_damage_source() {
    let _rules = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &CALLBACK)]);
    for player in [Player::P0, Player::P1] {
        let (mut game, source, recipient, attackers) = setup(player, 4);
        let reference = game.object_ref(source);
        activate(&mut game, source, recipient, attackers[0]);
        settle(&mut game);
        assert_eq!(game.observe(player).turn_callbacks.unwrap().len(), 1);

        game.grant_keyword_effects(&[source], reference, Keywords::LIFELINK);
        game.move_object(source, Zone::Graveyard);
        attack(&mut game, player, &[]);
        assert!(game.state.stack.is_empty());
        let opposing_attacker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        attack(&mut game, player.other(), &[opposing_attacker]);
        assert!(game.state.stack.is_empty());

        attack(&mut game, player, &attackers[..2]);
        let triggered = game.state.stack.last().unwrap();
        assert!(triggered.targets.is_empty());
        assert_eq!(triggered.source.unwrap().object, reference);
        game.move_object(attackers[1], Zone::Graveyard);
        let recipient_ref = game.object_ref(recipient);
        game.grant_keyword_effects(&[recipient], recipient_ref, Keywords::HEXPROOF);
        settle(&mut game);
        assert_eq!(game.object_view(recipient).damage, 1);
        assert_eq!(game.state.players[player.index()].life, 21);

        attack(&mut game, player, &[attackers[0], attackers[2]]);
        assert_eq!(game.state.stack.len(), 1);
        settle(&mut game);
        assert_eq!(game.object_view(recipient).damage, 3);
        assert_eq!(game.state.players[player.index()].life, 23);

        game.begin_turn();
        attack(&mut game, player, &[attackers[0]]);
        assert!(game.state.stack.is_empty());
    }
}

#[test]
fn the_callback_references_only_the_original_target_incarnation() {
    let _rules = fixture_rules::activate(&[(Card::from_name(SOURCE).unwrap(), &CALLBACK)]);
    let player = Player::P0;
    let (mut game, source, recipient, attackers) = setup(player, 2);
    let original = game.object_ref(recipient);
    let fallback = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    activate(&mut game, source, recipient, attackers[0]);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);

    let mut invalid_activation = game.clone();
    invalid_activation.move_object(recipient, Zone::Exile);
    settle(&mut invalid_activation);
    attack(&mut invalid_activation, player, &attackers[..1]);
    assert!(invalid_activation.state.stack.is_empty());

    settle(&mut game);
    select_attackers(&mut game, player, &attackers[..1]);
    let saved = game.snapshot();
    let revision = game.revision();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == Action::FinishAttackers)
        .unwrap();
    let mut indexed = game.clone();
    act(&mut game, Action::FinishAttackers);
    indexed.apply_index(player, revision, index).unwrap();
    assert_eq!(game.snapshot(), indexed.snapshot());

    indexed.move_object(recipient, Zone::Exile);
    indexed.move_object(recipient, Zone::Battlefield);
    assert_ne!(indexed.object_ref(recipient), original);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(recipient).damage, 0);
    assert_eq!(indexed.object_view(fallback).damage, 0);

    indexed.restore(&saved).unwrap();
    act(&mut indexed, Action::FinishAttackers);
    indexed.record_control(original, player, None);
    settle(&mut indexed);
    assert_eq!(indexed.object_view(recipient).damage, 1);
    assert_eq!(indexed.object_view(fallback).damage, 0);
}
