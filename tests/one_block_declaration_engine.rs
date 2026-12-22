//! Owned delayed triggers from actual block declarations.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const ASSAULT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[
            Instruction::GrowPlayerCreatures {
                players: PlayerSet::Controller,
                power: 2,
                toughness: 2,
            },
            Instruction::ScheduleTurnTrigger {
                event: TurnCallbackEvent::AnyCreatureBlocks,
                ability: 0,
                once: false,
            },
        ],
    ),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddPoison(PlayerSet::EventObjectController, 1)],
    }],
    ..CardRules::EMPTY
};

const BLOCKING_PLAYER: CardRules = CardRules {
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::Reflexive,
        targets: TargetPlan::NONE,
        program: &[Instruction::AddPoison(PlayerSet::EventPlayer, 1)],
    }],
    ..ASSAULT
};

const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: false,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};

fn poison(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(PlayerCounterKind::Poison)
}

fn pass_priority(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn order_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

fn attack_with(game: &mut Game, attackers: &[CardId]) {
    for _ in 0..4 {
        if matches!(game.state.pending, Pending::Attackers) {
            break;
        }
        act(game, Action::Pass);
    }
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_priority(game);
    assert!(matches!(game.state.pending, Pending::Blockers));
}

#[test]
fn original_and_copied_spells_each_trigger_for_both_declared_blockers() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &ASSAULT), (Card::Shock, &COPY)]);
    for player in [Player::P0, Player::P1] {
        let defender = player.other();
        let mut game = scenario(player);
        let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let blocker_a = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
        let blocker_b = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
        let earlier = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, player, "Divination", Zone::Hand);
        let copy = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, source, None);
        cast(&mut game, copy, Some(Target::Spell(source)));
        settle(&mut game);
        assert_eq!(game.object_view(source).zone, Zone::Graveyard);
        assert_eq!(stats(&game, first), (6, 6));

        let callbacks = game.observe(player).turn_callbacks.unwrap();
        assert_eq!(callbacks.len(), 2);
        assert!(callbacks.iter().all(|row| {
            row.event == TurnCallbackEvent::AnyCreatureBlocks
                && row.item.controller == player
                && row.expiry == Some(TurnCallbackExpiry::EndOfTurn(game.state.turn))
        }));
        let mut expired = game.clone();
        expired.begin_step(Step::End);
        expired.give_priority();
        pass_priority(&mut expired);
        assert!(expired.observe(player).turn_callbacks.is_none());
        assert_eq!(stats(&expired, first), (2, 2));
        expired.declared_block_turn_callbacks(&[blocker_a]);
        assert!(expired.state.pending_triggers.is_empty());

        attack_with(&mut game, &[first, second]);
        // Already blocking is not a creature declared as a blocker by this action.
        game.state.blocks.push((earlier, first));
        game.state.blocking.push(earlier);
        act(
            &mut game,
            Action::Block {
                blocker: blocker_a,
                attacker: first,
            },
        );
        act(
            &mut game,
            Action::Block {
                blocker: blocker_b,
                attacker: second,
            },
        );
        assert!(game.state.pending_triggers.is_empty());
        assert_eq!(poison(&game, defender), 0);
        let finish = Action::FinishBlockers;
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| a == &finish)
            .unwrap();
        let checkpoint = game.snapshot();

        let mut raw = game.clone();
        assert_eq!(game.apply(player, finish.clone()), Err(Error::WrongActor));
        assert_eq!(game.snapshot(), checkpoint);
        act(&mut raw, finish);
        game.apply_index(defender, revision, index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());

        let originals = [game.object_ref(blocker_a), game.object_ref(blocker_b)];
        for branch in [&mut game, &mut raw] {
            order_triggers(branch);
            assert_eq!(branch.state.stack.len(), 4);
            for object in originals {
                assert_eq!(
                    branch
                        .state
                        .stack
                        .iter()
                        .filter(|item| {
                            item.entering_object == Some(object)
                                && item.event_player == Some(defender)
                                && item.controller == player
                                && item.targets.is_empty()
                                && item.event_object.as_ref().is_some_and(|event| {
                                    event.object == object
                                        && matches!(event.facts, EventObjectFacts::Controller(controller) if controller == defender)
                                })
                        })
                        .count(),
                    2
                );
            }
            branch.move_object(blocker_a, Zone::Exile);
            branch.record_control(originals[1], player, None);
            assert_eq!(branch.object_view(blocker_b).controller, player);

            let mut phased = branch.clone();
            phased.phase_out_batch(&[blocker_b]);
            assert_eq!(phased.object_view(blocker_b).zone, Zone::PhasedOut);
            assert_eq!(phased.object_ref(blocker_b), originals[1]);
            settle(&mut phased);
            assert_eq!(poison(&phased, defender), 2);
            assert_eq!(poison(&phased, player), 2);

            settle(branch);
            assert_eq!(poison(branch, defender), 2);
            assert_eq!(poison(branch, player), 2);
        }
        assert_eq!(game.snapshot(), raw.snapshot());
        game.restore(&checkpoint).unwrap();
        assert_eq!(
            game.apply_index(defender, revision, index),
            Err(Error::StaleRevision)
        );
        assert_eq!(poison(&game, defender), 0);
    }
}

#[test]
fn multiple_block_pairs_share_a_trigger_but_a_later_declaration_is_a_new_event() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &BLOCKING_PLAYER)]);
    let player = Player::P0;
    let defender = player.other();
    let mut game = scenario(player);
    let a = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, defender, "Hill Giant", Zone::Battlefield);
    let source = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    game.state.attackers = [a, b]
        .into_iter()
        .map(|card| AttackDeclaration {
            card,
            defender: Some(CombatDefender::Player(defender)),
            blocked: false,
        })
        .collect();

    // This fixture supplies the committed pairs of a multi-block creature.
    game.state.selected_blocks = vec![(blocker, a), (blocker, b)].into();
    game.finish_block_declaration(defender);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(poison(&game, defender), 1);

    game.state.blocking.clear();
    game.state.blocks.clear();
    game.state.selected_blocks.push((blocker, a));
    game.finish_block_declaration(defender);
    game.prepare_triggers();
    let exact_blocker = game.object_ref(blocker);
    game.record_control(exact_blocker, player, None);
    assert_eq!(game.object_view(blocker).controller, player);
    settle(&mut game);
    assert_eq!(poison(&game, defender), 2);
    assert_eq!(poison(&game, player), 0);
}
