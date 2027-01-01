use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P1;
const Q: Player = Player::P0;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn expire(g: &mut Game) {
    let turn = g.state.turn;
    g.state.step = Step::End;
    g.give_priority();
    passes(g);
    assert_ne!(g.state.turn, turn);
}

fn attackers(g: &mut Game) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
}

fn play(g: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let spell = put(g, P, name, Zone::Hand);
    cast(g, spell, target);
    spell
}

fn start(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn branch(g: &mut Game, action: Action) {
    let prior = g.snapshot();
    let index = g.legal_actions().iter().position(|a| a == &action).unwrap();
    let mut child = g.clone();
    child
        .apply_index(g.actor().unwrap(), g.revision(), index)
        .unwrap();
    act(g, action);
    assert_eq!(g.snapshot(), child.snapshot());
    child.restore(&prior).unwrap();
    assert_eq!(child.snapshot(), prior);
}

#[test]
fn boar_checks_color_and_artifact_type_as_blocks_are_declared() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Bladetusk Boar", Zone::Battlefield);
    let [red, green, artifact] = ["Hill Giant", "Grizzly Bears", "Ornithopter"]
        .map(|n| put(&mut g, Q, n, Zone::Battlefield));
    assert_eq!(stats(&g, attacker), (3, 2));
    attackers(&mut g);
    act(&mut g, Action::Attack { card: attacker });
    act(&mut g, Action::FinishAttackers);
    passes(&mut g);
    let block = |blocker| Action::Block { blocker, attacker };
    reject(&mut g, block(green));
    act(&mut g.clone(), block(red));
    act(&mut g.clone(), block(artifact));
    g.set_color_effects(&[attacker], colors::GREEN, AnimationDuration::EndOfTurn);
    reject(&mut g, block(red));
    act(&mut g, block(green));
}

#[test]
fn line_breaker_gets_power_and_intimidate_before_its_controllers_spell() {
    let mut g = scenario(P);
    let unit = put(&mut g, P, "Akroan Line Breaker", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let trick = put(&mut g, Q, "Giant Growth", Zone::Hand);
    let mut other = g.clone();
    act(&mut other, Action::Pass);
    cast(&mut other, trick, Some(Target::Card(unit)));
    settle(&mut other);
    assert_eq!(stats(&other, unit), (5, 4));
    assert!(other.can_block_pair(blocker, unit));

    for expected in [(4, 1), (9, 4)] {
        play(&mut g, "Giant Growth", Some(Target::Card(unit)));
        passes(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(stats(&g, unit), expected);
        assert!(!g.can_block_pair(blocker, unit));
        settle(&mut g);
    }
    expire(&mut g);
    assert_eq!(stats(&g, unit), (2, 1));
    assert!(g.observe(P).self_granted_abilities.is_none());
}

#[test]
fn hoplite_heroic_and_a_separate_doubled_placement_strip_independent_opposing_counters() {
    let mut g = scenario(P);
    let hoplite = put(&mut g, P, "Bloodcrazed Hoplite", Zone::Battlefield);
    let [a, b] = ["Bear Cub", "Hill Giant"].map(|n| put(&mut g, Q, n, Zone::Battlefield));
    let plus = CounterKind::PlusOne;
    g.add_counter(a, plus, 2);
    g.add_counter(b, plus, 1);
    let target = |id| Action::ChooseTarget {
        target: Target::Card(id),
    };
    play(&mut g, "Giant Growth", Some(Target::Card(hoplite)));
    passes(&mut g);
    assert_eq!(stats(&g, hoplite), (3, 2));
    reject(&mut g, target(hoplite));
    branch(&mut g, target(a));
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(&mut g, Action::FinishTargets);
    }
    settle(&mut g);
    assert_eq!(g.counter_count(a, plus), 1);
    assert_eq!(stats(&g, hoplite), (6, 5));

    put(&mut g, P, "Doubling Season", Zone::Battlefield);
    play(&mut g, "Basri's Solidarity", None);
    passes(&mut g);
    assert_eq!(g.counter_count(hoplite, plus), 3);
    assert_eq!(g.state.ordering_triggers.len(), 2);
    choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    for id in [a, b] {
        act(&mut g, target(id));
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
    }
    g.move_object(hoplite, Zone::Graveyard);
    settle(&mut g);
    for id in [a, b] {
        assert_eq!(g.counter_count(id, plus), 0);
    }
}

#[test]
fn eternal_fury_enables_itself_and_other_new_attackers_only_while_present() {
    let mut g = scenario(P);
    let enemy = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let friend = play(&mut g, "Grizzly Bears", None);
    settle(&mut g);
    let source = play(&mut g, "Cyclops of Eternal Fury", None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (5, 3));
    assert!(!g.keywords(enemy).contains(Keywords::HASTE));
    let mut gone = g.clone();
    gone.move_object(source, Zone::Graveyard);
    attackers(&mut gone);
    reject(&mut gone, Action::Attack { card: friend });
    attackers(&mut g);
    for card in [source, friend] {
        assert!(g.keywords(card).contains(Keywords::HASTE));
        act(&mut g, Action::Attack { card });
    }
}

#[test]
fn petrifier_grants_deathtouch_to_both_hasty_red_minotaurs_from_flurry_of_horns() {
    let mut g = scenario(P);
    let lord = put(&mut g, P, "Felhide Petrifier", Zone::Battlefield);
    let friend = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Pensive Minotaur", Zone::Battlefield);
    play(&mut g, "Flurry of Horns", None);
    settle(&mut g);
    let tokens: Vec<_> = g
        .state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, o)| o.is_token() && o.zone == Zone::Battlefield)
        .map(|(i, _)| i as CardId)
        .collect();
    assert_eq!(tokens.len(), 2);
    assert_eq!(stats(&g, lord), (2, 3));
    assert!(g.keywords(lord).contains(Keywords::DEATHTOUCH));
    for id in [friend, enemy] {
        assert!(!g.keywords(id).contains(Keywords::DEATHTOUCH));
    }
    let mut alone = g.clone();
    alone.move_object(lord, Zone::Exile);
    attackers(&mut g);
    for card in tokens {
        let body = g.object_view(card);
        assert_eq!(body.controller, P);
        assert_eq!((body.kinds, body.colors), (CREATURE_KIND, colors::RED));
        assert!(g.has_subtype(card, "Minotaur"));
        assert_eq!(stats(&g, card), (2, 3));
        assert!(g.keywords(card).contains(Keywords::DEATHTOUCH));
        assert!(!alone.keywords(card).contains(Keywords::DEATHTOUCH));
        assert!(alone.keywords(card).contains(Keywords::HASTE));
        act(&mut g, Action::Attack { card });
    }
}

