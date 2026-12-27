use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const COST: ManaCost = ManaCost {
    colored: [1, 2, 0, 0, 0, 0],
    generic: 1,
};
const PAY: CardRules = CardRules {
    effect: Effect::Creature(2, 2),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::End,
            relation: CastRelation::You,
            guard: StepGuard::Always,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::MayPayManaPlusX {
                cost: COST,
                skip: 3,
            },
            Instruction::GainLifeScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
            Instruction::DrawScaled(PlayerSet::Controller, AmountValue::ResolutionManaPaid),
            Instruction::GainLife(PlayerSet::Controller, 1),
        ],
    }],
    ..CardRules::EMPTY
};

fn variable_payment(pool: Mana) -> Game {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut game, player, "Island", Zone::Library);
    }
    game.state.players[player.index()].mana = pool;
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    game
}

#[test]
fn fixed_mana_plus_x_charges_base_and_uses_only_the_paid_x() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PAY)]);
    let actor = Player::P0;
    let mut game = variable_payment([1, 2, 0, 0, 0, 4]);
    let life = game.state.players[actor.index()].life;
    let original = game.snapshot();
    assert_eq!(game.x_choice().unwrap().intervals[0].maximum, 3);
    assert!(game.observe(actor.other()).x_choice.is_none());
    reject(&mut game, Action::ChooseX { value: 4 });

    let declaration = Action::ChooseX { value: 2 };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == declaration)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(actor, game.revision(), index).unwrap();
    act(&mut game, declaration);
    assert_eq!(game.snapshot(), indexed.snapshot());
    assert_eq!(
        game.observe(actor).resolution_payment.unwrap().cost.generic,
        3
    );
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [1, 1, 0, 0, 0, 4],
        },
    );
    act(&mut indexed, Action::DeclineResolutionMana);
    assert_eq!(
        indexed.state.players[actor.index()].mana,
        [1, 2, 0, 0, 0, 4]
    );
    assert_eq!(indexed.state.players[actor.index()].life, life);
    assert_eq!(indexed.hand_count(actor), 0);

    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [1, 2, 0, 0, 0, 3],
        },
    );
    assert_eq!(game.state.players[actor.index()].life, life + 3);
    assert_eq!(game.state.players[actor.index()].mana, [0, 0, 0, 0, 0, 1]);
    assert_eq!(game.hand_count(actor), 2);
    assert!(game.state.stack.is_empty() && game.state.resolving.is_none());

    indexed.restore(&original).unwrap();
    act(&mut indexed, Action::ChooseX { value: 0 });
    assert_eq!(
        indexed.observe(actor).resolution_payment.unwrap().cost,
        COST
    );
    assert_eq!(indexed.state.players[actor.index()].life, life);
    act(
        &mut indexed,
        Action::PayResolutionMana {
            payment: [1, 2, 0, 0, 0, 1],
        },
    );
    assert_eq!(indexed.state.players[actor.index()].life, life + 1);
    assert_eq!(indexed.hand_count(actor), 0);
}

#[test]
fn fixed_mana_plus_x_does_not_offer_unfundable_zero() {
    let _rules = fixture_rules::activate(&[(Card::GrizzlyBears, &PAY)]);
    let actor = Player::P0;
    let mut game = variable_payment([0, 2, 0, 0, 0, 20]);
    let life = game.state.players[actor.index()].life;
    assert!(game.x_choice().unwrap().intervals.is_empty());
    reject(&mut game, Action::ChooseX { value: 0 });
    act(&mut game, Action::DeclineResolutionMana);
    assert_eq!(game.state.players[actor.index()].life, life);
    assert_eq!(game.hand_count(actor), 0);
    assert!(game.state.resolving.is_none());
}
