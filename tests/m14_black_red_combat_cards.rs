//! Combat requirements, granted attack triggers and combat damage to a player.
use crate::{
    activation,
    flows::{advance, attack, tokens},
    forks::branch,
    passes, pay_if_pending,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

#[test]
fn sliver_lords_count_only_friendly_creatures_and_every_attack_grant_has_its_own_source() {
    let mut g = scenario(P);
    let first = put(&mut g, P, "Battle Sliver", Battlefield);
    assert_eq!(stats(&g, first), (5, 3));
    let second = put(&mut g, P, "Battle Sliver", Battlefield);
    let syphon = put(&mut g, P, "Syphon Sliver", Battlefield);
    let extra = put(&mut g, P, "Syphon Sliver", Battlefield);
    let thorn = put(&mut g, P, "Thorncaster Sliver", Battlefield);
    let duplicate = put(&mut g, P, "Thorncaster Sliver", Battlefield);
    let ally = put(&mut g, P, "Universal Automaton", Battlefield);
    let core = put(&mut g, P, "Firdoch Core", Battlefield);
    let rival = put(&mut g, Q, "Metallic Sliver", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    assert_eq!(stats(&g, second), (7, 3));
    assert_eq!(stats(&g, ally), (5, 1));
    assert_eq!(stats(&g, rival), (1, 1));
    assert_eq!(stats(&g, bear), (2, 2));
    for id in [syphon, thorn, first, ally] {
        assert!(g.keywords(id).contains(Keywords::LIFELINK));
    }
    for id in [core, bear, rival] {
        assert!(!g.keywords(id).contains(Keywords::LIFELINK));
        assert!(
            g.characteristic_query()
                .ability_availability(id)
                .unwrap()
                .grants
                .is_empty()
        );
    }
    g.move_object(second, Exile);
    assert_eq!(stats(&g, ally), (3, 1));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [thorn, ally, bear] {
        act(&mut g, Action::Attack { card });
    }
    branch(&mut g, Action::FinishAttackers);
    for _ in 0..12 {
        if g.state.pending == Pending::Priority {
            break;
        }
        choose(&mut g, |a| {
            matches!(
                a,
                Action::PutTrigger { .. }
                    | Action::FinishTargets
                    | Action::ChooseTarget {
                        target: Target::Player(Q)
                    }
            )
        });
    }
    assert_eq!(g.state.stack.len(), 4);
    for source in [thorn, ally] {
        for provider in [thorn, duplicate] {
            assert!(g.state.stack.iter().any(|item| {
                item.source.unwrap().object == g.object_ref(source)
                    && item.attachment_trigger.as_ref().unwrap().grantor == g.object_ref(provider)
            }));
        }
    }
    let mut stripped = g.clone();
    for id in [extra, syphon] {
        stripped.move_object(id, Exile);
    }
    assert!(!stripped.keywords(ally).contains(Keywords::LIFELINK));
    settle(&mut stripped);
    assert_eq!(stripped.state.players[0].life, 20);
    g.move_object(duplicate, Exile);
    g.move_object(ally, Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(g.state.players[0].life, 24);
}

#[test]
fn intimidate_blocks_by_color_or_artifact_but_the_tyrant_also_checks_power_on_defense() {
    let mut g = scenario(P);
    let tyrant = put(&mut g, P, "Cyclops Tyrant", Battlefield);
    let raider = put(&mut g, P, "Academy Raider", Battlefield);
    let red = put(&mut g, Q, "Goblin Piker", Battlefield);
    let artifact = put(&mut g, Q, "Metallic Sliver", Battlefield);
    let green = put(&mut g, Q, "Bear Cub", Battlefield);
    let enemy = put(&mut g, Q, "Cyclops Tyrant", Battlefield);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [raider, tyrant] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    for attacker in [raider, tyrant] {
        reject(
            &mut g,
            Action::Block {
                blocker: green,
                attacker,
            },
        );
        for blocker in [red, artifact] {
            assert!(
                g.legal_actions()
                    .contains(&Action::Block { blocker, attacker })
            );
        }
    }
    let block = Action::Block {
        blocker: enemy,
        attacker: raider,
    };
    g.add_counter(raider, CounterKind::PlusOne, 1);
    reject(&mut g, block.clone());
    g.add_counter(raider, CounterKind::PlusOne, 1);
    branch(&mut g, block);
    act(
        &mut g,
        Action::Block {
            blocker: red,
            attacker: tyrant,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert!(g.state.stack.is_empty());
    assert_eq!(g.object_view(raider).zone, Graveyard);
    assert_eq!(g.object_view(enemy).damage, 3);
}

#[test]
fn raider_rummages_once_per_player_hit_and_the_reaver_makes_the_victim_discard() {
    for (name, discarder, damage) in [("Academy Raider", P, 3), ("Liliana's Reaver", Q, 4)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, name, Battlefield);
        if discarder == P {
            g.add_counter(attacker, CounterKind::PlusOne, 2);
        } else {
            assert!(g.keywords(attacker).contains(Keywords::DEATHTOUCH));
        }
        let drawn = put(&mut g, P, "Shock", Library);
        let mut empty = g.clone();
        attack(&mut empty, attacker);
        advance(&mut empty, |g| !g.state.stack.is_empty());
        settle(&mut empty);
        assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
        assert_eq!(
            empty.controlled_token_ids(P).count(),
            usize::from(discarder == Q)
        );
        let card = put(&mut g, discarder, "Swamp", Hand);
        let other = put(&mut g, discarder, "Mountain", Hand);
        let mut walker = g.clone();
        let defender = put(&mut walker, Q, "Chandra, Pyromaster", Battlefield);
        walker.set_counters(defender, Counters::of(CounterKind::Loyalty, 6));
        advance(&mut walker, |g| g.state.pending == Pending::Attackers);
        let defender_ref = walker.object_ref(defender);
        act(
            &mut walker,
            Action::AttackPlaneswalker {
                card: attacker,
                defender: defender_ref,
            },
        );
        act(&mut walker, Action::FinishAttackers);
        advance(&mut walker, |g| {
            g.counter_count(defender, CounterKind::Loyalty) < 6
        });
        assert!(walker.state.stack.is_empty());
        attack(&mut g, attacker);
        advance(&mut g, |g| !g.state.stack.is_empty());
        assert_eq!(g.state.players[1].life, 20 - damage);
        assert_eq!(g.state.stack.len(), 1);
        passes(&mut g);
        assert_eq!(g.actor(), Some(discarder));
        assert!(g.observe(discarder.other()).actions.is_empty());
        assert!(
            g.observe(discarder.other())
                .objects
                .iter()
                .all(|obj| obj.id != card)
        );
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        if discarder == P {
            let mut decline = g.clone();
            branch(&mut decline, Action::DeclineEffectPayment);
            settle(&mut decline);
            assert_eq!(decline.hand_count(P), 2);
            assert_eq!(decline.object_view(drawn).zone, Library);
        } else {
            reject(&mut g, Action::DeclineEffectPayment);
        }
        branch(&mut g, Action::Discard { card });
        if g.legal_actions().contains(&Action::FinishEffectChoice) {
            act(&mut g, Action::FinishEffectChoice);
        }
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Graveyard);
        assert_eq!(g.object_view(other).zone, Hand);
        if discarder == P {
            assert_eq!(g.object_view(drawn).zone, Hand);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
            assert!(!g.observe(Q).known_hand.contains(&g.object_ref(drawn)));
        } else {
            let zombie = Card::from_catalogue_id(5258);
            assert_eq!(zombie.colors(), 4);
            let made = tokens(&g, P, zombie);
            assert_eq!(made.len(), 1);
            assert!(g.object_view(made[0]).tapped);
            assert_eq!(stats(&g, made[0]), (2, 2));
            assert!(g.has_subtype(made[0], "Zombie"));
        }
    }
}

#[test]
fn diplomats_require_able_attackers_on_either_turn_including_late_haste() {
    for owner in [P, Q] {
        let mut g = scenario(P);
        let diplomats = put(&mut g, owner, "Goblin Diplomats", Battlefield);
        let ready = put(&mut g, P, "Bear Cub", Battlefield);
        let tapped = put(&mut g, P, "Hill Giant", Battlefield);
        g.tap_objects_as(P, &[tapped]);
        if owner == Q {
            act(&mut g, Action::Pass);
        }
        branch(&mut g, activation(diplomats, 0));
        pay_if_pending(&mut g);
        assert!(g.object_view(diplomats).tapped);
        settle(&mut g);
        g.move_object(diplomats, Exile);
        let sick = put(&mut g, P, "Goblin Piker", Hand);
        let haste = put(&mut g, P, "Raging Goblin", Hand);
        for card in [sick, haste] {
            cast(&mut g, card, None);
            settle(&mut g);
        }
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        for card in [sick, tapped] {
            reject(&mut g, Action::Attack { card });
        }
        act(&mut g, Action::Attack { card: ready });
        reject(&mut g, Action::FinishAttackers);
        act(&mut g, Action::Attack { card: haste });
        branch(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        assert_eq!(g.state.active, Q);
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        assert_eq!(g.state.active, P);
        act(&mut g, Action::FinishAttackers);
    }
}
