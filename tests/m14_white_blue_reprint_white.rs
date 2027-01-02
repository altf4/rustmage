//! M14 white reprints. Verify outcomes on the admitted definitions.
use crate::{
    flows::{advance, announce_activation, attack, choose_targets, spree},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

const AJANI: &str = "Ajani, Caller of the Pride";

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(g: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    announce_activation(g, card, ability);
    choose_targets(g, targets);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

#[test]
fn master_of_diversion_taps_only_a_defending_creature_on_a_planeswalker_attack() {
    for p in [P, Q] {
        let mut g = scenario(p);
        let master = put(&mut g, p, "Master of Diversion", Battlefield);
        let friend = put(&mut g, p, "Hill Giant", Battlefield);
        let guard = put(&mut g, p.other(), "Bear Cub", Battlefield);
        let walker = put(&mut g, p.other(), AJANI, Battlefield);
        g.add_counter(walker, CounterKind::Loyalty, 4);
        let defender = g.object_ref(walker);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(
            &mut g,
            Action::AttackPlaneswalker {
                card: master,
                defender,
            },
        );
        act(&mut g, Action::FinishAttackers);
        reject(&mut g, target(friend));
        reject(&mut g, target(walker));
        branch(&mut g, target(guard));
        assert!(!g.object_view(guard).tapped);
        let mut switched = g.clone();
        switched.change_controller(switched.object_ref(guard), p);
        settle(&mut switched);
        assert!(!switched.object_view(guard).tapped);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        assert!(g.object_view(guard).tapped);
        reject(
            &mut g,
            Action::Block {
                attacker: master,
                blocker: guard,
            },
        );
        advance(&mut g, |g| g.state.step == Step::Main2);
        assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 2);
        assert_eq!(g.state.players[p.other().index()].life, 20);
    }
}

#[test]
fn ajani_caller_of_the_pride_pays_loyalty_and_counts_life_on_resolution() {
    let mut g = scenario(P);
    let ajani = put(&mut g, P, AJANI, Hand);
    let body = put(&mut g, P, "Bear Cub", Battlefield);
    cast(&mut g, ajani, None);
    settle(&mut g);
    assert_eq!(g.counter_count(ajani, CounterKind::Loyalty), 4);
    for selected in [false, true] {
        let mut child = g.clone();
        let targets = selected.then_some(Target::Card(body));
        activate(&mut child, ajani, 0, targets.as_slice());
        assert_eq!(child.counter_count(ajani, CounterKind::Loyalty), 5);
        settle(&mut child);
        assert_eq!(
            child.counter_count(body, CounterKind::PlusOne),
            u64::from(selected)
        );
    }
    let mut flight = g.clone();
    activate(&mut flight, ajani, 1, &[Target::Card(body)]);
    assert_eq!(flight.counter_count(ajani, CounterKind::Loyalty), 1);
    settle(&mut flight);
    let both = Keywords::FLYING.union(Keywords::DOUBLE_STRIKE);
    assert!(flight.keywords(body).contains(both));
    flight.finish_cleanup();
    assert!(!flight.keywords(body).intersects(both));

    reject(
        &mut g,
        Action::AnnounceActivate {
            card: ajani,
            ability: 2,
            counter_payment: Counters::default(),
        },
    );
    g.add_counter(ajani, CounterKind::Loyalty, 4);
    g.state.players[P.index()].life = 5;
    let shock = put(&mut g, P, "Shock", Hand);
    activate(&mut g, ajani, 2, &[]);
    assert_eq!(g.object_view(ajani).zone, Graveyard);
    cast(&mut g, shock, Some(Target::Player(P)));
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 3);
    assert_eq!(g.controlled_token_ids(P).count(), 3);
    for token in g.controlled_token_ids(P) {
        let cat = g.object_view(token);
        assert!(cat.has_subtype("Cat") && !cat.tapped);
        assert_eq!(
            (cat.kinds, cat.colors, cat.power, cat.toughness),
            (CREATURE_KIND, colors::WHITE, 2, 2)
        );
    }
}

