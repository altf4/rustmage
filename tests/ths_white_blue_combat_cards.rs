//! Attack declarations, protection, shields and triggers that distinguish combat damage.
use crate::{
    flows::{advance, attack, start_step},
    forks::{aim, branch},
    passes,
    support::*,
    ths_white_blue_devotion_cards::{activate, activation, target},
    ths_white_blue_monsters_cards::declare,
};
use Player::{P0 as P, P1 as Q};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{cards::*, engine::*};

fn hit(g: &mut Game, id: CardId, target: Target, combat: bool, amount: i128) {
    g.apply_damage_batch(&[DamageEvent {
        source: g.damage_source(id),
        target,
        amount,
        combat,
        preventable: true,
    }]);
    g.advance_replacements(true);
}

#[test]
fn decorated_griffin_shields_each_prevent_one_combat_damage_to_the_activator_only() {
    let mut g = scenario(P);
    let griffin = put(&mut g, P, "Decorated Griffin", Battlefield);
    let dealer = put(&mut g, Q, "Hill Giant", Battlefield);
    assert_eq!(stats(&g, griffin), (2, 3));
    assert!(g.keywords(griffin).contains(Keywords::FLYING));
    for _ in 0..2 {
        activate(&mut g, griffin, [1, 0, 0, 0, 0, 1]);
        settle(&mut g);
    }
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert!(expired.observe(P).creature_damage_shields.is_empty());
    hit(&mut g, dealer, Target::Player(P), false, 2);
    hit(&mut g, dealer, Target::Card(griffin), true, 1);
    assert_eq!(g.object_view(griffin).damage, 1);
    assert_eq!(g.state.players[0].life, 18);
    assert_eq!(g.observe(Q).creature_damage_shields.len(), 2);
    g.move_object(griffin, Graveyard);
    hit(&mut g, dealer, Target::Player(P), true, 1);
    let options: Vec<_> = g
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::ChooseDamagePrevention { .. }))
        .collect();
    assert_eq!(options.len(), 2);
    branch(&mut g, options[1].clone());
    assert_eq!(g.state.players[0].life, 18);
    hit(&mut g, dealer, Target::Player(P), true, 3);
    assert_eq!(g.state.players[0].life, 16);
    assert!(g.observe(P).creature_damage_shields.is_empty());
}

#[test]
fn soldier_gains_only_for_opponents_multicolored_casts_including_single_symbol_hybrid() {
    for (p, name, expected) in [
        (P, "Swiftblade Vindicator", 20),
        (Q, "Swiftblade Vindicator", 21),
        (Q, "Dryad Militant", 21),
        (Q, "Savannah Lions", 20),
    ] {
        let mut g = scenario(p);
        let soldier = put(&mut g, P, "Soldier of the Pantheon", Battlefield);
        assert_eq!(stats(&g, soldier), (2, 1));
        let card = put(&mut g, p, name, Hand);
        if name == "Dryad Militant" {
            g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
            act(&mut g, Action::AnnounceCast { card });
            if matches!(g.state.pending, Pending::SpellCost { .. }) {
                choose(&mut g, |a| matches!(a, Action::ChooseSpellCost { .. }));
            }
            pay(&mut g);
        } else {
            cast(&mut g, card, None);
        }
        if expected == 21 {
            assert_eq!(g.state.stack.len(), 2);
            passes(&mut g);
            assert_eq!(g.object_view(card).zone, Zone::Stack);
        }
        settle(&mut g);
        assert_eq!(g.state.players[0].life, expected);
        assert_eq!(g.state.players[1].life, 20);
    }
}

#[test]
fn soldiers_protection_stops_multicolored_damage_auras_spells_and_blockers() {
    let mut g = scenario(P);
    let soldier = put(&mut g, P, "Soldier of the Pantheon", Battlefield);
    let multi = put(&mut g, Q, "Swiftblade Vindicator", Battlefield);
    let plain = put(&mut g, Q, "Bear Cub", Battlefield);
    for name in ["Lightning Helix", "Unflinching Courage"] {
        let mut trial = g.clone();
        let card = put(&mut trial, P, name, Hand);
        act(&mut trial, Action::AnnounceCast { card });
        reject(&mut trial, target(soldier));
        assert!(trial.legal_actions().contains(&target(plain)));
    }
    hit(&mut g, multi, Target::Card(soldier), true, 1);
    assert_eq!(g.object_view(soldier).damage, 0);
    attack(&mut g, soldier);
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    reject(
        &mut g,
        Action::Block {
            attacker: soldier,
            blocker: multi,
        },
    );
    branch(
        &mut g,
        Action::Block {
            attacker: soldier,
            blocker: plain,
        },
    );
}

