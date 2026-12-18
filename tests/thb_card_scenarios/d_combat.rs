//! Blocking restrictions, live power and the duration and ownership of combat links.
use super::d_library::{P, Q, play, target};
use crate::flows::{self, start_step};
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn inspiration_checks_its_controller_and_enables_warden_at_declaration() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Warden of the Chained", Zone::Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Colossal Dreadmaw", Zone::Battlefield);
    let spirit = put(&mut g, P, "Eidolon of Inspiration", Zone::Battlefield);
    assert!(g.keywords(card).contains(Keywords::TRAMPLE));
    let mut off = g.clone();
    off.state.active = Q;
    start_step(&mut off, Step::BeginCombat);
    assert!(off.state.stack.is_empty() && off.state.pending == Pending::Priority);
    assert!(off.can_block_pair(card, enemy));
    start_step(&mut g, Step::BeginCombat);
    reject(&mut g, target(enemy));
    for id in [card, bear, spirit] {
        let mut next = g.clone();
        aim(&mut next, Target::Card(id));
        flows::advance(&mut next, |g| g.state.pending == Pending::Attackers);
        let (power, toughness) = stats(&g, id);
        assert_eq!(stats(&next, id), (power + 2, toughness));
        if id == card {
            reject(&mut next, Action::Attack { card });
        } else {
            branch(&mut next, Action::Attack { card });
        }
        next.finish_cleanup();
        assert_eq!(stats(&next, id), (power, toughness));
    }
}

#[test]
fn envoy_gives_permanent_counters_to_other_friendly_creatures_at_own_upkeep() {
    let mut g = scenario(Q);
    let envoy = put(&mut g, Q, "Victory's Envoy", Zone::Battlefield);
    let ally = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    g.create_tokens(Q, Card::from_catalogue_id(5241), 1, false);
    let soldier = g.controlled_token_ids(Q).next().unwrap();
    start_step(&mut g, Step::Upkeep);
    settle(&mut g);
    g.finish_cleanup();
    flows::resolve(&mut g);
    for id in [ally, soldier] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    for id in [envoy, rival] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 0);
    }
    assert_eq!(stats(&g, soldier), (2, 2));
}

fn murder(g: &mut Game, id: CardId) {
    let player = g.actor().unwrap();
    g.state.players[player.index()].mana = [0, 0, 2, 0, 0, 1];
    play(g, "Murder", Some(Target::Card(id)));
    flows::resolve(g);
}

#[test]
fn grasping_giant_exiles_each_blocker_without_targeting_while_it_stays() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Grasping Giant", Zone::Battlefield);
    let pair = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, Q, name, Zone::Battlefield));
    g.state.objects[pair[0] as usize].gained_keywords = Keywords::HEXPROOF;
    flows::attack(&mut g, attacker);
    assert!(!g.object_view(attacker).tapped);
    flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    for blocker in pair {
        act(&mut g, Action::Block { blocker, attacker });
    }
    branch(&mut g, Action::FinishBlockers);
    flows::advance(&mut g, |g| g.state.pending == Pending::Priority);
    assert_eq!(g.state.stack.len(), 2);
    let mut early = g.clone();
    early.move_object(attacker, Zone::Hand);
    flows::resolve(&mut early);
    flows::resolve(&mut g);
    assert!(g.state.attackers[0].blocked);
    for id in pair {
        assert_eq!(early.object_view(id).zone, Zone::Battlefield);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    flows::advance(&mut g, |g| g.state.step == Step::EndCombat);
    assert_eq!(g.state.players[Q.index()].life, 20);
    murder(&mut g, attacker);
    for id in pair {
        let view = g.object_view(id);
        assert_eq!((view.zone, view.controller), (Zone::Battlefield, Q));
    }
}

