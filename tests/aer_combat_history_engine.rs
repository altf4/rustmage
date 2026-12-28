//! End-of-combat qualification and exact last-known source counters.
use crate::support::*;
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const DRAGSTER: CardRules = CardRules {
    effect: Effect::Creature(4, 4),
    triggers: &[TriggeredAbility {
        condition: TriggerCondition::AtStep {
            step: TriggerStep::EndCombat,
            relation: CastRelation::Any,
            guard: StepGuard::SourceDeclaredAttackOrBlockThisCombat,
        },
        targets: TargetPlan::NONE,
        program: &[
            Instruction::PutCounters {
                subject: Subject::Source,
                kind: CounterKind::Velocity,
                amount: 1,
            },
            Instruction::IfAmountAtLeast {
                value: AmountValue::SourceCounterQuantity(CounterKind::Velocity),
                minimum: 2,
                skip: 2,
            },
            Instruction::SacrificeSource,
            Instruction::Draw(PlayerSet::Controller, 2),
        ],
    }],
    ..CardRules::EMPTY
};

const MORE_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

fn reach(game: &mut Game, condition: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if condition(game) {
            return;
        }
        match &game.state.pending {
            Pending::Priority => act(game, Action::Pass),
            Pending::Damage => {
                let range = game.damage_assignment_range().unwrap();
                act(
                    game,
                    Action::AssignDamage {
                        target: range.target,
                        amount: range.maximum,
                    },
                );
            }
            other => panic!("unexpected combat checkpoint {other:?}"),
        }
    }
    panic!("end-of-combat checkpoint not reached");
}

fn finish_combat(game: &mut Game, attacker: CardId, blocker: Option<CardId>) {
    reach(game, |g| g.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    reach(game, |g| g.state.pending == Pending::Blockers);
    if let Some(blocker) = blocker {
        act(game, Action::Block { attacker, blocker });
    }
    act(game, Action::FinishBlockers);
    reach(game, |g| {
        g.state.pending == Pending::Priority && g.state.step == Step::EndCombat
    });
}

fn velocity(game: &Game, card: CardId) -> u64 {
    game.object_view(card).counters.get(CounterKind::Velocity)
}

#[test]
fn a_declared_block_qualifies_only_its_own_combat_even_on_an_opponents_turn() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let definition = Card::from_name("Hill Giant").unwrap();
    let schedule = Card::from_name("Divination").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &DRAGSTER), (schedule, &MORE_COMBAT)]);
    let mut game = scenario(attacker);
    let first = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, attacker, "Runeclaw Bear", Zone::Battlefield);
    let blocker = spawn(&mut game, defender, definition, Zone::Battlefield);
    let schedule = spawn(&mut game, attacker, schedule, Zone::Hand);
    cast(&mut game, schedule, None);
    settle(&mut game);

    finish_combat(&mut game, first, Some(blocker));
    settle(&mut game);
    assert_eq!(velocity(&game, blocker), 1);
    finish_combat(&mut game, other, None);
    assert!(game.state.stack.is_empty());
    assert_eq!(velocity(&game, blocker), 1);
}

#[test]
fn a_departing_source_uses_its_exact_last_velocity_and_draws_without_a_sacrifice() {
    let attacker = Player::P0;
    let defender = attacker.other();
    let definition = Card::from_name("Hill Giant").unwrap();
    let _fixture = fixture_rules::activate(&[(definition, &DRAGSTER)]);
    for count in [1, 2] {
        let mut game = scenario(attacker);
        let attacking = put(&mut game, attacker, "Grizzly Bears", Zone::Battlefield);
        let blocker = spawn(&mut game, defender, definition, Zone::Battlefield);
        let bounce = put(&mut game, attacker, "Unsummon", Zone::Hand);
        let land = put(&mut game, attacker, "Island", Zone::Battlefield);
        game.add_counter(blocker, CounterKind::Velocity, count);
        finish_combat(&mut game, attacking, Some(blocker));
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(velocity(&game, blocker), count);
        choose(
            &mut game,
            |action| matches!(action, Action::TapMana { card, .. } if *card == land),
        );
        cast(&mut game, bounce, Some(Target::Card(blocker)));
        settle(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Hand);
        assert_eq!(
            game.state.players[defender.index()].cards_drawn_this_turn,
            if count == 2 { 2 } else { 0 }
        );
    }
}