#[test]
fn spear_buffs_its_team_and_destroys_only_creatures_that_damaged_its_controller() {
    let mut g = scenario(P);
    let spear = put(&mut g, P, "Spear of Heliod", Hand);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 1];
    cast(&mut g, spear, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    start_step(&mut g, Step::End);
    passes(&mut g);
    assert_eq!(g.state.active, Q);
    let mine = put(&mut g, P, "Bear Cub", Battlefield);
    let dealer = put(&mut g, Q, "Hill Giant", Battlefield);
    let bystander = put(&mut g, Q, "Bear Cub", Battlefield);
    assert!(g.object_view(spear).is_legendary());
    assert_eq!(g.object_view(spear).kinds, ARTIFACT_KIND | ENCHANTMENT_KIND);
    assert_eq!(stats(&g, mine), (3, 3));
    assert_eq!(stats(&g, bystander), (2, 2));
    attack(&mut g, dealer);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[0].life, 17);
    hit(&mut g, mine, Target::Player(P), false, 1);
    hit(&mut g, bystander, Target::Player(Q), false, 1);
    g.give_priority();
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [2, 0, 0, 0, 0, 1];
    act(&mut g, activation(spear, 0));
    reject(&mut g, target(bystander));
    for id in [mine, dealer] {
        let mut trial = g.clone();
        aim(&mut trial, Target::Card(id));
        pay(&mut trial);
        assert_eq!(trial.state.players[0].mana, [0; 6]);
        assert!(trial.object_view(spear).tapped);
        let mut blink = trial.clone();
        blink.move_object(id, Exile);
        blink.move_object(id, Battlefield);
        settle(&mut blink);
        assert!(blink.on_battlefield(id));
        trial.change_controller(trial.object_ref(spear), Q);
        assert_eq!(stats(&trial, mine), (2, 2));
        assert_eq!(stats(&trial, bystander), (3, 3));
        settle(&mut trial);
        assert_eq!(trial.object_view(id).zone, Graveyard);
    }
}

#[test]
fn bident_offers_independent_private_draws_for_each_friendly_combat_dealer_to_a_player() {
    let mut g = scenario(P);
    let bident = put(&mut g, P, "Bident of Thassa", Hand);
    g.state.players[0].mana = [0, 2, 0, 0, 0, 2];
    cast(&mut g, bident, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert!(g.object_view(bident).is_legendary());
    assert_eq!(
        g.object_view(bident).kinds,
        ARTIFACT_KIND | ENCHANTMENT_KIND
    );
    let [a, b] = [(); 2].map(|_| put(&mut g, P, "Bear Cub", Battlefield));
    let enemy = put(&mut g, Q, "Hill Giant", Battlefield);
    let drawn = put(&mut g, P, "Island", Library);
    hit(&mut g, a, Target::Player(Q), false, 1);
    hit(&mut g, enemy, Target::Player(P), true, 1);
    hit(&mut g, b, Target::Card(enemy), true, 1);
    g.give_priority();
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    declare(&mut g, &[a, b]);
    advance(&mut g, |g| {
        g.state.step == Step::CombatDamage && g.state.pending == Pending::Priority
    });
    assert_eq!(g.state.stack.len(), 2);
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: false });
    assert_eq!(g.hand_count(P), 0);
    passes(&mut g);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.hand_count(P), 1);
    assert_eq!(g.object_view(drawn).zone, Hand);
    assert!(!g.observe(Q).known_hand.contains(&g.object_ref(drawn)));
}

