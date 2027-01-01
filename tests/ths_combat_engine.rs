//! Turn-wide requirements and live combat restrictions.
use crate::{forks::branch, support::*};
use rustmage as _;
use rustmage_core::{
    cards::{authored::CardRules, *},
    engine::*,
};

const P: Player = Player::P0;
const Q: Player = Player::P1;

const MORE_COMBAT: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::NONE,
        &[Instruction::AdditionalCombatsAfterCurrentMain(1)],
    ),
    ..CardRules::EMPTY
};

fn reach(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..48 {
        if goal(game) {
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
            other => panic!("unexpected combat decision {other:?}"),
        }
    }
    panic!("combat checkpoint not reached");
}

fn schedule(game: &mut Game) {
    let spell = put(game, P, "Divination", Zone::Hand);
    cast(game, spell, None);
    settle(game);
}

#[test]
fn attack_this_turn_is_satisfied_by_an_earlier_declaration_but_not_by_another_creature() {
    let _fixture = fixture_rules::activate(&[(Card::Divination, &MORE_COMBAT)]);
    for late in [false, true] {
        let mut g = scenario(P);
        let angel = put(&mut g, P, "Serra Angel", Zone::Battlefield);
        let threats = put(&mut g, Q, "Imaginary Threats", Zone::Hand);
        schedule(&mut g);
        let require = |game: &mut Game| {
            act(game, Action::Pass);
            game.state.players[Q.index()].mana = [0, 2, 0, 0, 0, 2];
            cast(game, threats, Some(Target::Player(P)));
            settle(game);
        };
        if !late {
            require(&mut g);
        }
        reach(&mut g, |g| g.state.pending == Pending::Attackers);
        if !late {
            reject(&mut g, Action::FinishAttackers);
        }
        act(&mut g, Action::Attack { card: angel });
        act(&mut g, Action::FinishAttackers);
        reach(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::FinishBlockers);
        reach(&mut g, |g| g.state.step == Step::EndCombat);
        if late {
            require(&mut g);
        }
        let new = put(&mut g, P, "Raging Goblin", Zone::Battlefield);
        g.state.objects[new as usize].summoning_sick = true;
        reach(&mut g, |g| g.state.pending == Pending::Attackers);
        assert!(!g.object_view(angel).tapped);
        reject(&mut g, Action::FinishAttackers);
        act(&mut g, Action::Attack { card: new });
        branch(&mut g, Action::FinishAttackers);
        assert_eq!(g.state.attackers.len(), 1);
        assert_eq!(g.state.attackers[0].card, new);
    }
}
