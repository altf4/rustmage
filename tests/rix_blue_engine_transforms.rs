use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const AURA: CardRules = CardRules {
    effect: Effect::Aura(TargetPlan::Single(TargetSpec::one(TargetRule::Creature))),
    aura: Some(AuraSpec {
        kinds: 1,
        relation: -1,
        bonus: EquipmentSpec {
            stats: Stats {
                power: 0,
                toughness: 0,
            },
            keywords: Keywords::NONE,
        },
    }),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AttachedCreatureDies,
        targets: TargetPlan::NONE,
        program: &[
            Instruction::ReturnEventCardToBattlefieldUnderControl,
            Instruction::ReturnDepartedSourceTransformedUnderControl,
        ],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
#[test]
fn attached_death_returns_the_stolen_host_and_exact_departed_source_in_order() {
    let front = Card::from_name("Radiant Grace").unwrap();
    let back = Card::Island;
    let rules = fixture_rules::activate(&[(front, &AURA)]);
    rules.pair_faces(front, back);
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(other);
    let creature = put(&mut game, other, "Grizzly Bears", Zone::Battlefield);
    let host_before = game.object_ref(creature);
    game.record_control(host_before, player, None);
    let aura = spawn(&mut game, other, front, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
    let aura_before = game.object_ref(aura);
    game.record_control(aura_before, player, None);

    let mut sequential = game.clone();
    sequential.destroy_objects_outcome([host_before]);
    sequential.state_based_actions();
    sequential.give_priority();
    sequential.prepare_triggers();
    settle(&mut sequential);
    assert_eq!(sequential.object_view(creature).controller, player);
    assert_eq!(sequential.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(sequential.object_view(aura).card, back);

    game.destroy_objects_outcome([host_before, aura_before]);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let movement = game.state.stack[0].source_move.as_ref().unwrap();
    assert_eq!(movement.before, aura_before);
    assert_eq!(movement.after, game.object_ref(aura));
    let mut stale_host = game.clone();
    stale_host.move_object(creature, Zone::Exile);
    settle(&mut stale_host);
    assert_eq!(stale_host.object_view(creature).zone, Zone::Exile);
    assert_eq!(stale_host.object_view(aura).zone, Zone::Battlefield);
    assert_eq!(stale_host.object_view(aura).card, back);

    let mut stale_aura = game.clone();
    stale_aura.move_object(aura, Zone::Exile);
    settle(&mut stale_aura);
    assert_eq!(stale_aura.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(stale_aura.object_view(aura).zone, Zone::Exile);

    settle(&mut game);
    let host = game.object_view(creature);
    let returned = game.object_view(aura);
    assert_eq!(host.zone, Zone::Battlefield);
    assert_eq!(host.controller, player);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert_eq!(returned.card, back);
    assert_eq!(returned.owner, other);
    assert_eq!(returned.controller, player);
    assert_ne!(returned.reference, aura_before);
    assert_ne!(host.reference, host_before);
}

const CLIMB: CardRules = CardRules {
    effect: Effect::Creature(1, 1),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::BeginCombat,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::Single(TargetSpec::one(TargetRule::Creature)),
        program: &[
            Instruction::PutCountersOnTargetGroup {
                group: 0,
                kind: CounterKind::PlusOne,
                amount: 1,
            },
            Instruction::IfSubjectCounterAtLeast {
                subject: Subject::Targets,
                kind: CounterKind::PlusOne,
                minimum: 3,
                skip: 1,
            },
            Instruction::TransformSource,
        ],
    }],
    extras: &CardExtras {
        transforming_double_face: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn transform_threshold_reads_the_counter_already_placed_on_the_exact_target() {
    let front = Card::from_name("Ambitious Farmhand").unwrap();
    let back = front.back_face().unwrap();
    let _rules = fixture_rules::activate(&[(front, &CLIMB)]);
    let player = Player::P0;
    for count in [1, 2] {
        let mut game = scenario(player);
        let source = spawn(&mut game, player, front, Zone::Battlefield);
        let target = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let exact = game.object_ref(source);
        game.add_counter(target, CounterKind::PlusOne, count);
        game.begin_step(Step::BeginCombat);
        game.give_priority();
        game.prepare_triggers();
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        settle(&mut game);
        assert_eq!(game.counter_count(target, CounterKind::PlusOne), count + 1);
        assert_eq!(game.object_ref(source), exact);
        assert_eq!(
            game.object_view(source).card,
            if count == 2 { back } else { front }
        );
    }
}

const BLINK_TAPPED: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost::ZERO,
        targets: TargetPlan::NONE,
        program: &[Instruction::BlinkSourceTappedUntilEndStep],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn delayed_source_return_enters_tapped_under_its_owner_and_does_not_follow_stale_exile() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &BLINK_TAPPED)]);
    let player = Player::P0;
    let owner = player.other();
    let mut game = scenario(player);
    let source = spawn(&mut game, owner, Card::GrizzlyBears, Zone::Battlefield);
    game.state.objects[source as usize].controller = player;
    choose(
        &mut game,
        |action| matches!(action, Action::Activate { card, ability: 0, .. } if *card == source),
    );
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Exile);

    let mut stale = game.clone();
    stale.move_object(source, Zone::Graveyard);
    stale.move_object(source, Zone::Exile);
    for board in [&mut game, &mut stale] {
        board.begin_step(Step::End);
        board.give_priority();
        board.prepare_triggers();
        settle(board);
    }
    let returned = game.object_view(source);
    assert_eq!(returned.zone, Zone::Battlefield);
    assert!(returned.tapped);
    assert_eq!(returned.controller, owner);
    assert_eq!(stale.object_view(source).zone, Zone::Exile);
}
