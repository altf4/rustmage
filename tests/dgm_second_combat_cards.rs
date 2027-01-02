//! Combat triggers, protection and the characteristics of new tokens.
use crate::{
    flows::{advance, attack, tokens},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Graveyard, Hand};
use rustmage_core::{
    cards::{Card, CounterKind, Keywords, colors},
    engine::*,
};

#[test]
fn ruric_thar_hits_both_casters_above_noncreature_spells_and_must_attack() {
    let mut g = scenario(P);
    let ruric = put(&mut g, P, "Ruric Thar, the Unbowed", Battlefield);
    assert!(
        g.keywords(ruric)
            .contains(Keywords::REACH.union(Keywords::VIGILANCE))
    );
    let body = put(&mut g, P, "Bear Cub", Hand);
    cast(&mut g, body, None);
    assert_eq!(g.state.stack.len(), 1);
    settle(&mut g);
    let draw = put(&mut g, P, "Divination", Hand);
    cast(&mut g, draw, None);
    assert_eq!(g.state.stack.len(), 2);
    act(&mut g, Action::Pass);
    let counter = put(&mut g, Q, "Cancel", Hand);
    cast(&mut g, counter, Some(Target::Spell(draw)));
    assert_eq!(g.state.stack.len(), 4);
    passes(&mut g);
    assert_eq!(g.state.players[1].life, 14);
    passes(&mut g);
    assert_eq!(g.object_view(draw).zone, Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 14);
    assert_eq!(g.hand_count(P), 0);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card: ruric });
    act(&mut g, Action::FinishAttackers);
    assert!(!g.object_view(ruric).tapped);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[1].life, 8);
}

#[test]
fn scab_clan_giant_locks_a_random_opposing_target_before_the_fight() {
    let mut g = scenario(P);
    let giant = put(&mut g, P, "Scab-Clan Giant", Hand);
    put(&mut g, P, "Bear Cub", Battlefield);
    put(&mut g, Q, "Gladecover Scout", Battlefield);
    let rivals = ["Bear Cub", "Wind Drake"].map(|name| put(&mut g, Q, name, Battlefield));
    cast(&mut g, giant, None);
    act(&mut g, Action::Pass);
    let mut expected = g.state.rng;
    let target = rivals[expected.below(2) as usize];
    branch(&mut g, Action::Pass);
    assert_eq!(g.state.rng, expected);
    assert_eq!(g.state.stack[0].targets[0].target, Target::Card(target));
    let mut stale = g.clone();
    stale.move_object(target, Hand);
    settle(&mut stale);
    assert_eq!(stale.state.rng, expected);
    assert_eq!(stale.object_view(giant).damage, 0);
    assert!(
        rivals
            .iter()
            .all(|&id| stale.object_view(id).zone != Graveyard)
    );
    let mut gone = g.clone();
    gone.move_object(giant, Hand);
    settle(&mut gone);
    assert!(gone.on_battlefield(target));
    settle(&mut g);
    assert_eq!(g.object_view(giant).damage, 2);
    assert_eq!(g.object_view(target).zone, Graveyard);
}

#[test]
fn showstopper_grants_only_the_current_team_and_uses_the_dying_creatures_controller() {
    let mut g = scenario(P);
    let dealer = put(&mut g, P, "Tithe Drinker", Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Battlefield);
    let spell = put(&mut g, P, "Showstopper", Hand);
    cast(&mut g, spell, None);
    passes(&mut g);
    branch(&mut g, Action::DeclineResolutionMana); // Tithe Drinker’s extort
    settle(&mut g);
    let late = put(&mut g, P, "Hill Giant", Battlefield);
    g.change_controller(g.object_ref(dealer), Q);
    let old = g.object_ref(dealer);
    let shock = put(&mut g, P, "Shock", Hand);
    cast(&mut g, shock, Some(Target::Card(dealer)));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    reject(&mut g, target_card(enemy));
    branch(&mut g, target_card(late));
    assert_eq!(g.state.stack[0].source.unwrap().object, old);
    settle(&mut g);
    assert_eq!(g.object_view(late).damage, 2);
    assert_eq!(g.state.players[1].life, 22);
    g.move_object(late, Graveyard);
    assert!(g.state.pending_triggers.is_empty());
}

