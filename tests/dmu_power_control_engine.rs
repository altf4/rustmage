//! Strict signed target power and exact, irrevocable source-controlled durations.

use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const STEAL: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    extras: &CardExtras {
        independent_kicker_costs: Some([
            ManaCost {
                colored: [0, 0, 0, 0, 1, 0],
                generic: 1,
            },
            ManaCost {
                colored: [0, 0, 0, 0, 0, 1],
                generic: 1,
            },
        ]),
        kicked_entry_counters: 2,
        ..CardExtras::EMPTY
    },
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfEnters,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::CREATURE,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        })),
        program: &[Instruction::GainControlTargetsWhileSourceControlled],
    }],
    ..CardRules::EMPTY
};

const FIREBRAND: CardRules = CardRules {
    effect: Effect::Creature(3, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacksDefendingPlayer,
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Filtered {
            base: &TargetRule::DEFENDING_CREATURE,
            predicate: &TargetPredicate::PowerLessThanSourcePower,
        })),
        program: &[Instruction::prevent_blocking(Subject::Targets)],
    }],
    ..CardRules::EMPTY
};

const TARGET_OBSERVER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility::untargeted(
        TriggerCondition::ControlledSpellOrAbilityTargetsOpposingCreature,
        &[Instruction::GainControlEventPermanentWhileSourceControlled],
    )],
    ..CardRules::EMPTY
};

#[test]
fn opposing_creatures_are_acquired_once_per_spell_and_control_is_exact() {
    const TWO_SLOTS: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Groups(&[
                TargetSpec::one(TargetRule::CREATURE),
                TargetSpec::one(TargetRule::CREATURE),
            ]),
            &[],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TARGET_OBSERVER),
        (Card::Divination, &TWO_SLOTS),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    for repeated in [false, true] {
        let mut game = scenario(player);
        let observer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let second = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        announce(
            &mut game,
            spell,
            &[
                Target::Card(first),
                Target::Card(if repeated { first } else { second }),
            ],
        );
        while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        assert_eq!(game.state.stack.len(), if repeated { 2 } else { 3 });
        assert!(
            game.state
                .stack
                .iter()
                .skip(1)
                .all(|item| item.targets.is_empty())
        );

        let mut blinked = game.clone();
        blinked.move_object(first, Zone::Exile);
        blinked.move_object(first, Zone::Battlefield);
        settle(&mut blinked);
        assert_eq!(blinked.object_view(first).controller, opponent);

        let observer_ref = game.object_ref(observer);
        let mut lost = game.clone();
        lost.record_control(observer_ref, opponent, None);
        lost.record_control(observer_ref, player, None);
        settle(&mut lost);
        assert_eq!(lost.object_view(first).controller, opponent);
        assert_eq!(lost.object_view(second).controller, opponent);

        settle(&mut game);
        assert_eq!(game.object_view(first).controller, player);
        assert_eq!(
            game.object_view(second).controller,
            if repeated { opponent } else { player }
        );
        game.record_control(observer_ref, opponent, None);
        game.record_control(observer_ref, player, None);
        assert_eq!(game.object_view(first).controller, opponent);
        assert_eq!(game.object_view(second).controller, opponent);
    }
}

#[test]
fn a_spell_copy_and_activated_ability_acquire_their_own_opposing_target() {
    const COPY: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::SPELL)),
            &[Instruction::CopyTargetSpell {
                group: 0,
                retarget: false,
                exceptions: CopyExceptions::NONE,
            }],
        ),
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TARGET_OBSERVER),
        (Card::from_name("Negate").unwrap(), &COPY),
    ]);
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let observer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    let copier = put(&mut game, player, "Negate", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(first)));
    cast(&mut game, copier, Some(Target::Spell(growth)));
    pass_pair(&mut game);
    let exact = game.object_ref(observer);
    assert_eq!(
        game.state
            .stack
            .iter()
            .filter(|item| { item.source.is_some_and(|source| source.object == exact) })
            .count(),
        2
    );
    settle(&mut game);
    assert_eq!(game.object_view(first).controller, player);

    let jailer = put(&mut game, player, "Akroan Jailer", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: jailer,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, target(second));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(second).controller, player);
    assert!(game.object_view(second).tapped);
}

