//! Player poison replacement order and its turn-long prohibition.
use crate::support::*;
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::replacements::ResumeMode;
use rustmage_core::{cards::*, engine::*};

const LIMIT: ReplacementSpec = ReplacementSpec::FirstPoisonCountersToController;
const DOUBLE: ReplacementSpec = ReplacementSpec::PlayerCounters {
    kind: PlayerCounterKind::Poison,
    relation: CastRelation::Opponent,
    placed_by: None,
    effects_only: false,
    factor: 2,
    add: 0,
};
const ZERO: ReplacementSpec = ReplacementSpec::PlayerCounters {
    kind: PlayerCounterKind::Poison,
    relation: CastRelation::Opponent,
    placed_by: None,
    effects_only: false,
    factor: 0,
    add: 0,
};

const LIMIT_RULES: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, LIMIT)],
    }],
    extras: &CardExtras {
        replacement_effects: &[LIMIT],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const DOUBLE_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, DOUBLE)],
    }],
    extras: &CardExtras {
        replacement_effects: &[DOUBLE],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const ZERO_RULES: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::Replacement(0, ZERO)],
    }],
    extras: &CardExtras {
        replacement_effects: &[ZERO],
        ..CardExtras::EMPTY
    },
    ..CardRules::EMPTY
};
const PROLIFERATE_RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::Proliferate(AmountValue::Fixed(1))],
    ),
    ..CardRules::EMPTY
};
const DUPLICATE_POISON: PlayerCounterSplit = PlayerCounterSplit {
    to_opponent: false,
    kind: None,
    factor: 1,
    add: 0,
};
const SPLIT_RULES: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::PutPlayerCountersWithSelf {
            players: PlayerSet::Opponent,
            kind: PlayerCounterKind::Poison,
            amount: 3,
            effects: &[SelfPlayerCounterTemplate {
                factor: 1,
                add: 0,
                redirect_to_opponent: false,
                redirect_kind: None,
                split: &[DUPLICATE_POISON, DUPLICATE_POISON],
            }],
        }],
    ),
    ..CardRules::EMPTY
};

fn poison(game: &Game, player: Player) -> u64 {
    game.state.players[player.index()].player_counter(PlayerCounterKind::Poison)
}

fn prohibited(game: &Game, player: Player) -> bool {
    game.observe(player).players[player.index()].poison_counters_prohibited_until_cleanup
}

fn replacement(game: &Game, source: CardId) -> Action {
    Action::ChooseReplacement {
        source: game.object_ref(source),
        ability: 0,
    }
}

fn poison_combat_result(game: &mut Game, player: Player, amount: u64) {
    // The scheduler receives one aggregate per affected player for combat
    // damage, even when more than one creature with toxic dealt damage.
    let mut amounts = [[0; 5]; 2];
    amounts[player.index()][PlayerCounterKind::Poison.index()] = amount;
    game.effect_counters_by(
        Vec::new(),
        Some(player.other()),
        amounts,
        false,
        None,
        ResumeMode::Pending,
    );
    game.advance_replacements(false);
}

#[test]
fn affected_player_orders_the_limit_and_doubling_for_aggregate_combat_poison() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LIMIT_RULES),
        (Card::from_name("Swiftfoot Boots").unwrap(), &DOUBLE_RULES),
    ]);
    for active in [Player::P0, Player::P1] {
        let affected = active.other();
        let mut game = scenario(active);
        let limit = put(&mut game, affected, "Grizzly Bears", Zone::Battlefield);
        let double = put(&mut game, active, "Swiftfoot Boots", Zone::Battlefield);
        poison_combat_result(&mut game, affected, 4);
        assert_eq!(game.actor(), Some(affected));
        assert_eq!(poison(&game, affected), 0);
        assert!(!prohibited(&game, affected));
        assert_eq!(
            game.observe(active)
                .replacement_choice
                .unwrap()
                .player_counters
                .unwrap()
                .amount,
            4
        );
        let limit_first = replacement(&game, limit);
        let double_first = replacement(&game, double);
        let checkpoint = game.snapshot();
        let revision = game.revision();
        let index = game
            .legal_actions()
            .iter()
            .position(|action| action == &limit_first)
            .unwrap();
        assert!(game.legal_actions().contains(&double_first));
        assert_eq!(
            game.apply(active, limit_first.clone()),
            Err(Error::WrongActor)
        );
        assert_eq!(game.snapshot(), checkpoint);

        let mut raw = game.clone();
        act(&mut raw, limit_first);
        game.apply_index(affected, revision, index).unwrap();
        assert_eq!(game.snapshot(), raw.snapshot());
        assert_eq!(poison(&game, affected), 2);
        assert!(prohibited(&game, affected));
        assert!(!prohibited(&game, active));

        raw.restore(&checkpoint).unwrap();
        assert_eq!(
            raw.apply_index(affected, revision, index),
            Err(Error::StaleRevision)
        );
        act(&mut raw, double_first);
        assert_eq!(poison(&raw, affected), 1);
        assert!(prohibited(&raw, affected));

        game.move_object(limit, Zone::Exile);
        poison_combat_result(&mut game, affected, 3);
        assert_eq!(game.state.pending, Pending::Priority);
        assert_eq!(poison(&game, affected), 2);
        assert!(game.player_counters_prohibited(affected, PlayerCounterKind::Poison));
        assert!(!game.player_counters_prohibited(affected, PlayerCounterKind::Energy));

        game.begin_step(Step::End);
        game.give_priority();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert!(!prohibited(&game, affected));
        poison_combat_result(&mut game, affected, 1);
        assert_eq!(poison(&game, affected), 4);
    }
}

