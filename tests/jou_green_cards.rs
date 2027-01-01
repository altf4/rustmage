//! Green creatures, constellation and reprints in Journey into Nyx.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

pub(super) const P: Player = Player::P0;
pub(super) const Q: Player = Player::P1;

#[track_caller]
pub(super) fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

pub(super) fn end_turn(g: &mut Game) {
    let player = g.state.active;
    g.state.step = Step::End;
    passes(g);
    assert_eq!(g.state.active, player.other());
}

pub(super) fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

pub(super) fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

#[track_caller]
pub(super) fn activate(g: &mut Game, card: CardId, ability: u16, targets: &[CardId]) {
    act(g, activation(card, ability));
    for &id in targets {
        act(g, target(id));
    }
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

#[track_caller]
pub(super) fn fork(g: &mut Game, action: Action) {
    let actor = g.actor().unwrap();
    let index = g.legal_actions().iter().position(|a| *a == action).unwrap();
    let saved = g.snapshot();
    let mut indexed = g.clone();
    indexed.apply_index(actor, g.revision(), index).unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
}

pub(super) fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
    passes(g);
    assert_eq!(g.state.pending, Pending::Blockers);
}

#[test]
fn archer_can_block_fliers_but_opposing_spells_cannot_target_it() {
    let mut g = scenario(P);
    let archer = put(&mut g, Q, "Bassara Tower Archer", Zone::Battlefield);
    let flier = put(&mut g, P, "Wind Drake", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    let mut denied = g.clone();
    act(&mut denied, Action::AnnounceCast { card: shock });
    reject(&mut denied, target(archer));
    assert_eq!(stats(&g, archer), (2, 1));
    attack(&mut g, &[flier]);
    act(
        &mut g,
        Action::Block {
            blocker: archer,
            attacker: flier,
        },
    );
    act(&mut g, Action::FinishBlockers);
    assert_eq!(g.state.blocks, [(archer, flier)]);
}

#[test]
fn warchief_enhances_other_controlled_centaurs_and_stacks() {
    let mut g = scenario(Q);
    let chief = put(&mut g, Q, "Pheres-Band Warchief", Zone::Battlefield);
    let ally = put(&mut g, Q, "Centaur Courser", Zone::Battlefield);
    let enemy = put(&mut g, P, "Centaur Courser", Zone::Battlefield);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let both = Keywords::TRAMPLE.union(Keywords::VIGILANCE);
    assert_eq!(stats(&g, chief), (3, 3));
    assert_eq!(stats(&g, ally), (4, 4));
    assert!(g.keywords(chief).contains(both));
    assert!(g.keywords(ally).contains(both));
    for (id, base) in [(enemy, (3, 3)), (bear, (2, 2))] {
        assert_eq!(stats(&g, id), base);
        assert!(!g.keywords(id).contains(Keywords::VIGILANCE));
        assert!(!g.keywords(id).contains(Keywords::TRAMPLE));
    }
    let second = put(&mut g, Q, "Pheres-Band Warchief", Zone::Battlefield);
    assert_eq!(stats(&g, ally), (5, 5));
    assert_eq!(stats(&g, chief), (4, 4));
    assert_eq!(stats(&g, second), (4, 4));
    g.change_controller(g.object_ref(ally), P);
    assert_eq!(stats(&g, ally), (3, 3));
    assert!(!g.keywords(ally).contains(both));
    let mask = put(&mut g, Q, "Maskwood Nexus", Zone::Battlefield);
    assert_eq!(stats(&g, bear), (4, 4));
    assert!(g.keywords(bear).contains(both));
    g.move_object(mask, Zone::Graveyard);
    assert_eq!(stats(&g, bear), (2, 2));
}

#[test]
fn constellation_gains_and_draws_for_self_and_friendly_enchantments_then_coinsmith_pays() {
    for (name, gain) in [
        ("Eidolon of Blossoms", false),
        ("Underworld Coinsmith", true),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, name, Zone::Hand);
        let other = put(&mut g, P, "Glorious Anthem", Zone::Hand);
        let plain = put(&mut g, P, "Bear Cub", Zone::Hand);
        for (card, count) in [(source, 1), (other, 2), (plain, 2)] {
            cast(&mut g, card, None);
            settle(&mut g);
            assert_eq!(g.state.players[0].life, if gain { 20 + count } else { 20 });
            assert_eq!(
                g.state.players[0].library.len(),
                if gain { 8 } else { 8 - count as usize }
            );
        }
        let hostile = put(&mut g, Q, "Leyline of Sanctity", Zone::Hand);
        g.state.active = Q;
        g.state.priority = Q;
        cast(&mut g, hostile, None);
        passes(&mut g);
        assert!(g.state.stack.is_empty());
        if gain {
            act(&mut g, Action::Pass);
            g.state.players[0].mana = [1, 0, 1, 0, 0, 0];
            let mut broke = g.clone();
            broke.state.players[0].mana[2] = 0;
            reject(&mut broke, activation(source, 0));
            activate(&mut g, source, 0, &[]);
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(g.state.players[0].life, 21);
            assert_eq!(g.state.players[1].life, 20);
            assert!(g.state.stack.last().unwrap().targets.is_empty());
            settle(&mut g);
            assert_eq!(g.state.players[1].life, 19);
        }
    }
}