fn rules() -> fixture_rules::Guard {
    fixture_rules::activate(&[
        (Card::from_name("Bear Cub").unwrap(), &STEAL),
        (Card::GrizzlyBears, &FIREBRAND),
    ])
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn kicked_trigger(game: &mut Game, actor: Player) -> CardId {
    let source = put(game, actor, "Bear Cub", Zone::Hand);
    act(game, Action::AnnounceCast { card: source });
    act(game, Action::ChooseKickerCosts { slots: 3 });
    pay(game);
    pass_pair(game);
    assert_eq!(game.counter_count(source, CounterKind::PlusOne), 4);
    assert_eq!(game.object_view(source).power, 6);
    source
}

#[test]
fn the_entry_trigger_checks_live_powers_then_changes_only_control() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let equal = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        game.state.objects[equal as usize].growth.power = 3;
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        let source = kicked_trigger(&mut game, player);
        reject(&mut game, target(equal));
        reject(&mut game, target(land));
        reject(&mut game, target(source));
        let choice = target(creature);
        let checkpoint = game.snapshot();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &choice)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(player, game.revision(), index).unwrap();
        act(&mut game, choice);
        assert_eq!(game.snapshot(), indexed.snapshot());

        let mut too_large = game.clone();
        too_large.state.objects[creature as usize].growth.power = 3;
        settle(&mut too_large);
        assert_eq!(too_large.object_view(creature).controller, opponent);
        assert!(too_large.observe(player).source_linked_effects.is_none());

        let mut source_shrank = game.clone();
        source_shrank.state.objects[source as usize].growth.power = -3;
        settle(&mut source_shrank);
        assert_eq!(source_shrank.object_view(creature).controller, opponent);

        settle(&mut game);
        let affected = game.object_ref(creature);
        assert_eq!(game.object_view(creature).controller, player);
        let row = game.observe(player).source_linked_effects.unwrap()[0];
        assert_eq!(
            row.kind,
            SourceLinkedEffectKind::ControlWhileSourceControlled
        );
        assert_eq!(row.recipient, affected);
        assert_eq!(row.source, game.object_ref(source));
        game.state.objects[creature as usize].growth.power = 8;
        game.state.objects[creature as usize].summoning_sick = false;
        assert_eq!(game.object_view(creature).controller, player);
        assert!(game.can_declare_attacker(player, creature));

        indexed.restore(&checkpoint).unwrap();
        assert_eq!(indexed.snapshot(), checkpoint);
        assert_eq!(indexed.object_view(creature).controller, opponent);
    }
}

#[test]
fn loss_of_the_exact_source_ends_or_prevents_control_through_phasing_and_reacquisition() {
    let _rules = rules();
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let source = kicked_trigger(&mut game, player);
    let source_ref = game.object_ref(source);
    act(&mut game, target(creature));
    let mut lost_before = game.clone();
    for controller in [opponent, player] {
        lost_before.record_control(source_ref, controller, None);
    }
    assert_eq!(lost_before.object_view(source).controller, player);
    settle(&mut lost_before);
    assert_eq!(lost_before.object_view(creature).controller, opponent);
    assert!(lost_before.observe(player).source_linked_effects.is_none());

    let mut left_before = game.clone();
    left_before.move_object(source, Zone::Graveyard);
    settle(&mut left_before);
    assert_eq!(left_before.object_view(creature).controller, opponent);

    let mut phased_before = game.clone();
    phased_before.phase_out_batch(&[source]);
    phased_before.phase_in_for_untap(player);
    assert_eq!(phased_before.object_ref(source), source_ref);
    settle(&mut phased_before);
    assert_eq!(phased_before.object_view(creature).controller, opponent);

    settle(&mut game);
    let stolen = game.snapshot();
    let affected = game.object_ref(creature);
    game.phase_out_batch(&[source]);
    assert_eq!(game.object_view(creature).controller, opponent);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(source), source_ref);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(game.observe(player).source_linked_effects.is_none());

    game.restore(&stolen).unwrap();
    game.phase_out_batch(&[creature]);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(creature), affected);
    assert_eq!(game.object_view(creature).controller, player);
    game.phase_out_batch(&[creature]);
    game.record_control(source_ref, opponent, None);
    game.record_control(source_ref, player, None);
    game.phase_in_for_untap(opponent);
    assert_eq!(game.object_view(creature).zone, Zone::PhasedOut);
    game.phase_in_for_untap(player);
    assert_eq!(game.object_ref(creature), affected);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(game.observe(player).source_linked_effects.is_none());

    game.restore(&stolen).unwrap();
    game.move_object(creature, Zone::Hand);
    game.move_object(creature, Zone::Battlefield);
    assert_ne!(game.object_ref(creature), affected);
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(game.observe(player).source_linked_effects.is_none());
}