#[test]
fn leeches_count_only_their_controllers_swamps_in_every_zone() {
    let mut g = scenario(P);
    put(&mut g, P, "Swamp", Zone::Battlefield);
    put(&mut g, P, "Watery Grave", Zone::Battlefield);
    put(&mut g, P, "Island", Zone::Battlefield);
    let swamp = put(&mut g, Q, "Swamp", Zone::Battlefield);
    let leeches = put(&mut g, P, "Squelching Leeches", Zone::Hand);
    assert_eq!(stats(&g, leeches), (2, 2));
    cast(&mut g, leeches, None);
    settle(&mut g);
    assert_eq!(stats(&g, leeches), (2, 2));
    g.change_controller(g.object_ref(leeches), Q);
    assert_eq!(stats(&g, leeches), (1, 1));
    g.move_object(swamp, Zone::Graveyard);
    assert_eq!(stats(&g, leeches), (0, 0));
    g.state_based_actions();
    assert_eq!(g.object_view(leeches).zone, Zone::Graveyard);
    assert_eq!(stats(&g, leeches), (2, 2));
}

#[test]
fn both_monsters_require_five_and_two_red_and_become_monstrous_only_once() {
    for (name, counters, body) in [
        ("Gluttonous Cyclops", 3, (8, 7)),
        ("Wildfire Cerberus", 1, (5, 4)),
    ] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, name, Zone::Battlefield);
        for pool in [[0, 0, 0, 1, 0, 6], [0, 0, 0, 2, 0, 4]] {
            g.state.players[P.index()].mana = pool;
            reject(&mut g, start(unit));
        }
        for _ in 0..2 {
            g.state.players[P.index()].mana = [0, 0, 0, 2, 0, 5];
            act(&mut g, start(unit));
            pay(&mut g);
            assert_eq!(g.state.players[P.index()].mana, [0; 6]);
            settle(&mut g);
            assert!(g.object_view(unit).monstrous);
            assert_eq!(g.counter_count(unit, CounterKind::PlusOne), counters);
            assert_eq!(stats(&g, unit), body);
            assert_eq!(
                g.state.players[Q.index()].life,
                if counters == 1 { 18 } else { 20 }
            );
        }
    }
}

#[test]
fn cerberus_hits_the_opponents_current_creatures_even_after_leaving_in_response() {
    let mut g = scenario(P);
    let dog = put(&mut g, P, "Wildfire Cerberus", Zone::Battlefield);
    let friend = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    act(&mut g, start(dog));
    pay(&mut g);
    let mut early = g.clone();
    early.move_object(dog, Zone::Graveyard);
    settle(&mut early);
    assert_eq!(early.state.players[Q.index()].life, 20);
    assert_eq!(early.object_view(enemy).damage, 0);
    passes(&mut g);
    assert!(g.object_view(dog).monstrous);
    assert_eq!(g.state.stack.len(), 1);
    g.move_object(dog, Zone::Graveyard);
    let late = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[P.index()].life, 20);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert_eq!(g.object_view(friend).damage, 0);
    assert_eq!(g.object_view(enemy).damage, 2);
    assert_eq!(g.object_view(late).zone, Zone::Graveyard);
}
