//! A player's cumulative damage is attributed to the exact permanent that dealt it.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const VESSEL: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SourceDealtDamage,
            targets: TargetPlan::NONE,
            program: &[Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::PlusOne,
                amount: 1,
            }],
        },
        TriggeredAbility {
            condition: TriggerCondition::PlayerDamaged {
                subject: DamageSubject::SourceWithTurnDamageToPlayerAtLeast(10),
                combat_only: false,
                opponent_only: false,
                one_or_more: false,
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::LoseGame(PlayerSet::DamagedPlayer)],
        },
    ],
    ..CardRules::EMPTY
};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn double_strike_grows_between_hits_and_the_threshold_trigger_survives_the_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VESSEL)]);
    for player in [Player::P0, Player::P1] {
        let other = player.other();
        let mut game = scenario(player);
        let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let exact = game.object_ref(source);
        game.add_counter(source, CounterKind::PlusOne, 2);
        game.grant_keyword_effects(&[source], exact, Keywords::DOUBLE_STRIKE);
        game.begin_step(Step::BeginCombat);
        passes(&mut game);
        act(&mut game, Action::Attack { card: source });
        act(&mut game, Action::FinishAttackers);
        passes(&mut game);
        act(&mut game, Action::FinishBlockers);
        passes(&mut game);
        assert_eq!(game.state.step, Step::FirstStrikeDamage);
        assert_eq!(game.state.players[other.index()].life, 15);
        settle(&mut game);
        assert_eq!(game.counter_count(source, CounterKind::PlusOne), 3);
        passes(&mut game);
        assert_eq!(game.state.step, Step::CombatDamage);
        assert_eq!(game.state.players[other.index()].life, 9);
        assert_eq!(game.damage_to_player_this_turn(exact, other), 11);
        let order = game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
            .unwrap();
        let checkpoint = game.snapshot();
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|a| *a == order)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, order);
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.move_object(source, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
        game.restore(&checkpoint).unwrap();
        assert!(game.outcome().is_none());
        assert_eq!(game.object_ref(source), exact);
    }
}

fn hit(game: &mut Game, source: CardId, target: Target, amount: i128) {
    let event = DamageEvent {
        preventable: true,
        source: game.damage_source(source),
        target,
        amount,
        combat: false,
    };
    game.apply_damage_batch(&[event]);
    game.prepare_triggers();
    settle(game);
}

#[test]
fn noncombat_history_keeps_separate_players_and_incarnations_and_ignores_permanent_damage() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &VESSEL)]);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let a = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let b = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let first = game.object_ref(a);
    hit(&mut game, a, Target::Card(blocker), 1);
    assert_eq!(game.counter_count(a, CounterKind::PlusOne), 1);
    hit(&mut game, a, Target::Player(other), 6);
    hit(&mut game, a, Target::Player(player), 4);
    hit(&mut game, b, Target::Player(other), 4);
    assert_eq!(game.damage_to_player_this_turn(first, other), 6);
    assert_eq!(game.damage_to_player_this_turn(first, player), 4);
    assert_eq!(game.observe(other).player_damage_history.len(), 3);
    game.move_object(a, Zone::Hand);
    game.move_object(a, Zone::Battlefield);
    hit(&mut game, a, Target::Player(other), 4);
    assert_eq!(
        game.damage_to_player_this_turn(game.object_ref(a), other),
        4
    );
    assert!(game.outcome().is_none());
    game.state.step = Step::End;
    passes(&mut game);
    assert!(game.observe(player).player_damage_history.is_empty());
}
