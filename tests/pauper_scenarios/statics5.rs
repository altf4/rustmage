//! Continuous attack conditions, damage prevention, and Aura obligations.
use super::permanents::{activate, play};
use crate::flows::{advance, apply_raw_and_index, attack, choose_targets};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn phantom_shields_remove_one_counter_per_event_and_still_prevent_at_zero() {
    for (name, quantity, power) in [
        ("Phantom Flock", 3_u64, 0),
        ("Phantom Nomad", 2, 0),
        ("Phantom Tiger", 2, 1),
    ] {
        let mut g = scenario(P);
        let card = play(&mut g, name, None);
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), quantity);
        assert_eq!(
            g.keywords(card).contains(Keywords::FLYING),
            name == "Phantom Flock"
        );
        let support = play(&mut g, "Holy Strength", Some(Target::Card(card)));
        let dealer = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        for remaining in (0..quantity).rev().chain([0]) {
            let hit = DamageEvent {
                source: g.damage_source(dealer),
                target: Target::Card(card),
                amount: 8,
                combat: false,
                preventable: true,
            };
            g.apply_damage_batch(&[hit]);
            g.advance_replacements(true);
            g.state_based_actions();
            assert_eq!(g.object_view(card).zone, Zone::Battlefield, "{name}");
            assert_eq!(g.object_view(card).damage, 0);
            assert_eq!(g.counter_count(card, CounterKind::PlusOne), remaining);
        }
        assert_eq!(stats(&g, card), (power + 1, 2));
        g.move_object(support, Zone::Graveyard);
        g.state_based_actions();
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
}

#[test]
fn attack_requirements_yield_only_to_a_live_controlled_exception() {
    for (name, helper) in [
        ("Reckless Cohort", "Changeling Outcast"),
        ("Marauding Maulhorn", "Advocate of the Beast"),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        let exemption = put(&mut g, Q, helper, Zone::Battlefield);
        g.state.step = Step::Attackers;
        g.state.pending = Pending::Attackers;
        assert!(g.attacks_each_combat(unit), "{name}");
        reject(&mut g, Action::FinishAttackers);
        g.change_controller(g.object_ref(exemption), P);
        assert!(!g.attacks_each_combat(unit), "{name}");
        let mut exempt = g.clone();
        apply_raw_and_index(&mut exempt, Action::FinishAttackers);
        g.move_object(exemption, Zone::Graveyard);
        reject(&mut g, Action::FinishAttackers);
        act(&mut g, Action::Attack { card: unit });
        act(&mut g, Action::FinishAttackers);
    }
}

#[test]
fn only_eyes_attack_and_only_walls_can_block_the_eye() {
    let mut g = scenario(P);
    let eye = put(&mut g, P, "Evil Eye of Orms-by-Gore", Zone::Battlefield);
    let ordinary = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let changeling = put(&mut g, P, "Changeling Outcast", Zone::Battlefield);
    let wall = put(&mut g, Q, "Wall of Wood", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert!(!g.can_declare_attacker(P, ordinary));
    assert!(g.can_declare_attacker(P, eye));
    assert!(g.can_declare_attacker(P, changeling));
    assert!(g.can_declare_attacker(Q, enemy));
    assert!(g.can_block_pair(wall, eye));
    assert!(!g.can_block_pair(enemy, eye));
    g.move_object(eye, Zone::Hand);
    assert!(g.can_declare_attacker(P, ordinary));
}

#[test]
fn both_players_gain_and_lose_instant_timing_for_slivers() {
    let mut start = scenario(P);
    start.state.step = Step::End;
    let provider = play(&mut start, "Quick Sliver", None);
    assert!(start.keywords(provider).contains(Keywords::FLASH));
    for player in [P, Q] {
        let mut g = start.clone();
        g.state.priority = player;
        let card = put(&mut g, player, "Plated Sliver", Zone::Hand);
        let other = put(&mut g, player, "Bear Cub", Zone::Hand);
        reject(&mut g, Action::AnnounceCast { card: other });
        let mut removed = g.clone();
        removed.move_object(provider, Zone::Hand);
        reject(&mut removed, Action::AnnounceCast { card });
        apply_raw_and_index(&mut g, Action::AnnounceCast { card });
        pay(&mut g);
        settle(&mut g);
        assert!(g.on_battlefield(card));
    }
}

#[test]
fn gray_harbor_merfolk_checks_control_instead_of_commander_ownership() {
    let commander = Card::from_name("Glissa Sunslayer").unwrap();
    let mut deck = vec![Card::Forest; 8];
    deck[0] = commander;
    let mut g = Game::new_with_commanders(
        Config {
            decks: [deck, vec![Card::Island; 8]],
            seed: 23,
            starting_player: P,
            deck_rules: DeckRules::Freeform,
        },
        [Some(commander), None],
    )
    .unwrap();
    for player in [P, Q] {
        g.apply(player, Action::Keep).unwrap();
    }
    for _ in 0..8 {
        if g.state.step == Step::Main1 && g.state.pending == Pending::Priority {
            break;
        }
        let action = if matches!(g.state.pending, Pending::OpeningHand { .. }) {
            Action::FinishOpeningHand
        } else {
            Action::Pass
        };
        act(&mut g, action);
    }
    let unit = put(&mut g, Q, "Gray Harbor Merfolk", Zone::Battlefield);
    assert!(g.keywords(unit).contains(Keywords::CANT_BE_BLOCKED));
    assert_eq!(stats(&g, unit), (0, 3));
    let id = g.state.players[P.index()].commander.unwrap().0;
    let mut entry = g.entry_move(id, Zone::Battlefield, false);
    entry.controller = Q;
    g.stage_entries(vec![entry], None);
    assert_eq!(stats(&g, unit), (2, 3));
    g.change_controller(g.object_ref(id), P);
    assert_eq!(stats(&g, unit), (0, 3));
}

#[test]
fn the_enchanted_permanents_type_determines_nyx_infusion() {
    for (name, before, after) in [
        ("Nyxborn Courser", (2, 4), (4, 6)),
        ("Hill Giant", (3, 3), (1, 1)),
    ] {
        let mut g = scenario(P);
        let creature = put(&mut g, Q, name, Zone::Battlefield);
        assert_eq!(stats(&g, creature), before);
        let aura = play(&mut g, "Nyx Infusion", Some(Target::Card(creature)));
        assert_eq!(stats(&g, creature), after);
        g.move_object(aura, Zone::Graveyard);
        assert_eq!(stats(&g, creature), before);
    }
}

#[test]
fn slow_draw_auras_wait_until_the_next_upkeep_even_if_they_leave() {
    for (name, after) in [("Ritual of Steel", (2, 4)), ("Krovikan Fetish", (3, 3))] {
        let mut g = scenario(P);
        let creature = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
        let aura = play(&mut g, name, Some(Target::Card(creature)));
        assert_eq!(stats(&g, creature), after);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        g.move_object(aura, Zone::Graveyard);
        assert_eq!(stats(&g, creature), (2, 2));
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == Q && g.state.step == Step::Upkeep
        });
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
        settle(&mut g);
        assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
        assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    }
}

