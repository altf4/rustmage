//! Reprints sharing targeting, combat, and control-change rules in M14.
use crate::{
    flows::{advance, attack, cast_x, start_step},
    forks::{aim, branch},
    passes,
    support::*,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn blocked(g: &mut Game, attacker: CardId, blocker: CardId) {
    attack(g, attacker);
    advance(g, |g| g.state.pending == Pending::Blockers);
    branch(g, Action::Block { attacker, blocker });
    act(g, Action::FinishBlockers);
    advance(g, |g| g.state.step == Step::EndCombat);
}

#[test]
fn advocate_of_the_beast_requires_a_friendly_beast_at_the_end_step() {
    let mut g = scenario(P);
    let advocate = put(&mut g, P, "Advocate of the Beast", Battlefield);
    let beast = put(&mut g, P, "Rumbling Baloth", Battlefield);
    let other = put(&mut g, Q, "Rumbling Baloth", Battlefield);
    start_step(&mut g, Step::End);
    reject(&mut g, target(advocate));
    reject(&mut g, target(other));
    branch(&mut g, target(beast));
    settle(&mut g);
    assert_eq!(stats(&g, beast), (5, 5));
    assert_eq!(g.counter_count(beast, CounterKind::PlusOne), 1);
    for card in [advocate, other] {
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
    }
}

#[test]
fn deadly_recluse_survives_windstorm_then_trades_with_a_larger_flyer() {
    let mut g = scenario(P);
    let angel = put(&mut g, P, "Serra Angel", Battlefield);
    let spider = put(&mut g, Q, "Deadly Recluse", Battlefield);
    let storm = put(&mut g, P, "Windstorm", Hand);
    cast_x(&mut g, storm, 1, &[]);
    settle(&mut g);
    assert_eq!(g.object_view(angel).damage, 1);
    assert_eq!(g.object_view(spider).damage, 0);
    assert_eq!(stats(&g, spider), (1, 2));
    blocked(&mut g, angel, spider);
    assert_eq!(g.object_view(angel).zone, Graveyard);
    assert_eq!(g.object_view(spider).zone, Graveyard);
    assert_eq!(g.state.players[1].life, 20);
}

#[test]
fn fog_prevents_both_sides_of_combat_only_and_expires_before_the_next_attack() {
    let mut g = scenario(P);
    let fighter = put(&mut g, P, "Rumbling Baloth", Battlefield);
    let victim = put(&mut g, Q, "Bear Cub", Battlefield);
    let attacker = put(&mut g, P, "Grizzly Bears", Battlefield);
    let blocker = put(&mut g, Q, "Grizzly Bears", Battlefield);
    let fog = put(&mut g, P, "Fog", Hand);
    let fight = put(&mut g, P, "Hunt the Weak", Hand);
    cast(&mut g, fog, None);
    settle(&mut g);
    announce(
        &mut g,
        fight,
        &[Target::Card(fighter), Target::Card(victim)],
    );
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Graveyard);
    assert_eq!(g.object_view(fighter).damage, 2);
    blocked(&mut g, attacker, blocker);
    for card in [attacker, blocker] {
        assert_eq!(g.object_view(card).zone, Battlefield);
        assert_eq!(g.object_view(card).damage, 0);
    }
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Main1
    });
    assert_eq!(g.object_view(fighter).damage, 0);
    blocked(&mut g, blocker, fighter);
    assert_eq!(g.object_view(blocker).zone, Graveyard);
    assert_eq!(g.object_view(fighter).damage, 2);
}

#[test]
fn giant_growth_and_rangers_guile_have_different_targets_and_expire_together() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Bear Cub", Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    let guile = put(&mut g, P, "Ranger's Guile", Hand);
    cast(&mut g, growth, Some(Target::Card(other)));
    settle(&mut g);
    assert_eq!(stats(&g, other), (5, 5));
    act(&mut g, Action::AnnounceCast { card: guile });
    reject(&mut g, target(other));
    branch(&mut g, target(own));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, own), (3, 3));
    assert!(g.keywords(own).contains(Keywords::HEXPROOF));
    assert!(!g.keywords(other).contains(Keywords::HEXPROOF));
    g.finish_cleanup();
    for card in [own, other] {
        assert_eq!(stats(&g, card), (2, 2));
        assert!(!g.keywords(card).contains(Keywords::HEXPROOF));
    }
}

