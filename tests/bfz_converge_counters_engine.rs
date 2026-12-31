use crate::support::*;
use rustmage_core::{
    cards::{
        authored::{CardExtras, CardRules},
        *,
    },
    engine::*,
};
#[path = "support/bfz_isolation.rs"]
mod isolation;

fn select(game: &mut Game, id: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(id),
        },
    );
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn control_changes_only_if_live_power_is_within_the_cast_color_receipt() {
    const RULES: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[
                Instruction::IfLiveTarget {
                    predicate: LiveTargetPredicate::PowerAtMost(AmountValue::ColorsSpent),
                    skip: 1,
                },
                Instruction::GainControl {
                    subject: Subject::Targets,
                    controller: PlayerSet::Controller,
                },
            ],
        ),
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[(Card::Divination, &RULES)]);
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let spell = spawn(&mut game, player, Card::Divination, Zone::Hand);
    let giant = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    let growth = put(&mut game, enemy, "Giant Growth", Zone::Hand);
    let original = game.snapshot();
    for (payment, respond, controller) in [
        ([0, 3, 0, 0, 0, 0], false, enemy),
        ([1, 1, 0, 0, 0, 1], false, enemy),
        ([1, 1, 1, 0, 0, 0], false, player),
        ([1, 1, 1, 0, 0, 0], true, enemy),
    ] {
        // A target above the threshold remains a legal target at announcement.
        act(&mut game, Action::AnnounceCast { card: spell });
        select(&mut game, giant);
        act(&mut game, Action::PayCosts { payment });
        if respond {
            act(&mut game, Action::Pass);
            cast(&mut game, growth, Some(Target::Card(giant)));
        }
        settle(&mut game);
        assert_eq!(game.object_view(giant).controller, controller);
        game.begin_turn();
        assert_eq!(game.object_view(giant).controller, controller);
        game.restore(&original).unwrap();
    }
}

#[test]
fn crystal_entry_and_activation_use_the_named_counter_and_wire_value() {
    const RULES: CardRules = CardRules {
        effect: Effect::Permanent,
        extras: &CardExtras {
            entry_counter_rules: &[EntryCounterRule {
                guard: StepGuard::Always,
                amount: EntryCounterAmount::ColorsSpentKind(CounterKind::Crystal),
            }],
            ..CardExtras::EMPTY
        },
        activated: &[ActivatedAbility::battlefield(
            ActivationCost {
                remove: Some((Some(CounterKind::Crystal), 1)),
                ..ActivationCost::ZERO
            },
            TargetPlan::Single(TargetSpec::one(TargetRule::CREATURE)),
            &[Instruction::Tap(Subject::Targets)],
        )],
        ..CardRules::EMPTY
    };
    let card = Card::from_name("Hedron Archive").unwrap();
    let _fixture = fixture_rules::activate(&[(card, &RULES)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let source = spawn(&mut game, player, card, Zone::Hand);
    let creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: source });
    act(
        &mut game,
        Action::PayCosts {
            payment: [0, 2, 0, 1, 0, 1],
        },
    );
    settle(&mut game);
    let mut counters = game.object_view(source).counters;
    assert_eq!(counters.get(CounterKind::Crystal), 2);
    counters.add(CounterKind::Isolation, 1);
    let encoded = serde_json::to_value(&counters).unwrap();
    assert_eq!(
        encoded["named"],
        serde_json::json!([["Crystal", 2], ["Isolation", 1]])
    );
    assert_eq!(
        serde_json::from_value::<Counters>(encoded).unwrap(),
        counters
    );

    reject(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Isolation, 1),
        },
    );
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Crystal, 1),
        },
    );
    select(&mut game, creature);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(creature).tapped);
    assert_eq!(
        game.object_view(source).counters.get(CounterKind::Crystal),
        1
    );
}

#[test]
fn isolation_target_limit_uses_actual_counters_and_the_departed_source_witness() {
    const REMOVE: CardRules = CardRules {
        effect: Effect::Creature(3, 3),
        activated: &[ActivatedAbility::battlefield(
            ActivationCost::ZERO,
            TargetPlan::Single(TargetSpec::one(TargetRule::PERMANENT)),
            &[Instruction::RemoveAllCountersFrom(Subject::Targets)],
        )],
        ..CardRules::EMPTY
    };
    let source = Card::from_name("Walking Ballista").unwrap();
    let remover = Card::from_name("Hill Giant").unwrap();
    let _fixture = fixture_rules::activate(&[(source, &isolation::ISOLATION), (remover, &REMOVE)]);
    let player = Player::P0;
    let enemy = player.other();
    for keep_source in [true, false] {
        let mut game = scenario(player);
        let isolation = spawn(&mut game, player, source, Zone::Hand);
        let remove_counters = spawn(&mut game, enemy, remover, Zone::Battlefield);
        let first = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
        let second = put(&mut game, enemy, "Aegis Turtle", Zone::Battlefield);
        let land = put(&mut game, enemy, "Island", Zone::Battlefield);
        put(&mut game, player, "Doubling Season", Zone::Battlefield);
        if keep_source {
            put(&mut game, player, "Glorious Anthem", Zone::Battlefield);
        }
        act(&mut game, Action::AnnounceCast { card: isolation });
        act(&mut game, Action::ChooseX { value: 1 });
        pay(&mut game);
        pass_pair(&mut game);
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |a| matches!(a, Action::PutTrigger { .. }));
        }
        assert!(matches!(game.state.pending, Pending::Targets { .. }));
        let source_view = game.object_view(isolation);
        if keep_source {
            assert_eq!(source_view.counters.get(CounterKind::Isolation), 2);
        } else {
            assert_eq!(source_view.zone, Zone::Graveyard);
        }
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        select(&mut game, first);
        assert!(game.legal_actions().contains(&Action::FinishTargets));
        select(&mut game, second);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(remove_counters),
            },
        );

        if keep_source {
            act(&mut game, Action::Pass);
            act(
                &mut game,
                Action::AnnounceActivate {
                    card: remove_counters,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            select(&mut game, isolation);
            if matches!(game.state.pending, Pending::PayCosts { .. }) {
                pay(&mut game);
            }
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(isolation)
                .counters
                .get(CounterKind::Isolation),
            0
        );
        let destination = if keep_source {
            Zone::Exile
        } else {
            Zone::Battlefield
        };
        assert_eq!(game.object_view(first).zone, destination);
        assert_eq!(game.object_view(second).zone, destination);
    }
}