#[test]
fn an_attack_trigger_uses_signed_departure_power_and_the_frozen_defender() {
    let _rules = rules();
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let attacker = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let equal = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
        let friendly = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        game.state.objects[attacker as usize].growth.power = -5;
        game.state.objects[creature as usize].growth.power = -6;
        game.state.objects[equal as usize].growth.power = -5;
        game.state.objects[friendly as usize].growth.power = -6;
        game.state.pending = Pending::Attackers;
        game.state.step = Step::Attackers;
        act(&mut game, Action::Attack { card: attacker });
        act(&mut game, Action::FinishAttackers);
        reject(&mut game, target(equal));
        reject(&mut game, target(friendly));
        act(&mut game, target(creature));

        let mut wrong_controller = game.clone();
        wrong_controller.record_control(wrong_controller.object_ref(creature), player, None);
        settle(&mut wrong_controller);
        wrong_controller.record_control(wrong_controller.object_ref(creature), opponent, None);
        assert!(wrong_controller.can_be_blocker(creature));

        let mut shrank_and_left = game.clone();
        shrank_and_left.state.objects[attacker as usize]
            .growth
            .power = -7;
        shrank_and_left.move_object(attacker, Zone::Graveyard);
        shrank_and_left.move_object(attacker, Zone::Battlefield);
        settle(&mut shrank_and_left);
        assert!(shrank_and_left.can_be_blocker(creature));

        game.state.objects[attacker as usize].growth.power = -4;
        game.state.objects[creature as usize].growth.power = -5;
        game.phase_out_batch(&[attacker]);
        settle(&mut game);
        assert!(!game.can_be_blocker(creature));
        game.state.objects[creature as usize].growth.power = 7;
        assert!(!game.can_be_blocker(creature));
        assert!(game.can_be_blocker(equal));
    }
}

const COPY_TARGETS_FOR_OBSERVER_TEST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::YOUR_ABILITY)),
        &[Instruction::COPY_TARGET_ABILITY],
    ),
    ..CardRules::EMPTY
};