#[test]
fn gladecover_scout_allows_friendly_targets_and_takes_untargeted_damage() {
    let mut g = scenario(P);
    let scout = put(&mut g, P, "Gladecover Scout", Battlefield);
    let growth = put(&mut g, P, "Giant Growth", Hand);
    let shock = put(&mut g, Q, "Shock", Hand);
    let sweep = put(&mut g, Q, "Blazing Volley", Hand);
    cast(&mut g, growth, Some(Target::Card(scout)));
    settle(&mut g);
    assert_eq!(stats(&g, scout), (4, 4));
    g.finish_cleanup();
    advance(&mut g, |g| {
        g.state.step == Step::Main1 && g.state.active == Q
    });
    assert_eq!(stats(&g, scout), (1, 1));
    g.state.players[1].mana = [0, 0, 0, 2, 0, 0];
    act(&mut g, Action::AnnounceCast { card: shock });
    reject(&mut g, target(scout));
    aim(&mut g, Target::Player(P));
    pay(&mut g);
    settle(&mut g);
    cast(&mut g, sweep, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.object_view(scout).zone, Graveyard);
}

#[test]
fn hunt_the_weak_loses_both_effects_when_the_friendly_target_blinks() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Battlefield);
    let other = put(&mut g, Q, "Rumbling Baloth", Battlefield);
    let hunt = put(&mut g, P, "Hunt the Weak", Hand);
    let blink = put(&mut g, P, "Cloudshift", Hand);
    let target = g.object_ref(own);
    announce(&mut g, hunt, &[Target::Card(own), Target::Card(other)]);
    cast(&mut g, blink, Some(Target::Card(own)));
    passes(&mut g);
    assert_ne!(g.object_ref(own), target);
    assert_eq!(g.object_view(hunt).zone, Zone::Stack);
    settle(&mut g);
    for card in [own, other] {
        assert_eq!(g.object_view(card).zone, Battlefield);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
        assert_eq!(g.object_view(card).damage, 0);
    }
}

#[test]
fn plummet_rechecks_flying_on_the_same_creature_after_turn_to_frog() {
    let mut g = scenario(P);
    let angel = put(&mut g, Q, "Serra Angel", Battlefield);
    let plummet = put(&mut g, P, "Plummet", Hand);
    let frog = put(&mut g, Q, "Turn to Frog", Hand);
    let reference = g.object_ref(angel);
    cast(&mut g, plummet, Some(Target::Card(angel)));
    act(&mut g, Action::Pass);
    cast(&mut g, frog, Some(Target::Card(angel)));
    passes(&mut g);
    assert!(!g.keywords(angel).contains(Keywords::FLYING));
    settle(&mut g);
    assert_eq!(g.object_ref(angel), reference);
    assert_eq!(g.object_view(angel).zone, Battlefield);
    assert_eq!(g.object_view(plummet).zone, Graveyard);
    g.finish_cleanup();
    assert!(g.keywords(angel).contains(Keywords::FLYING));
}

#[test]
fn rootwalla_has_one_activation_across_controllers_and_renews_next_turn() {
    let mut g = scenario(Q);
    let card = put(&mut g, P, "Rootwalla", Battlefield);
    let steal = put(&mut g, Q, "Act of Treason", Hand);
    let activate = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let payment = [0, 0, 0, 0, 1, 1];
    assert_eq!(stats(&g, card), (2, 2));
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut g, activate.clone());
    g.state.players[0].mana = payment;
    branch(&mut g, activate.clone());
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 0, 1, 0],
        },
    );
    branch(&mut g, Action::PayCosts { payment });
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.state.players[0].mana = payment;
    reject(&mut g, activate.clone());
    settle(&mut g);
    assert_eq!(stats(&g, card), (4, 4));
    cast(&mut g, steal, Some(Target::Card(card)));
    settle(&mut g);
    assert_eq!(g.object_view(card).controller, Q);
    reject(&mut g, activate.clone());
    g.finish_cleanup();
    advance(&mut g, |g| {
        g.state.step == Step::Main1 && g.state.active == P
    });
    assert_eq!(g.object_view(card).controller, P);
    assert_eq!(stats(&g, card), (2, 2));
    g.state.players[0].mana = payment;
    branch(&mut g, activate);
    branch(&mut g, Action::PayCosts { payment });
    settle(&mut g);
    assert_eq!(stats(&g, card), (4, 4));
}
