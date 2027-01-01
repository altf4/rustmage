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

fn walker(g: &mut Game) -> ObjectRef {
    let id = put(g, Q, "Liliana, Dreadhorde General", Zone::Battlefield);
    g.add_counter(id, CounterKind::Loyalty, 8);
    g.object_ref(id)
}

#[test]
fn attack_this_turn_allows_a_free_walker_route_and_keeps_each_combat_requirements() {
    const REQUIRE: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::RequirePlayersAttacksThisTurn(
                PlayerSet::Opponent,
            )],
        ),
        ..CardRules::EMPTY
    };
    const TAX: CardRules = CardRules {
        effect: Effect::Permanent,
        static_groups: &[StaticAbilityGroup {
            line: 0,
            first_layer: AbilityLayer::Rule,
            fragments: &[StaticAbilityFragment::AttackControllerTax {
                amount: 2,
                condition: StatValue::Fixed(1),
            }],
        }],
        ..CardRules::EMPTY
    };
    let _fixture = fixture_rules::activate(&[
        (Card::Divination, &MORE_COMBAT),
        (Card::from_name("Lightning Strike").unwrap(), &REQUIRE),
        (Card::from_name("Glorious Anthem").unwrap(), &TAX),
    ]);
    let mut g = scenario(P);
    let raptor = put(&mut g, P, "Relentless Raptor", Zone::Battlefield);
    let angel = put(&mut g, P, "Serra Angel", Zone::Battlefield);
    let tax = put(&mut g, Q, "Glorious Anthem", Zone::Battlefield);
    let spell = put(&mut g, Q, "Lightning Strike", Zone::Hand);
    schedule(&mut g);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, None);
    settle(&mut g);
    let mut taxed = g.clone();
    reach(&mut taxed, |g| g.state.pending == Pending::Attackers);
    branch(&mut taxed, Action::FinishAttackers);

    let defender = walker(&mut g);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    for card in [raptor, angel] {
        act(&mut g, Action::AttackPlaneswalker { card, defender });
    }
    branch(&mut g, Action::FinishAttackers);
    reach(&mut g, |g| g.state.pending == Pending::Blockers);
    act(&mut g, Action::FinishBlockers);
    reach(&mut g, |g| g.state.step == Step::EndCombat);
    g.move_object(tax, Zone::Graveyard);
    reach(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: raptor });
    branch(&mut g, Action::FinishAttackers);
}

#[test]
fn checking_turn_requirements_indexes_exact_attackers_once_per_visit() {
    for count in [40, 171] {
        let mut g = scenario(P);
        let bodies: Vec<_> = (0..count)
            .map(|_| put(&mut g, P, "Serra Angel", Zone::Battlefield))
            .collect();
        g.state
            .combat_rules
            .get_or_insert_with(Default::default)
            .require_attack_until_cleanup = [1, 0];
        for &id in &bodies {
            let reference = g.object_ref(id);
            g.state.attacked_this_turn.push(reference);
        }
        g.move_object(bodies[0], Zone::Exile);
        g.move_object(bodies[0], Zone::Battlefield);
        Game::limit_next_legality_check(32 * g.state.objects.len());
        g.check_work(|| {
            ability_evaluation::during_visit(&g, || {
                for &id in &bodies {
                    assert_eq!(g.attacks_each_combat(id), id == bodies[0]);
                }
            })
        })
        .expect("the attack history is shared across the visit");
    }
}
