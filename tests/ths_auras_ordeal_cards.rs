//! An attack checks the counter threshold. Sacrificing the Aura for any reason
//! puts a second, independent ability on the stack.
use crate::{
    flows::attack,
    forks::{aim, branch},
    passes,
    support::*,
};
use ChoiceColor::{Black, Blue, Red, White};
use Player::{P0 as P, P1 as Q};
use rustmage_core::{cards::*, engine::*};

const ORDEALS: [(&str, ChoiceColor); 4] = [
    ("Ordeal of Heliod", White),
    ("Ordeal of Thassa", Blue),
    ("Ordeal of Erebos", Black),
    ("Ordeal of Purphoros", Red),
];

fn enchanted(name: &str, color: ChoiceColor) -> (Game, CardId, CardId) {
    let mut g = scenario(P);
    let host = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, Q, "Forest", Zone::Battlefield);
    let aura = put(&mut g, P, name, Zone::Hand);
    g.state.players[0].mana = ManaCost::with_symbols(0, &[color]).colored;
    reject(&mut g, Action::AnnounceCast { card: aura });
    g.state.players[0].mana[5] = 1;
    act(&mut g, Action::AnnounceCast { card: aura });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    aim(&mut g, Target::Card(host));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(aura).attached_to, Some(g.object_ref(host)));
    (g, host, aura)
}

fn trigger_attack(g: &mut Game, host: CardId, starting: u64) {
    g.add_counter(host, CounterKind::PlusOne, starting);
    g.state.active = Q;
    g.give_priority();
    assert!(g.state.stack.is_empty());
    attack(g, host);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.state.stack[0].controller, P);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), starting);
    act(g, Action::Pass);
    branch(g, Action::Pass);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), starting + 1);
}

#[test]
fn ordeals_count_the_attacking_creatures_existing_and_new_counters_before_blockers() {
    for (name, color) in ORDEALS {
        let (root, host, aura) = enchanted(name, color);
        for starting in 1..=3 {
            let mut g = root.clone();
            trigger_attack(&mut g, host, starting);
            assert_eq!(g.state.step, Step::Attackers);
            if starting == 1 {
                assert_eq!(g.object_view(aura).zone, Zone::Battlefield);
                assert!(g.state.stack.is_empty());
                continue;
            }
            assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
            if matches!(color, Black | Red) {
                assert_eq!(g.actor(), Some(P));
                aim(&mut g, Target::Player(Q));
            }
            assert_eq!(g.state.stack.len(), 1);
            assert_eq!(g.state.stack[0].controller, P);
            assert_eq!(g.state.players[0].life, 20);
            assert_eq!(g.state.players[1].life, 20);
            assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
            settle(&mut g);
            assert_eq!(
                g.state.players[0].life,
                if color == White { 30 } else { 20 }
            );
            assert_eq!(g.state.players[1].life, if color == Red { 17 } else { 20 });
            assert_eq!(
                g.state.players[0].cards_drawn_this_turn,
                if color == Blue { 2 } else { 0 }
            );
            assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
        }
    }
}

#[test]
fn bargaining_an_ordeal_triggers_it_above_the_spell_but_destruction_and_aura_cleanup_do_not() {
    for (name, color) in ORDEALS {
        let (mut g, host, aura) = enchanted(name, color);
        g.state.players[0].mana = [8; 6];
        for (spell, target) in [("Disenchant", aura), ("Unsummon", host)] {
            let mut removed = g.clone();
            let card = put(&mut removed, P, spell, Zone::Hand);
            cast(&mut removed, card, Some(Target::Card(target)));
            passes(&mut removed);
            assert_eq!(removed.object_view(aura).zone, Zone::Graveyard);
            assert_eq!(removed.state.pending, Pending::Priority);
            assert!(removed.state.stack.is_empty());
        }
        let card = put(&mut g, P, "Candy Grapple", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        let sacrifice = Some(g.object_ref(aura));
        branch(&mut g, Action::ChooseBargain { sacrifice });
        aim(&mut g, Target::Card(host));
        pay(&mut g);
        assert_eq!(g.counter_count(host, CounterKind::PlusOne), 0);
        assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
        if matches!(color, Black | Red) {
            aim(&mut g, Target::Player(P));
        }
        assert_eq!(g.state.stack.len(), 2);
        passes(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        assert_eq!(stats(&g, host), (2, 2));
        assert_eq!(
            g.state.players[0].life,
            match color {
                White => 30,
                Red => 17,
                _ => 20,
            }
        );
        assert_eq!(
            g.state.players[0].cards_drawn_this_turn,
            if color == Blue { 2 } else { 0 }
        );
        settle(&mut g);
        assert_eq!(g.object_view(host).zone, Zone::Graveyard);
    }
}

#[test]
fn erebos_targets_either_player_for_two_private_discards_or_as_many_as_possible() {
    let (mut g, host, _) = enchanted("Ordeal of Erebos", Black);
    let single = put(&mut g, P, "Plains", Zone::Hand);
    let first = put(&mut g, Q, "Forest", Zone::Hand);
    let second = put(&mut g, Q, "Hill Giant", Zone::Hand);
    let keep = put(&mut g, Q, "Island", Zone::Hand);
    trigger_attack(&mut g, host, 2);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(host),
        },
    );
    let mut short = g.clone();
    aim(&mut short, Target::Player(P));
    passes(&mut short);
    branch(&mut short, Action::Discard { card: single });
    settle(&mut short);
    assert_eq!(short.object_view(single).zone, Zone::Graveyard);
    assert_eq!(short.object_view(first).zone, Zone::Hand);

    aim(&mut g, Target::Player(Q));
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    reject(&mut g, Action::Discard { card: single });
    branch(&mut g, Action::Discard { card: second });
    assert_eq!(g.object_view(second).zone, Zone::Hand);
    assert!(!g.observe(P).known_hand.contains(&g.object_ref(second)));
    reject(&mut g, Action::Discard { card: second });
    branch(&mut g, Action::Discard { card: first });
    settle(&mut g);
    assert_eq!(g.object_view(second).zone, Zone::Graveyard);
    assert_eq!(g.object_view(first).zone, Zone::Graveyard);
    assert_eq!(g.object_view(keep).zone, Zone::Hand);
    assert_eq!(g.object_view(single).zone, Zone::Hand);
}

#[test]
fn purphoros_can_hit_a_creature_or_planeswalker_and_rechecks_the_target() {
    let (mut g, host, _) = enchanted("Ordeal of Purphoros", Red);
    let walker = put(&mut g, P, "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    let victim = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    trigger_attack(&mut g, host, 2);
    let mut walker_line = g.clone();
    aim(&mut walker_line, Target::Card(walker));
    settle(&mut walker_line);
    assert_eq!(walker_line.counter_count(walker, CounterKind::Loyalty), 2);

    aim(&mut g, Target::Card(victim));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Exile);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(victim).zone, Zone::Battlefield);
    assert_eq!(stale.object_view(victim).damage, 0);
    settle(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
}