#[test]
fn serpents_rule_checks_the_type_of_both_sides_and_requires_a_live_provider() {
    let mut g = scenario(P);
    let serpent = put(&mut g, P, "Serpent of Yawning Depths", Zone::Battlefield);
    let kraken = put(&mut g, P, "Tolarian Kraken", Zone::Battlefield);
    let other = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let octopus = put(&mut g, Q, "Sea-Dasher Octopus", Zone::Battlefield);
    g.create_tokens(Q, Card::from_catalogue_id(5387), 1, false);
    let leviathan = g.controlled_token_ids(Q).next().unwrap();
    assert!(g.object_view(leviathan).has_subtype("Leviathan"));
    for attacker in [serpent, kraken, other] {
        assert_eq!(g.can_block_pair(bear, attacker), attacker == other);
        for blocker in [leviathan, octopus] {
            assert!(g.can_block_pair(blocker, attacker));
        }
    }
    flows::attack(&mut g, kraken);
    flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    let blocked = Action::Block {
        blocker: bear,
        attacker: kraken,
    };
    reject(&mut g, blocked.clone());
    let mut without = g.clone();
    without.move_object(serpent, Zone::Hand);
    branch(&mut without, blocked);
    branch(
        &mut g,
        Action::Block {
            blocker: octopus,
            attacker: kraken,
        },
    );
}

#[test]
fn loathing_makes_the_damaged_player_choose_the_sacrifice() {
    let mut g = scenario(Q);
    let demon = put(&mut g, Q, "Demon of Loathing", Zone::Battlefield);
    assert!(
        g.keywords(demon)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    let pair = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Battlefield));
    let land = put(&mut g, P, "Forest", Zone::Battlefield);
    let choose = |id| Action::ChooseEffectObject {
        object: g.object_ref(id),
    };
    let [first, second, wrong, noncreature] = [pair[0], pair[1], demon, land].map(choose);
    flows::attack(&mut g, demon);
    flows::checkpoint(&mut g, first.clone());
    assert_eq!(g.state.players[P.index()].life, 13);
    assert_eq!(g.actor(), Some(P));
    reject(&mut g, wrong);
    reject(&mut g, noncreature);
    assert!(g.legal_actions().contains(&second));
    branch(&mut g, first);
    settle(&mut g);
    assert_eq!(g.object_view(pair[0]).zone, Zone::Graveyard);
    assert_eq!(g.object_view(pair[1]).zone, Zone::Battlefield);
}

#[test]
fn sentinel_only_returns_creatures_still_linked_to_its_dying_incarnation() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Underworld Sentinel", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Graveyard);
    let land = put(&mut g, P, "Forest", Zone::Graveyard);
    let pair = ["Bear Cub", "Hill Giant"].map(|name| put(&mut g, P, name, Zone::Graveyard));
    for (turn, id) in pair.into_iter().enumerate() {
        if turn != 0 {
            flows::advance(&mut g, |g| g.state.step == Step::Main2);
            g.finish_cleanup();
            g.finish_cleanup();
        }
        flows::attack(&mut g, source);
        reject(&mut g, target(enemy));
        reject(&mut g, target(land));
        aim(&mut g, Target::Card(id));
        flows::resolve(&mut g);
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    let mut blinked = g.clone();
    blinked.move_object(source, Zone::Hand);
    blinked.move_object(source, Zone::Battlefield);
    murder(&mut blinked, source);
    let mut stale = g.clone();
    stale.move_object(pair[0], Zone::Graveyard);
    stale.move_object(pair[0], Zone::Exile);
    murder(&mut stale, source);
    assert_eq!(stale.object_view(pair[0]).zone, Zone::Exile);
    assert_eq!(stale.object_view(pair[1]).zone, Zone::Battlefield);
    murder(&mut g, source);
    for id in pair {
        assert_eq!(blinked.object_view(id).zone, Zone::Exile);
        let view = g.object_view(id);
        assert_eq!((view.zone, view.controller), (Zone::Battlefield, P));
    }
}