#[test]
fn proliferate_still_adds_other_counters_after_the_player_poison_limit() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LIMIT_RULES),
        (Card::Divination, &PROLIFERATE_RULES),
    ]);
    let active = Player::P0;
    let affected = active.other();
    let mut game = scenario(active);
    let limit = put(&mut game, affected, "Grizzly Bears", Zone::Battlefield);
    let permanent = put(&mut game, active, "Swiftfoot Boots", Zone::Battlefield);
    game.add_counter(permanent, CounterKind::Charge, 1);
    game.state.players[affected.index()].poison_counters = 1;
    game.state.players[affected.index()].add_player_counter(PlayerCounterKind::Energy, 1);

    for charge_counters in [2, 3] {
        let spell = put(&mut game, active, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        act(&mut game, Action::ProliferatePlayer { player: affected });
        let object = game.object_ref(permanent);
        act(&mut game, Action::ProliferatePermanent { object });
        act(&mut game, Action::FinishProliferate);
        assert_eq!(poison(&game, affected), 2);
        assert!(prohibited(&game, affected));

        assert_eq!(
            game.counter_count(permanent, CounterKind::Charge),
            charge_counters
        );
        if charge_counters == 2 {
            let exact = game.object_ref(limit);
            game.remove_abilities_exact(&[exact], exact, affected, AnimationDuration::Permanent);
        }
    }
    assert_eq!(
        game.state.players[affected.index()].player_counter(PlayerCounterKind::Energy),
        3
    );
    assert_eq!(game.counter_count(permanent, CounterKind::Charge), 3);
}

#[test]
fn only_the_first_distinct_poison_event_from_a_split_can_be_replaced() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LIMIT_RULES),
        (Card::Divination, &SPLIT_RULES),
    ]);
    let active = Player::P0;
    let affected = active.other();
    let mut game = scenario(active);
    put(&mut game, affected, "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, active, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(poison(&game, affected), 1);
    assert!(prohibited(&game, affected));
}

#[test]
fn poison_limit_latches_when_applied_even_if_a_later_effect_removes_the_receipt() {
    let _rules = fixture_rules::activate(&[
        (Card::GrizzlyBears, &LIMIT_RULES),
        (Card::from_name("Swiftfoot Boots").unwrap(), &ZERO_RULES),
    ]);
    let active = Player::P0;
    let affected = active.other();
    let mut game = scenario(active);
    let limit = put(&mut game, affected, "Grizzly Bears", Zone::Battlefield);
    let prevent = put(&mut game, active, "Swiftfoot Boots", Zone::Battlefield);
    poison_combat_result(&mut game, affected, 4);
    let limit_first = replacement(&game, limit);
    let prevent_first = replacement(&game, prevent);
    let mut prevented = game.clone();
    act(&mut game, limit_first);
    act(&mut prevented, prevent_first);
    assert_eq!(poison(&game, affected), 0);
    assert_eq!(poison(&prevented, affected), 0);
    assert!(prohibited(&game, affected));
    assert!(!prohibited(&prevented, affected));

    for branch in [&mut game, &mut prevented] {
        branch.move_object(prevent, Zone::Exile);
        poison_combat_result(branch, affected, 1);
    }
    assert_eq!(poison(&game, affected), 0);
    assert_eq!(poison(&prevented, affected), 1);
    assert!(prohibited(&prevented, affected));
}
