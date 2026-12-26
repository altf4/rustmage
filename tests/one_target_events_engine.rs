//! Spell-target observers receive each distinct acquired creature permanent.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const CREATURE: TargetSpec = TargetSpec::one(TargetRule::Creature);
const LISTENER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::ControlledCreatureTargetedBySpell,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Player {
            opponent_only: true,
        })),
        program: &[Instruction::AddPoison(PlayerSet::Targeted, 1)],
    }],
    ..CardRules::EMPTY
};
const TWO_GROUPS: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[CREATURE, CREATURE]),
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    ..CardRules::EMPTY
};
const BARGAIN: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Draw(PlayerSet::Controller, 1)],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(1),
        bargain_targets: Some(TargetPlan::Single(CREATURE)),
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const COPY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Spell)),
        &[Instruction::CopyTargetSpell {
            group: 0,
            retarget: true,
            exceptions: CopyExceptions::NONE,
        }],
    ),
    ..CardRules::EMPTY
};
const CHANGE: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::InstantSorcery,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::ChangeCastSpellTargets],
    }],
    ..CardRules::EMPTY
};

fn choose_targets_for_triggers(game: &mut Game, opponent: Player) {
    for _ in 0..8 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => {
                choose(game, |action| matches!(action, Action::PutTrigger { .. }));
            }
            Pending::Targets { .. } => act(
                game,
                Action::ChooseTarget {
                    target: Target::Player(opponent),
                },
            ),
            Pending::Priority => return,
            _ => panic!(
                "unexpected trigger placement state {:?}",
                game.state.pending
            ),
        }
    }
    panic!("unplaced target-event trigger");
}

fn poison(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(PlayerCounterKind::Poison)
}

fn stack_triggers(game: &Game, source: CardId) -> usize {
    game.state
        .stack
        .iter()
        .filter(|item| {
            matches!(item.kind, StackKind::TriggeredAbility { .. })
                && item.source.is_some_and(|s| s.object.card == source)
        })
        .count()
}

fn pass_priority(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn targeted_spell_reports_live_creatures_once_each_for_either_caster() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LISTENER),
        (Card::from_name("Opt").unwrap(), &TWO_GROUPS),
    ]);
    for controller in [Player::P0, Player::P1] {
        let opponent = controller.other();
        let mut start = scenario(controller);
        let listener = put(&mut start, controller, "Grizzly Bears", Zone::Battlefield);
        let controlled = put(&mut start, opponent, "Hill Giant", Zone::Battlefield);
        let enemy = put(&mut start, opponent, "Hill Giant", Zone::Battlefield);
        let exact = start.object_ref(controlled);
        start.record_control(exact, controller, None);
        assert_eq!(start.object_view(controlled).controller, controller);

        for (caster, choices, expected) in [
            (controller, [listener, listener], 1),
            (opponent, [listener, controlled], 2),
            (opponent, [controlled, enemy], 1),
            (controller, [enemy, enemy], 0),
        ] {
            let mut game = start.clone();
            let spell = put(&mut game, caster, "Opt", Zone::Hand);
            if caster == opponent {
                act(&mut game, Action::Pass);
            }
            act(&mut game, Action::AnnounceCast { card: spell });
            for id in choices {
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(id),
                    },
                );
            }
            assert!(matches!(game.state.pending, Pending::PayCosts { .. }));
            assert_eq!(stack_triggers(&game, listener), 0);
            pay(&mut game);
            choose_targets_for_triggers(&mut game, opponent);
            assert_eq!(stack_triggers(&game, listener), expected as usize);
            settle(&mut game);
            assert_eq!(poison(&game, opponent), expected);
            assert_eq!(poison(&game, controller), 0);
        }

        // Equip targets a creature permanent but is an activated ability.
        let mut game = start.clone();
        let equipment = put(&mut game, controller, "Swiftfoot Boots", Zone::Battlefield);
        act(
            &mut game,
            Action::AnnounceActivate {
                card: equipment,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(listener),
            },
        );
        pay(&mut game);
        assert_eq!(stack_triggers(&game, listener), 0);
        settle(&mut game);
        assert_eq!(poison(&game, opponent), 0);

        // Targeting a creature spell does not target a creature permanent.
        let spell = put(&mut game, controller, "Hill Giant", Zone::Hand);
        let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        cast(&mut game, cancel, Some(Target::Spell(spell)));
        settle(&mut game);
        assert_eq!(poison(&game, opponent), 0);
    }
}

