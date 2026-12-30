//! Devotion and protection are evaluated from the current battlefield.
use super::d_library::{P, Q, passes, play, target};
use crate::flows::{self, start_step};
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const KL: &str = "Klothys, God of Destiny";
const ATH: &str = "Athreos, Shroud-Veiled";
const HAK: &str = "Haktos the Unscarred";

#[test]
fn the_two_color_gods_count_their_combined_seven_symbols_and_keep_indestructible() {
    for (name, double, one, size) in [
        (ATH, "Eidolon of Inspiration", "Temple Thief", (4, 7)),
        (KL, "Colossal Dreadmaw", "Hill Giant", (4, 5)),
    ] {
        let mut g = scenario(P);
        let god = play(&mut g, name, None);
        settle(&mut g);
        assert!(!g.is_creature(god));
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
        for _ in 0..2 {
            put(&mut g, P, double, Zone::Battlefield);
        }
        put(&mut g, Q, double, Zone::Battlefield);
        put(&mut g, P, "Sea-Dasher Octopus", Zone::Battlefield);
        assert!(!g.is_creature(god));
        let last = put(&mut g, P, one, Zone::Battlefield);
        assert!(g.is_creature(god));
        assert_eq!(stats(&g, god), size);
        g.move_object(last, Zone::Hand);
        assert!(!g.is_creature(god));
        assert!(g.keywords(god).contains(Keywords::INDESTRUCTIBLE));
    }
}