#[test]
fn tajic_needs_two_other_declared_attackers_but_they_need_not_survive() {
    let mut g = scenario(P);
    let tajic = put(&mut g, P, "Tajic, Blade of the Legion", Battlefield);
    let bear = put(&mut g, P, "Bear Cub", Battlefield);
    let cub = put(&mut g, P, "Bear Cub", Battlefield);
    assert!(g.keywords(tajic).contains(Keywords::INDESTRUCTIBLE));
    let walker = put(&mut g, Q, "Ajani, Caller of the Pride", Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [tajic, bear] {
        act(&mut g, Action::Attack { card });
    }
    let mut short = g.clone();
    act(&mut short, Action::FinishAttackers);
    assert!(short.state.stack.is_empty());
    let defender = g.object_ref(walker);
    branch(
        &mut g,
        Action::AttackPlaneswalker {
            card: cub,
            defender,
        },
    );
    act(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(bear, Graveyard);
    settle(&mut g);
    assert_eq!(stats(&g, tajic), (7, 7));
    advance(&mut g, |g| g.state.active == Q);
    assert_eq!(g.state.players[1].life, 13);
    assert_eq!(stats(&g, tajic), (2, 2));
}

#[test]
fn teysa_destroys_without_targeting_and_makes_a_spirit_even_if_destruction_fails() {
    for (name, zone) in [
        ("Gladecover Scout", Graveyard),
        ("Tajic, Blade of the Legion", Battlefield),
    ] {
        let mut g = scenario(Q);
        put(&mut g, P, "Teysa, Envoy of Ghosts", Battlefield);
        let attacker = put(&mut g, Q, name, Battlefield);
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.state.stack.len(), 1);
        assert!(g.state.stack[0].targets.is_empty());
        settle(&mut g);
        assert_eq!(g.object_view(attacker).zone, zone);
        let spirits = tokens(&g, P, Card::from_catalogue_id(5477));
        assert_eq!(spirits.len(), 1);
        let spirit = spirits[0];
        assert!(g.has_subtype(spirit, "Spirit"));
        assert!(g.keywords(spirit).contains(Keywords::FLYING));
        assert_eq!(stats(&g, spirit), (1, 1));
        assert_eq!(g.object_view(spirit).colors, colors::WHITE | colors::BLACK);
    }
}

#[test]
fn teysa_attacks_with_vigilance_and_creature_protection() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Teysa, Envoy of Ghosts", Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Battlefield);
    attack(&mut g, attacker);
    assert!(!g.object_view(attacker).tapped);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(&mut g, Action::Block { attacker, blocker });
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[1].life, 16);
    assert!(g.state.stack.is_empty());
}

#[test]
fn summoner_creates_three_distinct_tokens_together_and_doubles_each() {
    for count in [1, 2] {
        let mut g = scenario(P);
        if count == 2 {
            put(&mut g, P, "Doubling Season", Battlefield);
        }
        let summoner = put(&mut g, P, "Trostani's Summoner", Hand);
        cast(&mut g, summoner, None);
        passes(&mut g);
        assert_eq!(stats(&g, summoner), (1, 1));
        assert_eq!(g.controlled_token_ids(P).count(), 0);
        act(&mut g, Action::Pass);
        branch(&mut g, Action::Pass);
        assert_eq!(g.controlled_token_ids(P).count(), 3 * count);
        for (factory, kind, size, color, keywords) in [
            (16001, "Knight", 2, colors::WHITE, Keywords::VIGILANCE),
            (11421, "Centaur", 3, colors::GREEN, Keywords::NONE),
            (20089, "Rhino", 4, colors::GREEN, Keywords::TRAMPLE),
        ] {
            let group = tokens(&g, P, Card::from_catalogue_id(factory));
            assert_eq!(group.len(), count, "{kind}");
            for card in group {
                assert_eq!(stats(&g, card), (size, size));
                assert!(g.has_subtype(card, kind));
                assert_eq!(g.keywords(card), keywords);
                assert_eq!(g.object_view(card).colors, color);
                assert!(!g.object_view(card).tapped);
            }
        }
    }
}

#[test]
fn voice_triggers_above_the_opponents_spell_and_again_at_death_with_live_elemental_stats() {
    for active in [P, Q] {
        let mut g = scenario(active);
        let voice = put(&mut g, P, "Voice of Resurgence", Battlefield);
        let spell = put(&mut g, Q, "Shock", Hand);
        if active == P {
            act(&mut g, Action::Pass);
        }
        cast(&mut g, spell, Some(Target::Card(voice)));
        if active == P {
            assert_eq!(g.state.stack.len(), 2);
            passes(&mut g);
            assert!(g.on_battlefield(voice));
            let token = g.controlled_token_ids(P).next().unwrap();
            assert_eq!(stats(&g, token), (2, 2));
        }
        assert_eq!(g.state.stack.len(), 1);
        passes(&mut g);
        assert_eq!(g.object_view(voice).zone, Graveyard);
        assert_eq!(g.state.stack.len(), 1);
        settle(&mut g);
        let group = tokens(&g, P, Card::from_catalogue_id(20090));
        let size = if active == P { 2 } else { 1 };
        assert_eq!(group.len(), size as usize);
        for &token in &group {
            assert_eq!(stats(&g, token), (size, size));
            assert!(g.has_subtype(token, "Elemental"));
            assert_eq!(g.object_view(token).colors, colors::WHITE | colors::GREEN);
        }
        put(&mut g, P, "Bear Cub", Battlefield);
        assert_eq!(stats(&g, group[0]), (size + 1, size + 1));
        g.change_controller(g.object_ref(group[0]), Q);
        assert_eq!(stats(&g, group[0]), (1, 1));
        if size == 2 {
            assert_eq!(stats(&g, group[1]), (2, 2));
        }
    }
}

#[test]
fn woodlot_crawler_checks_forest_type_separately_from_green_protection() {
    for (land, forest) in [("Simic Guildgate", false), ("Breeding Pool", true)] {
        let mut g = scenario(P);
        let attacker = put(&mut g, P, "Woodlot Crawler", Battlefield);
        let green = put(&mut g, Q, "Bear Cub", Battlefield);
        let red = put(&mut g, Q, "Hill Giant", Battlefield);
        put(&mut g, Q, land, Battlefield);
        let trick = put(&mut g, P, "Giant Growth", Hand);
        let mut targeted = g.clone();
        act(&mut targeted, Action::AnnounceCast { card: trick });
        reject(&mut targeted, target_card(attacker));
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        reject(
            &mut g,
            Action::Block {
                attacker,
                blocker: green,
            },
        );
        let block = Action::Block {
            attacker,
            blocker: red,
        };
        if forest {
            reject(&mut g, block);
        } else {
            branch(&mut g, block);
        }
    }
}
