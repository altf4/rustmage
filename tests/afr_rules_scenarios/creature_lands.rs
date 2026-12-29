use crate::support::*;
use rustmage as _;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const FORM: AnimationSpec = AnimationSpec {
    artifact: false,
    creature_types: AnimationCreatureTypes::Named(&["Hydra"]),
    base: None,
    keywords: Keywords::NONE,
    duration: AnimationDuration::EndOfTurn,
};
const ANIMATE: ActivatedAbility = ActivatedAbility {
    cost: ActivationCost {
        generic: 1,
        mana_component: true,
        ..ActivationCost::ZERO
    },
    origin: ActivationOrigin::Battlefield,
    guard: ActivationGuard::Always,
    targets: TargetPlan::NONE,
    program: &[
        Instruction::ChangeForm {
            subject: Subject::Source,
            mode: AnimationTypeMode::AddCreature,
            spec: &AnimationSpec {
                base: Some((3, 3)),
                ..FORM
            },
            colors: Some(4),
            base_size: None,
        },
        Instruction::GrantSourceTriggerUntilEndOfTurn(0),
        Instruction::GrantSourceTriggerUntilEndOfTurn(1),
    ],
    sorcery: false,
    once_per_turn: false,
    cycling: false,
    exhaust: false,
};
const TRIGGER_LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ANIMATE],
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::SelfAttacksDefendingPlayer),
            targets: TargetPlan::Single(TargetSpec::one(TargetRule::graveyard(
                0,
                TargetRelation::DefendingPlayer,
            ))),
            program: &[Instruction::EXILE],
        },
        TriggeredAbility {
            condition: TriggerCondition::Granted(&TriggerCondition::Ward),
            targets: TargetPlan::NONE,
            program: &[Instruction::counter_unless_pay::<3>(
                CounterSubject::Related,
            )],
        },
    ],
    ..CardRules::EMPTY
};
const X_LAND: CardRules = CardRules {
    effect: Effect::Land,
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            colored: [0, 0, 0, 0, 1, 0],
            mana_component: true,
            ..ActivationCost::ZERO
        },
        program: &[
            Instruction::ActivationXWithMinimum {
                symbols: 1,
                minimum: 1,
            },
            Instruction::ChangeForm {
                subject: Subject::Source,
                mode: AnimationTypeMode::AddCreature,
                spec: &FORM,
                colors: Some(16),
                base_size: Some(AmountValue::ChosenX),
            },
        ],
        ..ANIMATE
    }],
    ..CardRules::EMPTY
};
fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}
fn animate_twice(g: &mut Game, card: CardId) {
    for _ in 0..2 {
        act(g, activate(card));
        pay(g);
        settle(g);
    }
}
fn put_triggers(g: &mut Game) {
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
}

#[test]
fn reactivation_replaces_the_positive_x_base_and_preserves_land_mana_until_cleanup() {
    let _fixture = fixture_rules::activate(&[(Card::Forest, &X_LAND)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let land = put(&mut g, player, "Forest", Zone::Battlefield);
        for x in [4, 1] {
            act(&mut g, activate(land));
            reject(&mut g, Action::ChooseX { value: 0 });
            act(&mut g, Action::ChooseX { value: x });
            pay(&mut g);
            settle(&mut g);
            let view = g.object_view(land);
            assert_eq!(view.kinds & 3, 3);
            assert_eq!(view.colors, 16);
            assert!(g.has_subtype(land, "Hydra"));
            assert_eq!(stats(&g, land), (i128::from(x), i128::from(x)));
            assert!(
                g.legal_actions()
                    .iter()
                    .any(|a| matches!(a, Action::TapMana { card, .. } if *card == land))
            );
        }
        g.finish_cleanup();
        assert_eq!(g.object_view(land).kinds & 3, 2);
        assert!(!g.has_subtype(land, "Hydra"));
    }
}

#[test]
fn each_animation_grants_an_independent_ward_against_the_opponents_spell() {
    let _fixture = fixture_rules::activate(&[(Card::Island, &TRIGGER_LAND)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let land = put(&mut g, player, "Island", Zone::Battlefield);
        animate_twice(&mut g, land);
        let mut own = g.clone();
        let own_spell = put(&mut own, player, "Unsummon", Zone::Hand);
        cast(&mut own, own_spell, Some(Target::Card(land)));
        assert_eq!(own.state.stack.len(), 1);
        act(&mut g, Action::Pass);
        let bounce = put(&mut g, player.other(), "Unsummon", Zone::Hand);
        cast(&mut g, bounce, Some(Target::Card(land)));
        put_triggers(&mut g);
        assert_eq!(g.state.stack.len(), 3);
        for pay_ward in [true, false] {
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            assert_eq!(
                g.observe(player.other())
                    .resolution_payment
                    .unwrap()
                    .cost
                    .generic,
                3
            );
            if pay_ward {
                choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
            } else {
                act(&mut g, Action::DeclineResolutionMana);
            }
        }
        assert!(g.on_battlefield(land));
        assert_eq!(g.object_view(bounce).zone, Zone::Graveyard);
    }
}

#[test]
fn repeated_attacking_land_grants_target_only_the_original_defenders_graveyard() {
    let _fixture = fixture_rules::activate(&[(Card::Island, &TRIGGER_LAND)]);
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let land = put(&mut g, player, "Island", Zone::Battlefield);
        let own = put(&mut g, player, "Forest", Zone::Graveyard);
        let first = put(&mut g, player.other(), "Forest", Zone::Graveyard);
        let second = put(&mut g, player.other(), "Murder", Zone::Graveyard);
        animate_twice(&mut g, land);
        g.begin_step(Step::BeginCombat);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        act(&mut g, Action::Attack { card: land });
        act(&mut g, Action::FinishAttackers);
        for card in [first, second] {
            put_triggers(&mut g);
            reject(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(own),
                },
            );
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Card(card),
                },
            );
        }
        assert_eq!(g.state.stack.len(), 2);
        g.move_object(second, Zone::Hand);
        settle(&mut g);
        assert_eq!(g.object_view(first).zone, Zone::Exile);
        assert_eq!(g.object_view(second).zone, Zone::Hand);
        assert_eq!(g.object_view(own).zone, Zone::Graveyard);
    }
}
