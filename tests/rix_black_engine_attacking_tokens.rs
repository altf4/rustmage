//! Paid quantities, owned defender choices and exact end-step token cohorts.
use crate::support::*;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::{temporary_tokens::TokenCleanup, *},
};

const ELEMENTAL: Card = Card::from_catalogue_id(10915);

const SUMMON: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[
        TriggeredAbility {
            condition: TriggerCondition::SelfAttacks,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::MayPayGenericX {
                    maximum: None,
                    skip: 1,
                },
                Instruction::CreateTokensThenCleanupScaled {
                    token: ELEMENTAL,
                    amount: AmountValue::ResolutionManaPaid,
                    attacking: true,
                    cleanup: TokenCleanup::NextEndStepExile { ability: 1 },
                },
            ],
        },
        TriggeredAbility {
            condition: TriggerCondition::Reflexive,
            targets: TargetPlan::NONE,
            program: &[
                Instruction::If {
                    guard: StepGuard::Expression {
                        value: StatValue::ControllerLife,
                        minimum: None,
                        maximum: Some(20),
                    },
                    skip: 1,
                },
                Instruction::ExileDelayedBattlefieldObjects,
            ],
        },
    ],
    ..CardRules::EMPTY
};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn paid_scaled_token_cohort_owns_each_defender_and_checks_its_condition_at_cleanup() {
    let carrier = Card::from_name("Bear Cub").unwrap();
    let _rules = fixture_rules::activate(&[(carrier, &SUMMON)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let summoner = spawn(&mut game, player, carrier, Zone::Battlefield);
    let unrelated = spawn(&mut game, player, ELEMENTAL, Zone::Battlefield);
    let mountains = [0, 1].map(|_| put(&mut game, player, "Mountain", Zone::Battlefield));
    let walker = put(
        &mut game,
        player.other(),
        "Ugin, the Ineffable",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let walker_ref = game.object_ref(walker);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: summoner });
    act(&mut game, Action::FinishAttackers);
    for card in mountains {
        act(&mut game, Action::TapMana { card });
    }
    pass_pair(&mut game);

    let mut declined = game.clone();
    act(&mut declined, Action::DeclineResolutionMana);
    assert_eq!(
        declined.controlled_token_ids(player).collect::<Vec<_>>(),
        [unrelated]
    );

    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 2, 0, 0],
        },
    );
    let to_player = Action::ChooseEntryAttackingDefender {
        defender: CombatDefender::Player(player.other()),
    };
    let to_walker = Action::ChooseEntryAttackingDefender {
        defender: CombatDefender::Planeswalker(walker_ref),
    };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|a| *a == to_player)
        .unwrap();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, to_player.clone());
    assert_eq!(game.snapshot(), indexed.snapshot());
    act(&mut game, to_walker.clone());
    indexed.restore(&saved).unwrap();
    act(&mut indexed, to_walker);
    act(&mut indexed, to_player);

    let matched: Vec<_> = game
        .controlled_token_ids(player)
        .filter(|&token| token != unrelated)
        .collect();
    assert_eq!(matched.len(), 2);
    for id in &matched {
        assert!(game.object_view(*id).tapped);
        assert!(
            game.state
                .attackers
                .iter()
                .any(|attacker| attacker.card == *id)
        );
    }
    assert_ne!(game.state.attackers, indexed.state.attackers);

    game.move_object(summoner, Zone::Graveyard);
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    let mut kept = game.clone();
    kept.gain_life(player, 1);
    settle(&mut kept);
    settle(&mut game);
    assert_eq!(
        game.controlled_token_ids(player).collect::<Vec<_>>(),
        [unrelated]
    );
    assert_eq!(kept.controlled_token_ids(player).count(), 3);
}
