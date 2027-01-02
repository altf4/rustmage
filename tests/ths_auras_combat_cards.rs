//! Combat applies the granted ability to the bearer, including a foreign one.
use crate::{forks::branch, passes, support::*, ths_auras_bestow_cards::bestow};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

fn grant(g: &mut Game, name: &str, bearer: CardId) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    bestow(g, card, bearer);
    settle(g);
    card
}

fn blockers(g: &mut Game, attacker: CardId) {
    let active = g.object_view(attacker).controller;
    g.state.active = active;
    g.state.priority = active;
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(g, Action::Attack { card: attacker });
    act(g, Action::FinishAttackers);
    passes(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn archon_and_oread_hit_only_in_first_strike_before_and_after_detaching() {
    for (name, power) in [("Celestial Archon", 4), ("Spearpoint Oread", 2)] {
        let mut g = scenario(P);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let ground = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let card = grant(&mut g, name, bear);
        // The Aura has been under our control since before this turn began.
        for active in [Q, P] {
            g.state.step = Step::End;
            g.give_priority();
            passes(&mut g);
            assert_eq!(g.state.active, active);
        }
        for detached in [false, true] {
            let mut game = g.clone();
            let (attacker, damage) = if detached {
                game.move_object(bear, Zone::Hand);
                game.state_based_actions();
                (card, power)
            } else {
                (bear, power + 2)
            };
            blockers(&mut game, attacker);
            assert_eq!(game.object_view(card).tapped, detached);
            assert_eq!(
                game.legal_actions().contains(&Action::Block {
                    blocker: ground,
                    attacker
                }),
                name == "Spearpoint Oread"
            );
            act(&mut game, Action::FinishBlockers);
            passes(&mut game);
            assert_eq!(game.state.step, Step::FirstStrikeDamage);
            assert_eq!(game.state.players[1].life, 20 - damage);
            passes(&mut game);
            assert_eq!(game.state.step, Step::CombatDamage);
            assert_eq!(game.state.players[1].life, 20 - damage);
        }
    }
}

#[test]
fn hopeful_eidolon_and_observant_alseid_reward_the_attacking_bearers_controller() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    grant(&mut g, "Hopeful Eidolon", bear);
    grant(&mut g, "Observant Alseid", bear);
    blockers(&mut g, bear);
    assert!(!g.object_view(bear).tapped);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!((g.state.players[0].life, g.state.players[1].life), (15, 25));
}

#[test]
fn naiad_and_dryad_modify_flying_blocks_until_detachment_or_prohibition() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let ground = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    grant(&mut g, "Nimbus Naiad", attacker);
    let dryad = grant(&mut g, "Leafcrown Dryad", bear);
    // Give the Dryad to the defending player so it can block after detaching.
    g.change_controller(g.object_ref(dryad), Q);
    let mut detached = g.clone();
    detached.move_object(bear, Zone::Exile);
    detached.state_based_actions();
    blockers(&mut detached, attacker);
    branch(
        &mut detached,
        Action::Block {
            blocker: dryad,
            attacker,
        },
    );

    let mut prohibited = g.clone();
    put(
        &mut prohibited,
        Q,
        "Archetype of Imagination",
        Zone::Battlefield,
    );
    assert!(!prohibited.keywords(attacker).contains(Keywords::FLYING));
    assert_eq!(stats(&prohibited, attacker), (5, 5));

    blockers(&mut g, attacker);
    reject(
        &mut g,
        Action::Block {
            blocker: ground,
            attacker,
        },
    );
    branch(
        &mut g,
        Action::Block {
            blocker: bear,
            attacker,
        },
    );
}

#[test]
fn cavern_lampad_uses_the_attackers_own_colors_for_intimidate() {
    for bestowed in [false, true] {
        let mut g = scenario(P);
        let attacker = if bestowed {
            let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            grant(&mut g, "Cavern Lampad", bear);
            bear
        } else {
            put(&mut g, P, "Cavern Lampad", Zone::Battlefield)
        };
        let green = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let black = put(&mut g, Q, "Typhoid Rats", Zone::Battlefield);
        let red = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
        let artifact = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
        blockers(&mut g, attacker);
        let block = |blocker| Action::Block { attacker, blocker };
        reject(&mut g, block(red));
        reject(&mut g, block(if bestowed { black } else { green }));
        act(&mut g, block(if bestowed { green } else { black }));
        branch(&mut g, block(artifact));
    }
}

#[test]
fn purphoros_emissary_needs_two_blockers_in_either_form() {
    for bestowed in [false, true] {
        let mut g = scenario(P);
        let attacker = if bestowed {
            let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
            grant(&mut g, "Purphoros's Emissary", bear);
            bear
        } else {
            put(&mut g, P, "Purphoros's Emissary", Zone::Battlefield)
        };
        let first = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let second = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        blockers(&mut g, attacker);
        act(
            &mut g,
            Action::Block {
                blocker: first,
                attacker,
            },
        );
        reject(&mut g, Action::FinishBlockers);
        act(
            &mut g,
            Action::Block {
                blocker: second,
                attacker,
            },
        );
        branch(&mut g, Action::FinishBlockers);
    }
}

#[test]
fn nyleas_emissary_assigns_one_lethal_with_baleful_eidolon_or_the_bow() {
    for bow in [false, true] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let blocker = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
        grant(&mut g, "Nylea's Emissary", attacker);
        let power = if bow {
            put(&mut g, P, "Bow of Nylea", Zone::Battlefield);
            5
        } else {
            grant(&mut g, "Baleful Eidolon", attacker);
            6
        };
        assert_eq!(g.keywords(attacker).contains(Keywords::DEATHTOUCH), !bow);
        blockers(&mut g, attacker);
        assert!(g.keywords(attacker).contains(Keywords::DEATHTOUCH));
        act(&mut g, Action::Block { blocker, attacker });
        act(&mut g, Action::FinishBlockers);
        passes(&mut g);
        assert_eq!(g.damage_assignment_range().unwrap().minimum, 1);
        branch(
            &mut g,
            Action::AssignDamage {
                target: Target::Card(blocker),
                amount: 1,
            },
        );
        assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
        assert_eq!(g.state.players[1].life, 20 - (power - 1));
    }
}