#[test]
fn bident_requires_only_able_opposing_attackers_this_turn_even_if_it_leaves() {
    let mut g = scenario(Q);
    let bident = put(&mut g, P, "Bident of Thassa", Battlefield);
    let ready = put(&mut g, Q, "Bear Cub", Battlefield);
    let tapped = put(&mut g, Q, "Hill Giant", Battlefield);
    let sick = put(&mut g, Q, "Savannah Lions", Battlefield);
    g.tap_objects_as(Q, &[tapped]);
    g.state.objects[sick as usize].summoning_sick = true;
    act(&mut g, Action::Pass);
    activate(&mut g, bident, [0, 1, 0, 0, 0, 1]);
    assert!(g.object_view(bident).tapped);
    settle(&mut g);
    g.move_object(bident, Exile);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    for card in [tapped, sick] {
        reject(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::Attack { card: ready });
    branch(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    assert_eq!(g.state.active, P);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    assert_eq!(g.state.active, Q);
    act(&mut g, Action::FinishAttackers);
}

#[test]
fn akroan_hoplite_counts_itself_and_attacking_tokens_at_resolution_only() {
    let mut g = scenario(P);
    let hoplite = put(&mut g, P, "Akroan Hoplite", Battlefield);
    let crusader = put(&mut g, P, "Akroan Crusader", Battlefield);
    let third = put(&mut g, P, "Bear Cub", Battlefield);
    let jump = put(&mut g, P, "Jump", Hand);
    cast(&mut g, jump, Some(Target::Card(crusader)));
    settle(&mut g);
    let token = g.controlled_token_ids(P).next().unwrap();
    declare(&mut g, &[hoplite, third, token]);
    assert_eq!(stats(&g, hoplite), (1, 2));
    let mut all = g.clone();
    settle(&mut all);
    assert_eq!(stats(&all, hoplite), (4, 2));
    g.move_object(third, Exile);
    settle(&mut g);
    assert_eq!(stats(&g, hoplite), (3, 2));
    g.move_object(token, Exile);
    assert_eq!(stats(&g, hoplite), (3, 2));
    g.finish_cleanup();
    assert_eq!(stats(&g, hoplite), (1, 2));
}

fn discard_for_sphinx(g: &mut Game, sphinx: CardId, id: CardId) {
    act(g, activation(sphinx, 0));
    assert!(g.observe(Q).additional_cost.is_none());
    let cost = |id| Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    };
    let invalid = cost(sphinx);
    let valid = cost(id);
    reject(g, invalid);
    branch(g, valid);
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    assert_eq!(g.object_view(id).zone, Graveyard);
}

#[test]
fn sphinx_discards_as_a_cost_then_taps_and_gains_hexproof_even_when_already_tapped() {
    let mut g = scenario(Q);
    let sphinx = put(&mut g, P, "Prognostic Sphinx", Battlefield);
    let removal = put(&mut g, Q, "Disperse", Hand);
    cast(&mut g, removal, Some(Target::Card(sphinx)));
    act(&mut g, Action::Pass);
    reject(&mut g, activation(sphinx, 0));
    let first = put(&mut g, P, "Island", Hand);
    let second = put(&mut g, P, "Wind Drake", Hand);
    discard_for_sphinx(&mut g, sphinx, first);
    assert!(!g.object_view(sphinx).tapped);
    assert!(!g.keywords(sphinx).contains(Keywords::HEXPROOF));
    passes(&mut g);
    assert!(g.object_view(sphinx).tapped);
    assert!(g.keywords(sphinx).contains(Keywords::HEXPROOF));
    act(&mut g, Action::Pass);
    discard_for_sphinx(&mut g, sphinx, second);
    settle(&mut g);
    assert!(g.on_battlefield(sphinx));
    assert!(g.object_view(sphinx).tapped);
    g.finish_cleanup();
    assert!(!g.keywords(sphinx).contains(Keywords::HEXPROOF));
}

#[test]
fn sphinx_attacks_for_a_private_three_card_scry() {
    let mut g = scenario(P);
    let sphinx = put(&mut g, P, "Prognostic Sphinx", Battlefield);
    assert_eq!(stats(&g, sphinx), (3, 5));
    assert!(g.keywords(sphinx).contains(Keywords::FLYING));
    let [outside, a, b, c] =
        ["Mountain", "Island", "Swamp", "Plains"].map(|name| put(&mut g, P, name, Library));
    attack(&mut g, sphinx);
    passes(&mut g);
    let look = g.observe(P).library_choice.unwrap();
    assert_eq!(look.remaining.len(), 3);
    assert!(!look.surveil);
    assert!(g.observe(Q).library_choice.is_none());
    let place = |card, destination| Action::ArrangeLibrary { card, destination };
    reject(&mut g, place(outside, LibraryDestination::Top));
    branch(&mut g, place(c, LibraryDestination::Bottom));
    branch(&mut g, place(a, LibraryDestination::Top));
    branch(&mut g, place(b, LibraryDestination::Bottom));
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(a));
    assert_eq!(g.state.players[0].library.len(), 12);
}