#[test]
fn arachnus_web_rechecks_enchanted_power_on_resolution() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Basking Rootwalla", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let activation = Action::AnnounceActivate {
        card: unit,
        ability: 0,
        counter_payment: Counters::default(),
    };
    assert!(g.legal_actions().contains(&activation));
    let aura = play(&mut g, "Arachnus Web", Some(Target::Card(unit)));
    g.state.active = Q;
    assert!(!g.can_block_pair(unit, enemy));
    g.state.active = P;
    assert!(!g.can_declare_attacker(P, unit));
    reject(&mut g, activation);
    g.state.step = Step::Main2;
    let mut weak = g.clone();
    super::keywords::pass_pair(&mut weak);
    assert!(weak.state.stack.is_empty());
    g.add_counter(unit, CounterKind::PlusOne, 3);
    super::keywords::pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    let mut shrunk = g.clone();
    shrunk.remove_all_counters(unit);
    settle(&mut shrunk);
    assert!(shrunk.on_battlefield(aura));
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    g.state.active = Q;
    assert!(g.can_block_pair(unit, enemy));
    g.state.active = P;
    assert!(g.can_declare_attacker(P, unit));
}

#[test]
fn manacles_activated_effects_outlast_the_aura_for_the_rest_of_the_turn() {
    let mut g = scenario(P);
    let unit = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let ours = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let aura = play(&mut g, "Manacles of Decay", Some(Target::Card(unit)));
    assert!(!g.can_declare_attacker(Q, unit));
    assert!(g.can_block_pair(unit, ours));
    activate(&mut g, aura, 0, None);
    activate(&mut g, aura, 1, None);
    assert_eq!(stats(&g, unit), (2, 2));
    assert!(!g.can_block_pair(unit, ours));
    g.move_object(aura, Zone::Graveyard);
    assert!(g.can_declare_attacker(Q, unit));
    assert_eq!(stats(&g, unit), (2, 2));
    assert!(!g.can_block_pair(unit, ours));
    g.state.step = Step::End;
    super::keywords::pass_pair(&mut g);
    assert_eq!(stats(&g, unit), (3, 3));
    g.state.active = P;
    assert!(g.can_block_pair(unit, ours));
}

#[test]
fn chains_returns_itself_to_shield_an_unblocked_attacker_only_after_blockers() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Gossamer Chains", Zone::Battlefield);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let start = Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    };
    attack(&mut g, attacker);
    reject(&mut g, start.clone());
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    let mut blocked = g.clone();
    act(&mut blocked, Action::Block { blocker, attacker });
    act(&mut blocked, Action::FinishBlockers);
    reject(&mut blocked, start.clone());
    act(&mut g, Action::FinishBlockers);
    apply_raw_and_index(&mut g, start);
    choose_targets(&mut g, &[Target::Card(attacker)]);
    let object = g.object_ref(card);
    if g.legal_actions()
        .contains(&Action::ChooseAdditionalCost { object })
    {
        let wrong = g.object_ref(attacker);
        reject(&mut g, Action::ChooseAdditionalCost { object: wrong });
        act(&mut g, Action::ChooseAdditionalCost { object });
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(&mut g);
    }
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    settle(&mut g);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.state.players[1].life, 20);
}
