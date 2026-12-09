//! Historical artifact arrivals and named counter events survive their sources.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const CHARGE_EVENT: StatValue =
    StatValue::NamedCounterRemovedOrPermanentSentToGraveyard(CounterKind::Charge);
const ARTIFACT_TARGET: TargetPlan = TargetPlan::Single(TargetSpec::one(TargetRule::Object {
    zone: TargetZone::Battlefield,
    kinds: 16,
    relation: -1,
    other: false,
    nonland: false,
    tapped: false,
    min_mana: 0,
    max_mana: u32::MAX,
}));
const PAYOFF: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Expression {
                value: StatValue::ArtifactEntriesThisTurn,
                minimum: Some(3),
                maximum: None,
            },
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 3)],
    }],
    ..CardRules::EMPTY
};
const TWO_FOOD: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::CreateTokens {
            token: Card(5246), // Food
            amount: 2,
            tapped: false,
        }],
    ),
    ..CardRules::EMPTY
};
const DESTROY: CardRules = CardRules {
    effect: Effect::Spell(ARTIFACT_TARGET, &[Instruction::Destroy]),
    ..CardRules::EMPTY
};
const REMOVE: CardRules = CardRules {
    effect: Effect::Spell(ARTIFACT_TARGET, &[Instruction::RemoveAllCounters]),
    ..CardRules::EMPTY
};
const SPEND: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            remove: Some((Some(CounterKind::Charge), 1)),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};
const OBSERVER: CardRules = CardRules {
    effect: Effect::Permanent,
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::StatAtLeast {
            value: CHARGE_EVENT,
            minimum: 1,
        },
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            tap: true,
            generic: 2,
            mana_component: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn announce_activation(card: CardId, payment: Counters) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: payment,
    }
}

fn entries(game: &Game, card: CardId, player: Player) -> i128 {
    game.stat_value(
        StatValue::ArtifactEntriesThisTurn,
        game.object_ref(card),
        player,
    )
}

fn advance_turn(game: &mut Game) {
    let turn = game.state.turn;
    for _ in 0..14 {
        if game.state.turn > turn {
            return;
        }
        act(game, Action::Pass);
    }
    panic!("turn did not advance");
}

#[test]
fn artifact_count_includes_simultaneous_tokens_and_departed_entrants() {
    let _rules = fixture_rules::activate(&[
        (Card::Divination, &TWO_FOOD),
        (Card::GrizzlyBears, &PAYOFF),
        (Card::Shock, &DESTROY),
    ]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        // A battlefield fixture is not an actual current-turn entry.
        put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let create = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, create, None);
        settle(&mut game);

        let observer = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        cast(&mut game, observer, None);
        settle(&mut game);
        assert_eq!(entries(&game, observer, player), 2);
        assert_eq!(entries(&game, observer, player.other()), 0);
        let mut below = game.clone();
        below.begin_step(Step::End);
        below.prepare_triggers();
        settle(&mut below);
        assert_eq!(below.state.players[player.index()].life, 20);

        let third = put(&mut game, player, "Swiftfoot Boots", Zone::Hand);
        cast(&mut game, third, None);
        settle(&mut game);
        let destroy = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, destroy, Some(Target::Card(third)));
        settle(&mut game);
        assert_eq!(game.object_view(third).zone, Zone::Graveyard);
        assert_eq!(entries(&game, observer, player), 3);

        game.begin_step(Step::End);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, 23);
        advance_turn(&mut game);
        assert_eq!(entries(&game, observer, player), 0);
    }
}

#[test]
fn named_counter_removal_uses_the_bearers_controller_and_owned_history() {
    let _rules = fixture_rules::activate(&[
        (named("Soul-Guide Lantern"), &OBSERVER),
        (named("Swiftfoot Boots"), &SPEND),
        (Card::Shock, &REMOVE),
    ]);
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        let your_bearer = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
        let their_bearer = put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
        game.set_counters(your_bearer, Counters::of(CounterKind::Charge, 1));
        game.set_counters(
            their_bearer,
            Counters::of(CounterKind::Charge, 2).with(CounterKind::Time, 1),
        );

        let remove = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, remove, Some(Target::Card(their_bearer)));
        settle(&mut game);
        assert_eq!(game.counter_count(their_bearer, CounterKind::Charge), 0);
        let source = put(&mut game, player, "Soul-Guide Lantern", Zone::Battlefield);
        let other_source = put(&mut game, opponent, "Soul-Guide Lantern", Zone::Battlefield);
        let announce = announce_activation(source, Counters::default());
        reject(&mut game, announce.clone());
        act(&mut game, Action::Pass);
        assert!(
            game.legal_actions()
                .contains(&announce_activation(other_source, Counters::default()))
        );

        // Start a fresh priority window for the controlled counter cost.
        game.begin_step(Step::Main2);
        game.give_priority();
        let before = game.snapshot();
        let spend = announce_activation(your_bearer, Counters::of(CounterKind::Charge, 1));
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == spend)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, spend);
        if matches!(game.state.pending, Pending::PayCosts { .. }) {
            pay(&mut game);
            pay(&mut indexed);
        }
        settle(&mut game);
        settle(&mut indexed);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.legal_actions().contains(&announce));
        indexed.restore(&before).unwrap();
        reject(&mut indexed, announce);
    }
}

#[test]
fn named_counter_graveyard_history_uses_actual_destination_and_any_controller() {
    let _rules = fixture_rules::activate(&[
        (named("Soul-Guide Lantern"), &OBSERVER),
        (Card::Shock, &DESTROY),
    ]);
    for graveyard in [false, true] {
        let player = Player::P0;
        let opponent = player.other();
        let mut game = scenario(player);
        if !graveyard {
            put(&mut game, player, "Rest in Peace", Zone::Battlefield);
        }
        let artifact = put(&mut game, opponent, "Swiftfoot Boots", Zone::Battlefield);
        game.set_counters(artifact, Counters::of(CounterKind::Charge, 1));
        let destroy = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, destroy, Some(Target::Card(artifact)));
        settle(&mut game);
        assert_eq!(
            game.object_view(artifact).zone,
            if graveyard {
                Zone::Graveyard
            } else {
                Zone::Exile
            }
        );
        let source = put(&mut game, player, "Soul-Guide Lantern", Zone::Battlefield);
        let announce = announce_activation(source, Counters::default());
        if graveyard {
            act(&mut game, announce.clone());
            pay(&mut game);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].life, 22);
            game.begin_step(Step::End);
            advance_turn(&mut game);
            // Read both players without needing to change active seat or manually untap.
            assert_eq!(
                game.stat_value(CHARGE_EVENT, game.object_ref(source), player),
                0
            );
            assert_eq!(
                game.stat_value(CHARGE_EVENT, game.object_ref(source), opponent),
                0
            );
        } else {
            reject(&mut game, announce);
        }
    }
}