#[test]
fn many_friendly_ability_targets_do_not_project_unrelated_opposing_target_observers() {
    const ACTIVATOR: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost {
                generic: 1,
                colored: [0; 6],
            }),
            TargetPlan::up_to(24, TargetRule::CREATURE),
            &[],
        )],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &TARGET_OBSERVER),
        (Card::GrizzlyBears, &ACTIVATOR),
        (Card::Shock, &COPY_TARGETS_FOR_OBSERVER_TEST),
    ]);
    let player = Player::P0;
    for width in [8, 24] {
        let mut game = scenario(player);
        let activator = spawn(&mut game, player, Card::GrizzlyBears, Zone::Battlefield);
        for _ in 0..width {
            spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
        }
        let creatures: Vec<_> = (0..width)
            .map(|_| put(&mut game, player, "Bear Cub", Zone::Battlefield))
            .collect();
        act(
            &mut game,
            Action::AnnounceActivate {
                card: activator,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        for &id in &creatures {
            act(&mut game, target(id));
        }
        if matches!(game.state.pending, Pending::Targets { .. }) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        let original = game.state.stack[0].id;
        let copier = spawn(&mut game, player, Card::Shock, Zone::Hand);
        cast(&mut game, copier, Some(Target::Stack(original)));
        pass_pair(&mut game);
        let action = Action::FinishStackTargets;
        let index = game
            .legal_actions()
            .iter()
            .position(|candidate| *candidate == action)
            .unwrap();
        let mut indexed = game.clone();
        Game::take_activation_target_source_views();
        act(&mut game, action);
        assert_eq!(Game::take_activation_target_source_views(), 0);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        assert_eq!(Game::take_activation_target_source_views(), 0);
        assert!(indexed.snapshot() == game.snapshot());
        assert_eq!(game.state.stack.len(), 2);
        assert!(game.state.stack[1].is_copy);
        assert_eq!(game.state.stack[1].targets.len(), width);
    }
}

#[test]
fn indexed_ability_observers_keep_both_legacy_packet_orders_and_primary_objects() {
    const LAND: CardRules = CardRules {
        effect: Effect::Land,
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::mana(ManaCost {
                generic: 1,
                colored: [0; 6],
            }),
            TargetPlan::Single(TargetSpec::exactly(2, TargetRule::CREATURE)),
            &[],
        )],
        ..CardRules::EMPTY
    };
    const OBSERVER: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        triggers: &[
            TriggeredAbility::untargeted(
                TriggerCondition::OtherCreatureTargetedByControlledLandAbility { name: "Forest" },
                &[Instruction::gain_life(1)],
            ),
            TriggeredAbility::untargeted(
                TriggerCondition::ControlledAbilityTargetsPlayerOrPermanent,
                &[Instruction::gain_life(2)],
            ),
        ],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::Forest, &LAND),
        (Card::HillGiant, &OBSERVER),
        (Card::Shock, &COPY_TARGETS_FOR_OBSERVER_TEST),
    ]);
    let player = Player::P0;
    let mut game = scenario(player);
    let land = spawn(&mut game, player, Card::Forest, Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: land,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(&mut game, target(first));
    act(&mut game, target(second));
    pay(&mut game);
    let original = game.state.stack[0].id;
    let observer = spawn(&mut game, player, Card::HillGiant, Zone::Battlefield);
    let copier = spawn(&mut game, player, Card::Shock, Zone::Hand);
    cast(&mut game, copier, Some(Target::Stack(original)));
    pass_pair(&mut game);
    act(&mut game, Action::FinishStackTargets);

    let ability = DamageSourceRef::StackObject {
        stack_object: game.state.stack[1].id,
    };
    let observer = game.object_ref(observer);
    let first = game.object_ref(first);
    let second = game.object_ref(second);
    let expected = [
        (0, first, vec![ability]),
        (1, observer, vec![ability, DamageSourceRef::Object(first)]),
        (0, second, vec![ability]),
        (1, observer, vec![ability, DamageSourceRef::Object(second)]),
    ];
    assert_eq!(game.state.pending, Pending::OrderTriggers { player });
    let packets = &game.state.ordering_triggers;
    assert_eq!(packets.len(), expected.len());
    let menu: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|action| match action {
            Action::PutTrigger { id } => Some(id),
            _ => None,
        })
        .collect();
    assert_eq!(
        menu,
        packets.iter().map(|packet| packet.id).collect::<Vec<_>>()
    );
    for (packet, (slot, primary, related)) in packets.iter().zip(expected) {
        let event = packet.event_object.as_ref().unwrap();
        assert_eq!(packet.kind, StackKind::TriggeredAbility { ability: slot });
        assert_eq!(packet.source.unwrap().object, observer);
        assert_eq!(event.object, primary);
        assert_eq!(
            event.semantic_objects.as_deref().unwrap().as_slice(),
            related.as_slice()
        );
    }
}