#[test]
fn paying_a_targeted_observers_sacrifice_cost_preserves_the_existing_trigger() {
    let artifact_creature = Card::from_name("Solemn Simulacrum").unwrap();
    let _rules = fixture_rules::activate(&[
        (artifact_creature, &LISTENER),
        (Card::from_name("Opt").unwrap(), &BARGAIN),
    ]);
    let controller = Player::P0;
    let opponent = controller.other();
    let mut game = scenario(controller);
    let listener = put(
        &mut game,
        controller,
        "Solemn Simulacrum",
        Zone::Battlefield,
    );
    let exact = game.object_ref(listener);
    let spell = put(&mut game, controller, "Opt", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseBargain {
            sacrifice: Some(exact),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(listener),
        },
    );
    assert_eq!(stack_triggers(&game, listener), 0);
    pay(&mut game);
    assert_eq!(game.object_view(listener).zone, Zone::Graveyard);
    choose_targets_for_triggers(&mut game, opponent);
    assert_eq!(stack_triggers(&game, listener), 1);
    assert!(game.state.stack.iter().any(|item| {
        item.kind == (StackKind::TriggeredAbility { ability: 0 })
            && item.source.is_some_and(|source| source.object == exact)
            && item.controller == controller
    }));
    settle(&mut game);
    assert_eq!(poison(&game, opponent), 1);
    assert_eq!(poison(&game, controller), 0);
}

#[test]
fn a_spell_copy_commits_only_final_targets_and_counts_inherited_bindings() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LISTENER),
        (Card::from_name("Opt").unwrap(), &TWO_GROUPS),
        (Card::Shock, &COPY),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let listener = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let transient = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let original = put(&mut game, player, "Opt", Zone::Hand);
    announce(
        &mut game,
        original,
        &[Target::Card(listener), Target::Card(listener)],
    );
    choose_targets_for_triggers(&mut game, opponent);
    pass_priority(&mut game);
    assert_eq!(poison(&game, opponent), 1);

    let copy = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, copy, Some(Target::Spell(original)));
    pass_priority(&mut game);
    assert!(matches!(game.state.pending, Pending::Retarget { .. }));
    let checkpoint = game.snapshot();
    Game::take_target_walks();
    reject(
        &mut game,
        Action::SetStackTarget {
            index: u32::MAX,
            target: Target::Card(second),
        },
    );
    assert_eq!(
        Game::take_target_walks(),
        0,
        "raw retargeting should check only the named slot"
    );
    reject(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(CardId::MAX),
        },
    );
    assert_eq!(Game::take_target_walks(), 0);
    let mut inherited = game.clone();
    act(&mut inherited, Action::FinishStackTargets);
    choose_targets_for_triggers(&mut inherited, opponent);
    assert_eq!(stack_triggers(&inherited, listener), 1);

    act(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(transient),
        },
    );
    assert_eq!(stack_triggers(&game, listener), 0);
    act(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(second),
        },
    );
    let finish = Action::FinishStackTargets;
    let index = game
        .legal_actions()
        .iter()
        .position(|a| a == &finish)
        .unwrap();
    let mut raw = game.clone();
    act(&mut raw, finish);
    game.apply_index(player, game.revision(), index).unwrap();
    assert_eq!(game.snapshot(), raw.snapshot());
    choose_targets_for_triggers(&mut game, opponent);
    assert_eq!(stack_triggers(&game, listener), 2);
    settle(&mut game);
    assert_eq!(poison(&game, opponent), 3);
    settle(&mut inherited);
    assert_eq!(poison(&inherited, opponent), 2);
    game.restore(&checkpoint).unwrap();
    assert_eq!(poison(&game, opponent), 1);
    assert_eq!(stack_triggers(&game, listener), 0);
}

#[test]
fn changing_a_cast_spell_only_reports_new_entities() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LISTENER),
        (Card::HillGiant, &CHANGE),
        (Card::from_name("Opt").unwrap(), &TWO_GROUPS),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let listener = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let changer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    game.remove_abilities_exact(
        &[game.object_ref(enemy)],
        game.object_ref(changer),
        player,
        AnimationDuration::Permanent,
    );
    let original = put(&mut game, player, "Opt", Zone::Hand);
    announce(
        &mut game,
        original,
        &[Target::Card(listener), Target::Card(enemy)],
    );
    let order = game
        .state
        .ordering_triggers
        .iter()
        .find(|item| {
            item.source
                .is_some_and(|source| source.object.card == listener)
        })
        .unwrap()
        .id;
    act(&mut game, Action::PutTrigger { id: order });
    choose_targets_for_triggers(&mut game, opponent);
    pass_priority(&mut game);
    assert!(matches!(game.state.pending, Pending::Retarget { .. }));

    let mut unchanged = game.clone();
    act(&mut unchanged, Action::FinishStackTargets);
    choose_targets_for_triggers(&mut unchanged, opponent);
    assert_eq!(stack_triggers(&unchanged, listener), 1);

    act(
        &mut game,
        Action::SetStackTarget {
            index: 1,
            target: Target::Card(changer),
        },
    );
    act(&mut game, Action::FinishStackTargets);
    choose_targets_for_triggers(&mut game, opponent);
    assert_eq!(stack_triggers(&game, listener), 2);
    settle(&mut game);
    settle(&mut unchanged);
    assert_eq!(poison(&game, opponent), 2);
    assert_eq!(poison(&unchanged, opponent), 1);
}

