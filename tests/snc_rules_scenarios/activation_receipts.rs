//! The committed activation payment selects a permanent counter or a temporary boost.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const FIXER_COST: Mana = [0, 0, 0, 1, 1, 0];
const THREE_COLORS: Mana = [1, 0, 0, 1, 1, 0];
const TWO_COLORS: Mana = [0, 0, 0, 1, 1, 1];
const TREASURE: Card = Card::from_catalogue_id(5302);
const PUT_COUNTER: Instruction = Instruction::PutCounters {
    subject: Subject::Source,
    kind: CounterKind::PlusOne,
    amount: 1,
};
const TEMPORARY_GROWTH: Instruction = Instruction::Grow {
    subject: Subject::Source,
    power: 1,
    toughness: 1,
};
const FIXER: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: FIXER_COST,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::IfActivationManaSpent {
                condition: ActivationManaCondition::Treasure,
                skip: 2,
            },
            PUT_COUNTER,
            Instruction::Skip(1),
            TEMPORARY_GROWTH,
        ],
        ..BASE_ABILITY
    }],
    ..CardRules::EMPTY
};
const PARAGON: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 3,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::IfActivationManaSpent {
                condition: ActivationManaCondition::Colors(ColorCount::Exactly(3)),
                skip: 2,
            },
            PUT_COUNTER,
            Instruction::Skip(1),
            TEMPORARY_GROWTH,
        ],
        ..BASE_ABILITY
    }],
    ..CardRules::EMPTY
};
const BASE_ABILITY: ActivatedAbility = ActivatedAbility {
    origin: ActivationOrigin::Battlefield,
    cost: ActivationCost::ZERO,
    guard: ActivationGuard::Always,
    targets: TargetPlan::NONE,
    program: &[],
    cycling: false,
    exhaust: false,
    once_per_turn: false,
    sorcery: false,
};
const COPY_ABILITY: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Single(TargetSpec::one(TargetRule::Ability)),
        &[Instruction::CopyTargetAbility { group: 0 }],
    ),
    ..CardRules::EMPTY
};

fn direct_activation(source: CardId, payment: Mana) -> Action {
    Action::Activate {
        card: source,
        ability: 0,
        target: None,
        payment,
        counter_payment: Counters::default(),
    }
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn chosen_treasure_lot_selects_the_counter_without_repaying_the_activation() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &FIXER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let fixer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let treasure = spawn(&mut game, player, TREASURE, Zone::Battlefield);
        game.state.players[player.index()].mana = FIXER_COST;
        choose(&mut game, |action| {
            matches!(
                action,
                Action::ActivateMana { card, production: [0, 0, 0, 0, 1, 0], .. } if *card == treasure
            )
        });
        assert_ne!(game.object_view(treasure).zone, Zone::Battlefield);
        let pool = game.state.players[player.index()].mana;
        act(&mut game, direct_activation(fixer, FIXER_COST));
        assert_eq!(game.state.pending, Pending::ManaLotSpend { player });
        assert!(game.state.stack.is_empty());
        assert_eq!(game.state.players[player.index()].mana, pool);
        reject(&mut game, Action::ChooseManaLotSpend { amount: 2 });

        let checkpoint = game.snapshot();
        let use_treasure = Action::ChooseManaLotSpend { amount: 1 };
        let mut indexed = game.clone();
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == use_treasure)
            .unwrap();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, use_treasure);
        assert_eq!(indexed.snapshot(), game.snapshot());
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 1, 0]);
        settle(&mut game);
        assert_eq!(game.counter_count(fixer, CounterKind::PlusOne), 1);
        assert_eq!(stats(&game, fixer), (3, 3));

        indexed.restore(&checkpoint).unwrap();
        act(&mut indexed, Action::ChooseManaLotSpend { amount: 0 });
        settle(&mut indexed);
        assert_eq!(indexed.counter_count(fixer, CounterKind::PlusOne), 0);
        assert_eq!(stats(&indexed, fixer), (3, 3));
    }
}

#[test]
fn announced_generic_activation_counts_only_colors_and_retains_exact_source_identity() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PARAGON)]);
    let player = Player::P1;
    for (payment, expected_counters) in [(THREE_COLORS, 1), (TWO_COLORS, 0)] {
        let mut game = scenario(player);
        let paragon = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        game.state.players[player.index()].mana = payment;
        act(
            &mut game,
            Action::AnnounceActivate {
                card: paragon,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        reject(&mut game, Action::PayCosts { payment: [0; 6] });
        act(&mut game, Action::PayCosts { payment });
        let mut reentered = game.clone();
        reentered.move_object(paragon, Zone::Exile);
        reentered.move_object(paragon, Zone::Battlefield);
        settle(&mut reentered);
        assert_eq!(stats(&reentered, paragon), (2, 2));
        settle(&mut game);
        assert_eq!(
            game.counter_count(paragon, CounterKind::PlusOne),
            expected_counters
        );
        assert_eq!(stats(&game, paragon), (3, 3));
    }
}

#[test]
fn an_ability_copy_has_no_activation_payment() {
    let copier = Card::from_name("Opt").unwrap();
    let _rules =
        fixture_rules::activate(&[(Card::GrizzlyBears, &PARAGON), (copier, &COPY_ABILITY)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let paragon = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, direct_activation(paragon, THREE_COLORS));
    let original = game.state.stack.last().unwrap().id;
    let spell = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, spell, Some(Target::Stack(original)));
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack.last().unwrap().is_copy);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(paragon, CounterKind::PlusOne), 0);
    assert_eq!(stats(&game, paragon), (3, 3));
    pass_pair(&mut game);
    assert_eq!(game.counter_count(paragon, CounterKind::PlusOne), 1);
    assert_eq!(stats(&game, paragon), (4, 4));
}
