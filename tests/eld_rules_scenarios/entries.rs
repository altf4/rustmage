//! Prospective entry replacements in the committed and payment worlds.
use crate::{eld::branch, support::*};
use rustmage_core::cards::authored::{CardExtras, CardRules};
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const GOAL: FundingGoal = FundingGoal {
    actor: P,
    required: [0; 6],
    generic: 0,
    reserve: None,
    source: None,
};

#[test]
fn a_single_color_meets_the_threshold_once_only_in_the_actual_spend() {
    const RULES: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        extras: &CardExtras {
            entry_counter_rules: &[
                EntryCounterRule {
                    guard: StepGuard::Always,
                    amount: EntryCounterAmount::CastPayment(EntryPaymentCount::AtLeastOfColor {
                        color: None,
                        minimum: 3,
                        counters: 1,
                    }),
                },
                EntryCounterRule {
                    guard: StepGuard::Always,
                    amount: EntryCounterAmount::CastPayment(EntryPaymentCount::AtLeastOfColor {
                        color: Some(ChoiceColor::White),
                        minimum: 3,
                        counters: 2,
                    }),
                },
            ],
            ..CardExtras::EMPTY
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEntersSameColorManaSpent(3),
            targets: TargetPlan::NONE,
            program: &[Instruction::Draw(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let golem = Card::from_name("Meteor Golem").unwrap();
    let _rules = fixture_rules::activate(&[(golem, &RULES)]);
    for (payment, counters, draws) in [
        (Some([3, 0, 0, 0, 3, 1]), 3, 1),
        (Some([2, 0, 0, 0, 3, 2]), 1, 1),
        (Some([2, 2, 1, 0, 2, 0]), 0, 0),
        (Some([0, 0, 0, 0, 0, 7]), 0, 0),
        (None, 0, 0),
    ] {
        let mut game = scenario(P);
        let id = spawn(&mut game, P, golem, Zone::Hand);
        if let Some(payment) = payment {
            branch(
                &mut game,
                Action::Cast {
                    card: id,
                    target: None,
                    payment,
                },
            );
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
        } else {
            game.move_object(id, Zone::Battlefield);
            game.prepare_triggers();
        }
        assert_eq!(game.object_view(id).counters.plus_one, counters);
        assert_eq!(game.state.stack.len(), draws);
        game.move_object(id, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.state.players[0].cards_drawn_this_turn, draws as u64);
    }
}

#[test]
fn other_lands_of_the_right_subtype_are_counted_before_the_entire_batch() {
    const RULES: CardRules = CardRules {
        effect: Effect::Land,
        entry: EntryTapped::UnlessControlsSubtypeCount {
            subtype: "Island",
            minimum: 3,
        },
        triggers: &[TriggeredAbility {
            condition: TriggerCondition::SelfEntersUntapped,
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 1)],
        }],
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[(Card::Island, &RULES)]);
    for count in [2, 3, 4] {
        let mut game = scenario(P);
        for _ in 0..count {
            spawn(&mut game, P, Card::Island, Zone::Battlefield);
        }
        spawn(&mut game, P.other(), Card::Island, Zone::Battlefield);
        spawn(&mut game, P, Card::Forest, Zone::Battlefield);
        let land = spawn(&mut game, P, Card::Island, Zone::Hand);
        let movement = game.entry_move(land, Zone::Battlefield, false);
        let world = FundingState::from_game(&game, &GOAL);
        assert_eq!(world.entry_tapped(&movement), count < 3);
        if count == 2 {
            let mut batch = game.clone();
            let other = spawn(&mut batch, P, Card::Island, Zone::Hand);
            batch.stage_entries(
                vec![movement, batch.entry_move(other, Zone::Battlefield, false)],
                None,
            );
            assert!(batch.object_view(land).tapped);
            assert!(batch.object_view(other).tapped);
        }
        branch(&mut game, Action::PlayLand { card: land });
        assert_eq!(game.object_view(land).tapped, count < 3);
        settle(&mut game);
        assert_eq!(game.state.players[0].life, if count < 3 { 20 } else { 21 });
    }
}

const PROVIDER: CardRules = CardRules {
    effect: Effect::Permanent,
    static_groups: &[
        StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::ControlledAdventureCreatureEntryCounter],
        },
        StaticAbilityGroup {
            line: 1,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::OtherControlledNonHumanEntryCounter],
        },
    ],
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::SpellCast {
            relation: CastRelation::You,
            filter: CastFilter::CreatureAdventure,
            ordinal: None,
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::Draw(PlayerSet::Controller, 1)],
    }],
    ..CardRules::EMPTY
};

#[test]
fn creature_with_an_adventure_is_distinct_from_its_inset_and_an_enchantment() {
    let card = Card::from_name("Soul-Guide Lantern").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PROVIDER)]);
    let mut game = scenario(P);
    spawn(&mut game, P, card, Zone::Battlefield);
    let familiar = put(&mut game, P, "Frolicking Familiar", Zone::Hand);
    branch(&mut game, Action::AnnounceAdventure { card: familiar });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(P.other()),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(familiar).zone, Zone::Exile);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 0);
    branch(&mut game, Action::AnnounceExile { card: familiar });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(familiar).counters.plus_one, 2);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
    let enchantment = put(&mut game, P, "Virtue of Loyalty", Zone::Hand);
    cast(&mut game, enchantment, None);
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).counters.plus_one, 0);
    assert_eq!(game.state.players[0].cards_drawn_this_turn, 1);
}

#[test]
fn prospective_characteristics_gate_entry_counters_in_both_worlds() {
    let card = Card::from_name("Soul-Guide Lantern").unwrap();
    let _rules = fixture_rules::activate(&[(card, &PROVIDER)]);
    for (player, name, expected) in [
        (P, "Frolicking Familiar", 2),
        (P, "Grizzly Bears", 1),
        (P, "Changeling Wayfinder", 0),
        (P.other(), "Frolicking Familiar", 0),
    ] {
        let mut game = scenario(P);
        spawn(&mut game, P, card, Zone::Battlefield);
        let entrant = put(&mut game, player, name, Zone::Hand);
        let movement = game.entry_move(entrant, Zone::Battlefield, false);
        let world = FundingState::from_game(&game, &GOAL);
        assert!(
            world.visit_entry_moves(vec![movement], true, None, &mut |next| {
                let view =
                    characteristic_query::CharacteristicQuery::in_world(next).object_view(entrant);
                assert_eq!(view.counters.plus_one, expected, "{name}");
                true
            })
        );
        assert_eq!(game.object_view(entrant).zone, Zone::Hand);
        game.stage_entries(
            vec![game.entry_move(entrant, Zone::Battlefield, false)],
            None,
        );
        assert_eq!(
            game.object_view(entrant).counters.plus_one,
            expected,
            "{name}"
        );
    }
}