#[test]
fn klothys_uses_the_card_kind_from_either_graveyard_only_on_own_first_main() {
    let mut g = scenario(P);
    let god = put(&mut g, P, KL, Zone::Battlefield);
    let land = put(&mut g, Q, "Scene of the Crime", Zone::Graveyard);
    let nonland = put(&mut g, P, "Opt", Zone::Graveyard);
    g.state.players[P.index()].mana = [0; 6];
    for (active, step) in [(Q, Step::Main1), (P, Step::Main2)] {
        let mut off = g.clone();
        off.state.active = active;
        start_step(&mut off, step);
        assert!(off.state.stack.is_empty() && off.state.pending == Pending::Priority);
    }
    start_step(&mut g, Step::Main1);
    reject(&mut g, target(god));
    let mut mana = g.clone();
    aim(&mut mana, Target::Card(land));
    passes(&mut mana);
    assert_eq!(mana.object_view(land).zone, Zone::Exile);
    reject(
        &mut mana,
        Action::ChooseMana {
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    for production in [[0, 0, 0, 1, 0, 0], [0, 0, 0, 0, 1, 0]] {
        let mut child = mana.clone();
        branch(&mut child, Action::ChooseMana { production });
        settle(&mut child);
        assert_eq!(child.state.players[P.index()].mana, production);
        for p in [P, Q] {
            assert_eq!(child.state.players[p.index()].life, 20);
        }
    }
    aim(&mut g, Target::Card(nonland));
    let mut stale = g.clone();
    stale.move_object(nonland, Zone::Hand);
    stale.move_object(nonland, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(nonland).zone, Zone::Graveyard);
    for p in [P, Q] {
        assert_eq!(stale.state.players[p.index()].life, 20);
    }
    settle(&mut g);
    assert_eq!(g.object_view(nonland).zone, Zone::Exile);
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    assert_eq!(g.state.players[P.index()].life, 22);
    assert_eq!(g.state.players[Q.index()].life, 18);
    assert!(g.state.objects[god as usize].dealt_damage_this_turn());
}

#[test]
fn athreos_marks_another_creature_then_steals_its_exact_graveyard_or_exile_arrival() {
    let mut g = scenario(P);
    let god = put(&mut g, P, ATH, Zone::Battlefield);
    let own = put(&mut g, P, "Victory's Envoy", Zone::Battlefield);
    put(&mut g, P, "Demon of Loathing", Zone::Battlefield);
    put(&mut g, P, "Temple Thief", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    assert!(g.is_creature(god));
    let mut off = g.clone();
    off.state.active = Q;
    start_step(&mut off, Step::End);
    assert!(off.state.stack.is_empty() && off.state.pending == Pending::Priority);
    start_step(&mut g, Step::End);
    reject(&mut g, target(god));
    assert!(g.legal_actions().contains(&target(own)));
    aim(&mut g, Target::Card(enemy));
    settle(&mut g);
    assert_eq!(g.counter_count(enemy, CounterKind::Coin), 1);
    for (spell, destination) in [
        ("Day of Judgment", Zone::Graveyard),
        ("Sunfall", Zone::Exile),
    ] {
        let mut child = g.clone();
        start_step(&mut child, Step::Main1);
        child.state.players[P.index()].mana = [8; 6];
        play(&mut child, spell, None);
        passes(&mut child);
        assert_eq!(child.object_view(enemy).zone, destination);
        assert_eq!(child.state.stack.len(), 1);
        let mut stale = child.clone();
        stale.move_object(enemy, Zone::Hand);
        stale.move_object(enemy, destination);
        settle(&mut stale);
        assert_eq!(stale.object_view(enemy).zone, destination);
        settle(&mut child);
        let returned = child.object_view(enemy);
        assert_eq!(
            (returned.zone, returned.owner, returned.controller),
            (Zone::Battlefield, Q, P)
        );
        assert_eq!(returned.counters.get(CounterKind::Coin), 0);
        assert_eq!(child.object_view(own).zone, destination);
        assert_eq!(child.on_battlefield(god), destination == Zone::Graveyard);
    }
}

#[test]
fn haktos_rolls_openly_on_each_entry_and_can_only_be_targeted_blocked_or_hurt_at_that_value() {
    let mut g = scenario(P);
    let id = play(&mut g, HAK, None);
    let defenders = ["Bear Cub", "Llanowar Visionary", "Hill Giant"]
        .map(|name| put(&mut g, Q, name, Zone::Battlefield));
    act(&mut g, Action::Pass);
    let mut rng = g.state.rng;
    let first = rng.below(3) + 2;
    branch(&mut g, Action::Pass);
    assert_eq!(rng, g.state.rng);
    assert_eq!(stats(&g, id), (6, 1));
    for viewer in [P, Q] {
        let choice = g
            .observe(viewer)
            .objects
            .iter()
            .find(|o| o.id == id)
            .unwrap()
            .entry_choice;
        assert_eq!(choice, Some(EntryChoiceValue::Number(first as u16)));
    }
    let haktos = g.object_ref(id);
    assert_eq!(
        g.aura_can_enchant(Card::from_name("Pacifism").unwrap(), P, haktos),
        first == 2
    );
    for (mv, attacker) in (2..=4).zip(defenders) {
        assert_eq!(g.can_block_pair(attacker, id), mv == first);
        assert_eq!(
            g.activation_target_matches(
                TargetRule::CREATURE,
                Q,
                g.object_ref(attacker),
                Target::Card(id)
            ),
            mv == first
        );
        let mut hit = g.clone();
        hit.apply_damage_batch(&[DamageEvent {
            source: hit.damage_source(attacker),
            target: Target::Card(id),
            amount: 1,
            combat: false,
            preventable: true,
        }]);
        hit.advance_replacements(true);
        assert_eq!(hit.object_view(id).damage, i128::from(mv == first));
    }
    let mut blink = g.clone();
    blink.move_object(id, Zone::Hand);
    cast(&mut blink, id, None);
    let next = rng.below(3) + 2;
    settle(&mut blink);
    assert_ne!(blink.object_ref(id), haktos);
    assert_eq!(blink.state.rng, rng);
    assert_eq!(
        blink.object_view(id).entry_choice,
        Some(EntryChoiceValue::Number(next as u16))
    );
    g.finish_cleanup();
    g.finish_cleanup();
    flows::advance(&mut g, |g| g.state.pending == Pending::Attackers);
    reject(&mut g, Action::FinishAttackers);
    branch(&mut g, Action::Attack { card: id });
    act(&mut g, Action::FinishAttackers);
    flows::advance(&mut g, |g| g.state.pending == Pending::Blockers);
    for (mv, blocker) in (2..=4).zip(defenders) {
        assert_eq!(
            g.legal_actions().contains(&Action::Block {
                blocker,
                attacker: id
            }),
            mv == first
        );
    }
}