#[test]
fn auramancer_targets_first_then_may_decline_the_return() {
    let mut g = scenario(P);
    let creature = put(&mut g, P, "Auramancer", Hand);
    let good = put(&mut g, P, "Zephyr Charge", Graveyard);
    let wrong = put(&mut g, Q, "Pacifism", Graveyard);
    let other = put(&mut g, P, "Bear Cub", Graveyard);
    cast(&mut g, creature, None);
    passes(&mut g);
    reject(&mut g, target(wrong));
    reject(&mut g, target(other));
    reject(&mut g, Action::FinishTargets);
    aim(&mut g, Target::Card(good));
    passes(&mut g);
    for accept in [false, true] {
        let mut trial = g.clone();
        branch(&mut trial, Action::ChooseOptional { accept });
        settle(&mut trial);
        assert_eq!(
            trial.object_view(good).zone,
            if accept { Hand } else { Graveyard }
        );
    }
}

#[test]
fn celestial_flare_lets_the_defender_sacrifice_a_hexproof_blocker_without_unblocking() {
    let mut g = scenario(P);
    let attackers = [(); 2].map(|_| put(&mut g, P, "Hill Giant", Battlefield));
    let scout = put(&mut g, Q, "Gladecover Scout", Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Battlefield);
    let reserve = put(&mut g, Q, "Savannah Lions", Battlefield);
    let spell = put(&mut g, P, "Celestial Flare", Hand);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in attackers {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    for (attacker, blocker) in attackers.into_iter().zip([scout, bear]) {
        act(&mut g, Action::Block { attacker, blocker });
    }
    act(&mut g, Action::FinishBlockers);
    g.state.players[P.index()].mana[0] = 2;
    cast(&mut g, spell, Some(Target::Player(Q)));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    assert!(g.keywords(scout).contains(Keywords::HEXPROOF));
    let sacrifice = |id| Action::Sacrifice {
        object: g.object_ref(id),
    };
    let (invalid, legal, selected) = (sacrifice(reserve), sacrifice(bear), sacrifice(scout));
    assert!(g.legal_actions().contains(&legal));
    reject(&mut g, invalid);
    branch(&mut g, selected);
    assert_eq!(g.object_view(scout).zone, Graveyard);
    assert!(g.on_battlefield(bear));
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn charging_griffin_keeps_flying_but_loses_its_attack_bonus_at_cleanup() {
    let mut g = scenario(P);
    let griffin = put(&mut g, P, "Charging Griffin", Battlefield);
    assert_eq!(stats(&g, griffin), (2, 2));
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    attack(&mut g, griffin);
    settle(&mut g);
    assert_eq!(stats(&g, griffin), (3, 3));
    advance(&mut g, |g| g.state.step == Step::Main2);
    assert_eq!(g.state.players[Q.index()].life, 17);
    g.finish_cleanup();
    assert_eq!(stats(&g, griffin), (2, 2));
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
}

#[test]
fn soulmender_and_congregate_each_give_one_gain_event_using_the_live_creature_count() {
    let mut g = scenario(P);
    let cat = put(&mut g, P, "Ajani's Pridemate", Battlefield);
    let mender = put(&mut g, P, "Soulmender", Battlefield);
    let removed = put(&mut g, Q, "Bear Cub", Battlefield);
    put(&mut g, Q, "Grizzly Bears", Battlefield);
    activate(&mut g, mender, 0, &[]);
    assert!(g.object_view(mender).tapped);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: mender,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 21);
    assert_eq!(g.counter_count(cat, CounterKind::PlusOne), 1);
    let spell = put(&mut g, P, "Congregate", Hand);
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, spell, Some(Target::Player(P)));
    cast(&mut g, shock, Some(Target::Card(removed)));
    passes(&mut g);
    assert_eq!(g.object_view(removed).zone, Graveyard);
    passes(&mut g);
    assert_eq!(g.state.players[P.index()].life, 27);
    assert_eq!(g.state.players[Q.index()].life, 20);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    assert_eq!(g.counter_count(cat, CounterKind::PlusOne), 2);
}

