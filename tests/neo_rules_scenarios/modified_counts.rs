//! Counts of modified creatures sampled in three different rules contexts.
use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::{cards::*, engine::*};

const AS_CAST: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::ModifiedCreaturesAtCast,
        )],
    ),
    extras: &CardExtras {
        bargain_reduction: Some(1),
        record_modified_creatures_at_cast: true,
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};

#[test]
fn original_counts_modified_creatures_after_cast_costs_and_stack_copy_counts_none() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &AS_CAST)]);
    let player = Player::P1;
    let mut game = scenario(player);
    let teacher = put(&mut game, player, "Teach by Example", Zone::Hand);
    cast(&mut game, teacher, None);
    settle(&mut game);

    let sacrificed = put(&mut game, player, "Virus Beetle", Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    for card in [sacrificed, first, second, opponent] {
        game.add_counter(card, CounterKind::Charge, 1);
    }
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let material = game.object_ref(sacrificed);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseBargain {
            sacrifice: Some(material),
        },
    );
    pay(&mut game);
    assert_eq!(game.object_view(sacrificed).zone, Zone::Graveyard);
    let original = game
        .state
        .stack
        .iter()
        .find(|item| item.kind == StackKind::Spell)
        .unwrap();
    assert_eq!(original.cast.unwrap().modified_creatures_at_cast, 2);

    game.move_object(first, Zone::Hand);
    game.move_object(second, Zone::Hand);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.cast.unwrap().modified_creatures_at_cast, 0);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
}

const COUNT_OTHERS: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SelfAttacks,
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLifeScaled(
            PlayerSet::Controller,
            AmountValue::Stat(StatValue::OtherControlledModifiedCreatures),
        )],
    }],
    activated: &[ActivatedAbility {
        guard: ActivationGuard::StatAtLeast {
            value: StatValue::ControlledAttackingModifiedCreatures,
            minimum: 1,
        },
        origin: ActivationOrigin::Battlefield,
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        cycling: false,
        exhaust: false,
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

#[test]
fn modified_attackers_enable_activation_while_other_modified_count_excludes_only_exact_source() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &COUNT_OTHERS)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    for card in [source, ally, foe] {
        game.add_counter(card, CounterKind::Charge, 1);
    }
    let activate = Action::Activate {
        card: source,
        ability: 0,
        target: None,
        payment: [0, 0, 0, 0, 0, 1],
        counter_payment: Counters::default(),
    };
    reject(&mut game, activate.clone());
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(&mut game, Action::Attack { card: source });
    act(&mut game, Action::FinishAttackers);

    let mut reincarnated = game.clone();
    reincarnated.move_object(source, Zone::Hand);
    reincarnated.move_object(source, Zone::Battlefield);
    reincarnated.add_counter(source, CounterKind::Charge, 1);
    reject(&mut reincarnated, activate.clone());
    settle(&mut reincarnated);
    assert_eq!(reincarnated.state.players[player.index()].life, 22);

    act(&mut game, activate);
    settle(&mut game);
    // One for the activated ability; only the modified ally qualifies for the trigger.
    assert_eq!(game.state.players[player.index()].life, 22);
}
