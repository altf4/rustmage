use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const GUARDS: CardRules = CardRules {
    effect: Effect::Creature(1, 4),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::BeginCombat,
                relation: CastRelation::You,
                guard: StepGuard::Threshold {
                    value: StepValue::ControlledCreaturesWithToughnessGreaterThanPower,
                    minimum: Some(3),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 4)],
        },
        TriggeredAbility {
            condition: TriggerCondition::AtStep {
                step: TriggerStep::End,
                relation: CastRelation::You,
                guard: StepGuard::Threshold {
                    value: StepValue::CardsDiscardedThisTurn,
                    minimum: Some(1),
                    maximum: None,
                },
            },
            targets: TargetPlan::NONE,
            program: &[Instruction::GainLife(PlayerSet::Controller, 2)],
        },
    ],
    activated: &[ActivatedAbility {
        cost: ActivationCost {
            generic: 1,
            mana_component: true,
            additional: Some(AdditionalCost {
                kind: EffectChoiceKind::Sacrifice,
                filter: SacrificeFilter {
                    kinds: 1,
                    other: true,
                    source_only: false,
                    nonland: false,
                    tokens: None,
                    subtype: None,
                    keywords: Keywords::NONE,
                    artifact_enchantment_or_token: false,
                },
            }),
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::LoseLifeScaled(
            PlayerSet::Opponent,
            AmountValue::SacrificedToughness,
        )],
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        sorcery: false,
        once_per_turn: false,
        cycling: false,
        exhaust: false,
    }],
    ..CardRules::EMPTY
};
const WALL: CardRules = CardRules {
    effect: Effect::Creature(1, 3),
    ..CardRules::EMPTY
};

#[test]
fn combat_threshold_rechecks_the_three_live_comparisons_and_sacrifice_captures_toughness() {
    let _rules = fixture_rules::activate(&[
        (Card::GoblinPiker, &GUARDS),
        (Card::from_name("Bear Cub").unwrap(), &WALL),
    ]);
    let p = Player::P1;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    let victim = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.state.objects[victim as usize].counters.plus_one = 2;
    put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let mut short = game.clone();
    act(&mut short, Action::Pass);
    act(&mut short, Action::Pass);
    assert!(short.state.stack.is_empty());
    put(&mut game, p, "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);
    let mut unchanged = game.clone();
    settle(&mut unchanged);
    assert_eq!(unchanged.state.players[p.index()].life, 24);

    game.state.players[p.index()].mana[5] = 1;
    act(
        &mut game,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let object = game.object_ref(victim);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if game.state.announcing.is_some() {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.other().index()].life, 15);
    assert_eq!(game.state.players[p.index()].life, 20);
}

#[test]
fn the_current_controllers_own_discard_history_gates_the_end_step() {
    let _rules = fixture_rules::activate(&[(Card::GoblinPiker, &GUARDS)]);
    let p = Player::P1;
    let mut game = scenario(p);
    put(&mut game, p, "Goblin Piker", Zone::Battlefield);
    game.state.step = Step::Main2;
    game.state.players[p.other().index()].cards_discarded_this_turn = 1;
    let mut other_only = game.clone();
    act(&mut other_only, Action::Pass);
    act(&mut other_only, Action::Pass);
    assert!(other_only.state.stack.is_empty());
    game.state.players[p.index()].cards_discarded_this_turn = 1;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].life, 22);
}