#[test]
fn goldenhide_ox_requires_one_possible_block_each_for_two_constellation_targets() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let b = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, Q, "Centaur Courser", Zone::Battlefield);
    for (name, id) in [("Goldenhide Ox", a), ("Glorious Anthem", b)] {
        let card = put(&mut g, P, name, Zone::Hand);
        cast(&mut g, card, None);
        passes(&mut g);
        assert!(g.legal_actions().contains(&target(blocker)));
        fork(&mut g, target(id));
        settle(&mut g);
    }
    let mut expired = g.clone();
    end_turn(&mut expired);
    end_turn(&mut expired);
    attack(&mut expired, &[a, b]);
    act(&mut expired, Action::FinishBlockers);
    attack(&mut g, &[a, b]);
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker,
            attacker: a,
        },
    );
    reject(&mut g, Action::FinishBlockers);
    act(
        &mut g,
        Action::Block {
            blocker: second,
            attacker: b,
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn strength_counts_own_creature_cards_at_resolution_and_freezes_each_pump() {
    let mut g = scenario(P);
    let victim = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    put(&mut g, P, "Forest", Zone::Graveyard);
    let first = put(&mut g, P, "Centaur Courser", Zone::Graveyard);
    let second = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let strength = put(&mut g, P, "Strength from the Fallen", Zone::Hand);
    cast(&mut g, strength, None);
    passes(&mut g);
    act(&mut g, target(victim));
    g.move_object(second, Zone::Graveyard);
    settle(&mut g);
    g.move_object(first, Zone::Exile);
    assert_eq!(stats(&g, victim), (4, 4));
    let other = put(&mut g, P, "Glorious Anthem", Zone::Hand);
    cast(&mut g, other, None);
    passes(&mut g);
    act(&mut g, target(victim));
    settle(&mut g);
    assert_eq!(stats(&g, victim), (5, 5));
    end_turn(&mut g);
    assert_eq!(stats(&g, victim), (2, 2));
}

#[test]
fn plague_destroys_an_enchantment_and_grovedancer_can_grow_an_enemy() {
    let mut g = scenario(Q);
    let enchantment = put(&mut g, P, "Glorious Anthem", Zone::Battlefield);
    let plague = put(&mut g, Q, "Desecration Plague", Zone::Hand);
    cast(&mut g, plague, Some(Target::Card(enchantment)));
    settle(&mut g);
    assert_eq!(g.object_view(enchantment).zone, Zone::Graveyard);
    let enemy = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let dancer = put(&mut g, Q, "Satyr Grovedancer", Zone::Hand);
    cast(&mut g, dancer, None);
    passes(&mut g);
    assert!(g.legal_actions().contains(&target(dancer)));
    act(&mut g, target(enemy));
    let mut stale = g.clone();
    stale.move_object(enemy, Zone::Exile);
    stale.move_object(enemy, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.counter_count(enemy, CounterKind::PlusOne), 0);
    settle(&mut g);
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 1);
    assert_eq!(stats(&g, enemy), (3, 3));
}

#[test]
fn heroes_bane_adds_counters_equal_to_its_updated_power() {
    let mut g = scenario(P);
    let bane = put(&mut g, P, "Heroes' Bane", Zone::Hand);
    cast(&mut g, bane, None);
    settle(&mut g);
    assert_eq!(g.counter_count(bane, CounterKind::PlusOne), 4);
    activate(&mut g, bane, 0, &[]);
    let growth = put(&mut g, P, "Giant Growth", Zone::Hand);
    cast(&mut g, growth, Some(Target::Card(bane)));
    settle(&mut g);
    assert_eq!(g.counter_count(bane, CounterKind::PlusOne), 11);
    assert_eq!(stats(&g, bane), (14, 14));
    end_turn(&mut g);
    assert_eq!(stats(&g, bane), (11, 11));
}