#[test]
fn divine_favor_cannot_trigger_if_the_creature_leaves_before_resolution() {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Bear Cub", Battlefield);
    let favor = put(&mut g, P, "Divine Favor", Hand);
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, favor, Some(Target::Card(body)));
    let mut gone = g.clone();
    cast(&mut gone, shock, Some(Target::Card(body)));
    settle(&mut gone);
    assert_eq!(gone.object_view(favor).zone, Graveyard);
    assert_eq!(gone.state.players[P.index()].life, 20);
    settle(&mut g);
    assert_eq!(stats(&g, body), (3, 5));
    assert_eq!(g.state.players[P.index()].life, 23);
    assert_eq!(g.state.players[Q.index()].life, 20);
}

#[test]
fn fortify_both_modes_apply_to_the_team_at_resolution_until_cleanup() {
    for (mode, boost) in [(0, (4, 2)), (1, (2, 4))] {
        let mut g = scenario(P);
        let first = put(&mut g, P, "Bear Cub", Battlefield);
        let second = put(&mut g, Q, "Bear Cub", Battlefield);
        let other = put(&mut g, Q, "Bear Cub", Battlefield);
        let spell = put(&mut g, P, "Fortify", Hand);
        spree(&mut g, spell, mode, &[]);
        g.change_controller(g.object_ref(second), P);
        settle(&mut g);
        let late = put(&mut g, P, "Bear Cub", Battlefield);
        for id in [first, second] {
            assert_eq!(stats(&g, id), boost);
        }
        for id in [other, late] {
            assert_eq!(stats(&g, id), (2, 2));
        }
        g.finish_cleanup();
        for id in [first, second] {
            assert_eq!(stats(&g, id), (2, 2));
        }
    }
}

#[test]
fn hive_stirrings_makes_two_colorless_slivers_with_live_sentinel_vigilance() {
    let mut g = scenario(P);
    let lord = put(&mut g, P, "Sentinel Sliver", Battlefield);
    let spell = put(&mut g, P, "Hive Stirrings", Hand);
    cast(&mut g, spell, None);
    settle(&mut g);
    let slivers: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(slivers.len(), 2);
    for &id in &slivers {
        let token = g.object_view(id);
        assert!(token.is_token() && token.has_subtype("Sliver") && !token.tapped);
        assert_eq!(
            (token.kinds, token.colors, token.power, token.toughness),
            (CREATURE_KIND, 0, 1, 1)
        );
        assert!(token.keywords.contains(Keywords::VIGILANCE));
    }
    g.move_object(lord, Graveyard);
    for id in slivers {
        assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
    }
}

#[test]
fn planar_cleansing_destroys_an_indestructibility_provider_in_the_same_batch() {
    let mut g = scenario(P);
    let body = put(&mut g, Q, "Bear Cub", Battlefield);
    let land = put(&mut g, Q, "Tree of Tales", Battlefield);
    let artifact = put(&mut g, Q, "Ornithopter", Battlefield);
    let angel = put(&mut g, P, "Aegis Angel", Hand);
    let sweep = put(&mut g, P, "Planar Cleansing", Hand);
    g.state.players[P.index()].mana = [2, 0, 0, 0, 0, 4];
    cast(&mut g, angel, None);
    passes(&mut g);
    aim(&mut g, Target::Card(body));
    settle(&mut g);
    assert!(g.keywords(body).contains(Keywords::INDESTRUCTIBLE));
    g.state.players[P.index()].mana = [3, 0, 0, 0, 0, 3];
    cast(&mut g, sweep, None);
    settle(&mut g);
    assert_eq!(g.object_view(angel).zone, Graveyard);
    assert_eq!(g.object_view(artifact).zone, Graveyard);
    assert!(g.on_battlefield(land) && g.on_battlefield(body));
    assert!(!g.keywords(body).contains(Keywords::INDESTRUCTIBLE));
}