#[test]
fn opposing_target_acquisitions_group_player_and_permanents_including_the_source() {
    const GROUPED: CardRules = CardRules {
        effect: Effect::Permanent,
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::OpponentTargetsControllerOrPermanents,
            targets: TargetPlan::NONE,
            program: &[Instruction::DamagePlayers(PlayerSet::EventPlayer, 2)],
        }],
        ..CardRules::EMPTY
    };
    const ANY: TargetSpec = TargetSpec::one(TargetRule::Union(&[
        TargetRule::Player {
            opponent_only: false,
        },
        TargetRule::Object {
            zone: TargetZone::Battlefield,
            kinds: 0,
            relation: -1,
            other: false,
            nonland: false,
            tapped: false,
            min_mana: 0,
            max_mana: u32::MAX,
        },
    ]));
    const PAIR: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[ANY, ANY]),
            &[Instruction::Draw(PlayerSet::Controller, 1)],
        ),
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Opt").unwrap();
    let copy_card = Card::Shock;
    let listener_card = Card::from_name("Short Bow").unwrap();
    let _rules = fixture_rules::activate(&[
        (card, &PAIR),
        (listener_card, &GROUPED),
        (copy_card, &COPY),
        (Card::HillGiant, &CHANGE),
    ]);
    for defender in [Player::P0, Player::P1] {
        let attacker = defender.other();
        let mut start = scenario(attacker);
        let source = spawn(&mut start, defender, listener_card, Zone::Battlefield);
        let victim = put(&mut start, defender, "Bear Cub", Zone::Battlefield);
        let other = put(&mut start, attacker, "Bear Cub", Zone::Battlefield);
        let spell = spawn(&mut start, attacker, card, Zone::Hand);
        let copy = spawn(&mut start, attacker, copy_card, Zone::Hand);
        let mut changed = start.clone();
        put(&mut changed, attacker, "Hill Giant", Zone::Battlefield);
        announce(
            &mut changed,
            spell,
            &[Target::Player(defender), Target::Card(victim)],
        );
        assert_eq!(stack_triggers(&changed, source), 1);
        pass_priority(&mut changed);
        pass_priority(&mut changed);
        assert_eq!(
            changed.state.pending,
            Pending::Retarget { player: attacker }
        );
        act(
            &mut changed,
            Action::SetStackTarget {
                index: 1,
                target: Target::Card(source),
            },
        );
        act(&mut changed, Action::FinishStackTargets);
        assert_eq!(stack_triggers(&changed, source), 1);
        settle(&mut changed);
        assert_eq!(changed.state.players[attacker.index()].life, 16);
        for (targets, expected) in [
            ([Target::Player(defender), Target::Card(victim)], 1),
            ([Target::Card(victim), Target::Card(victim)], 1),
            ([Target::Card(source), Target::Card(other)], 1),
            ([Target::Player(attacker), Target::Card(other)], 0),
        ] {
            let mut game = start.clone();
            announce(&mut game, spell, &targets);
            assert_eq!(stack_triggers(&game, source), expected);
            if targets[0] == Target::Player(defender) {
                let mut transferred = game.clone();
                transferred.change_controller(transferred.object_ref(spell), defender);
                assert_eq!(transferred.object_view(spell).controller, defender);
                settle(&mut transferred);
                assert_eq!(transferred.state.players[attacker.index()].life, 18);
                assert_eq!(transferred.state.players[defender.index()].life, 20);

                cast(&mut game, copy, Some(Target::Spell(spell)));
                pass_priority(&mut game);
                assert_eq!(game.state.pending, Pending::Retarget { player: attacker });
                act(&mut game, Action::FinishStackTargets);
                assert_eq!(stack_triggers(&game, source), 2);
                settle(&mut game);
                assert_eq!(game.state.players[attacker.index()].life, 16);
            } else {
                game.move_object(source, Zone::Exile);
                settle(&mut game);
                assert_eq!(
                    game.state.players[attacker.index()].life,
                    20 - 2 * expected as i128
                );
            }
        }
    }
}
