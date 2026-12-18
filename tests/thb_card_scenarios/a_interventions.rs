//! Modal X, exact target counts and the live protections from Thryx.
use super::a_constellation::target;
use super::a_creatures::passes;
use super::a_grave::play;
use super::a_spells::scry_two;
use super::a_stack::priority;
use crate::support::*;
use crate::thb::{aim, branch};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn mode(g: &mut Game, p: Player, name: &str, mode: u16) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    branch(g, Action::AnnounceCast { card });
    reject(g, Action::ChooseMode { mode: 2 });
    branch(g, Action::ChooseMode { mode });
    card
}

#[test]
fn heliod_requires_exactly_x_different_targets_and_funds_their_individual_taxes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let rock = put(&mut g, p, "Soul-Guide Lantern", Zone::Battlefield);
    let anthem = put(&mut g, p.other(), "Glorious Anthem", Zone::Battlefield);
    let callaphe = put(
        &mut g,
        p.other(),
        "Callaphe, Beloved of the Sea",
        Zone::Battlefield,
    );
    let wrong = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 3];
    let spell = mode(&mut g, p, "Heliod's Intervention", 0);
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut zero = g.clone();
    branch(&mut zero, Action::ChooseX { value: 0 });
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.players[p.index()].mana, [0, 0, 0, 0, 0, 3]);
    assert!(zero.on_battlefield(rock));
    branch(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, target(wrong));
    branch(&mut g, target(anthem));
    for invalid in [target(anthem), target(callaphe), Action::FinishTargets] {
        reject(&mut g, invalid);
    }
    aim(&mut g, Target::Card(rock));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.stack[0].mana_value(), 4);
    let mut stale = g.clone();
    stale.move_object(anthem, Zone::Hand);
    stale.move_object(anthem, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(anthem));
    assert_eq!(stale.object_view(rock).zone, Zone::Graveyard);
    settle(&mut g);
    for id in [spell, rock, anthem] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert!(g.on_battlefield(callaphe));
}

#[test]
fn heliods_life_mode_doubles_x_and_a_retargeted_copy_keeps_both_mode_and_x() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mut zero = g.clone();
    mode(&mut zero, p, "Heliod's Intervention", 1);
    branch(&mut zero, Action::ChooseX { value: 0 });
    aim(&mut zero, Target::Player(p.other()));
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.players[p.other().index()].life, STARTING_LIFE);
    play(&mut g, p, "Galvanic Iteration");
    g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 3];
    mode(&mut g, p, "Heliod's Intervention", 1);
    branch(&mut g, Action::ChooseX { value: 3 });
    aim(&mut g, Target::Player(p));
    pay(&mut g);
    passes(&mut g);
    branch(
        &mut g,
        Action::SetStackTarget {
            index: 0,
            target: Target::Player(p.other()),
        },
    );
    branch(&mut g, Action::FinishStackTargets);
    let copy = g.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!((copy.mode, copy.x), (Some(1), Some(3)));
    settle(&mut g);
    for who in [p, p.other()] {
        assert_eq!(g.state.players[who.index()].life, STARTING_LIFE + 6);
    }
}

#[test]
fn thassa_looks_privately_and_can_take_up_to_two_even_when_x_exceeds_the_library() {
    let p = Player::P0;
    for x in [0u32, 1, 4, 9] {
        let mut g = scenario(p);
        let library = g.state.players[p.index()].library.clone();
        g.state.players[p.index()].mana = [0, 2, 0, 0, 0, x];
        mode(&mut g, p, "Thassa's Intervention", 0);
        reject(&mut g, Action::ChooseX { value: x + 1 });
        branch(&mut g, Action::ChooseX { value: x });
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        passes(&mut g);
        let looked = (x as usize).min(library.len());
        if looked == 0 {
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].library, library);
            continue;
        }
        let pick = g.observe(p).library_selection.unwrap();
        assert_eq!(pick.remaining.len(), looked);
        assert!(g.observe(p.other()).library_selection.is_none());
        if looked < library.len() {
            reject(&mut g, Action::SelectLibrary { card: library[0] });
        }
        for take in 0..=looked.min(2) {
            let mut child = g.clone();
            for &card in library.iter().rev().take(take) {
                branch(&mut child, Action::SelectLibrary { card });
            }
            if take == 2 && looked > 2 {
                reject(&mut child, Action::SelectLibrary { card: library[5] });
            }
            if child
                .legal_actions()
                .contains(&Action::FinishLibrarySelection)
            {
                branch(&mut child, Action::FinishLibrarySelection);
            }
            settle(&mut child);
            assert_eq!(child.hand_count(p), take);
            let deck = &child.state.players[p.index()].library;
            assert_eq!(&deck[looked - take..], &library[..library.len() - looked]);
            assert!(child.observe(p.other()).known_hand.is_empty());
            assert!(child.observe(p.other()).zone_reveals.is_empty());
            for &id in library.iter().rev().take(take) {
                assert_eq!(child.object_view(id).zone, Zone::Hand);
            }
        }
    }
}

#[test]
fn thassas_counter_mode_lets_the_controller_pay_twice_x_including_zero() {
    let p = Player::P1;
    let q = p.other();
    for x in [0u32, 2] {
        let mut g = scenario(q);
        let spell = put(&mut g, q, "Bear Cub", Zone::Hand);
        let forest = put(&mut g, q, "Forest", Zone::Battlefield);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        mode(&mut g, p, "Thassa's Intervention", 1);
        branch(&mut g, Action::ChooseX { value: x });
        aim(&mut g, Target::Spell(spell));
        pay(&mut g);
        g.state.players[q.index()].mana = [0, 0, 0, 0, (2 * x).saturating_sub(1), 0];
        passes(&mut g);
        assert_eq!(g.actor(), Some(q));
        assert_eq!(g.observe(p).resolution_payment.unwrap().cost.generic, 2 * x);
        let mut decline = g.clone();
        branch(&mut decline, Action::DeclineResolutionMana);
        settle(&mut decline);
        assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
        let payment = Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 2 * x, 0],
        };
        if x != 0 {
            reject(&mut g, payment.clone());
            branch(&mut g, Action::TapMana { card: forest });
        }
        branch(&mut g, payment);
        assert_eq!(g.state.players[q.index()].mana, [0; 6]);
        settle(&mut g);
        assert!(g.on_battlefield(spell));
    }
}

#[test]
fn thryx_uses_mana_value_including_x_and_only_discounts_the_controllers_spells() {
    let p = Player::P0;
    for x in [2u32, 3] {
        let mut g = scenario(p);
        let storm = play(&mut g, p, "Thryx, the Sudden Storm");
        assert!(g.keywords(storm).contains(Keywords::FLYING));
        g.state.players[p.index()].mana = [2, 0, 0, 0, 0, 2];
        mode(&mut g, p, "Heliod's Intervention", 1);
        reject(&mut g, Action::ChooseX { value: 4 });
        branch(&mut g, Action::ChooseX { value: x });
        aim(&mut g, Target::Player(p));
        pay(&mut g);
        let spell = g.state.stack.last().unwrap();
        assert_eq!(spell.mana_value(), u64::from(2 + x));
        let id = spell.source.unwrap().id;
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let counter = put(&mut g, p.other(), "Counterspell", Zone::Hand);
        act(&mut g, Action::Pass);
        cast(&mut g, counter, Some(Target::Spell(id)));
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].life,
            STARTING_LIFE + if x == 3 { 6 } else { 0 }
        );
        let other = put(&mut g, p.other(), "Thryx, the Sudden Storm", Zone::Hand);
        act(&mut g, Action::Pass);
        g.state.players[p.other().index()].mana = [0, 2, 0, 0, 0, 2];
        reject(&mut g, Action::AnnounceCast { card: other });
    }
}

#[test]
fn flashing_in_thryx_can_protect_a_spell_already_on_the_stack_and_removal_ends_it() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Serra Angel", Zone::Hand);
    cast(&mut g, angel, None);
    act(&mut g, Action::Pass);
    let drain = put(&mut g, q, "Memory Drain", Zone::Hand);
    cast(&mut g, drain, Some(Target::Spell(angel)));
    priority(&mut g, p);
    let storm = play(&mut g, p, "Thryx, the Sudden Storm");
    assert!(g.on_battlefield(storm));
    for remove in [false, true] {
        let mut child = g.clone();
        if remove {
            priority(&mut child, q);
            let kill = put(&mut child, q, "Murder", Zone::Hand);
            cast(&mut child, kill, Some(Target::Card(storm)));
            passes(&mut child);
            assert_eq!(child.object_view(storm).zone, Zone::Graveyard);
        }
        passes(&mut child);
        assert_eq!(
            child.object_view(angel).zone,
            if remove { Zone::Graveyard } else { Zone::Stack }
        );
        scry_two(&mut child, q);
        settle(&mut child);
        assert_eq!(child.on_battlefield(angel), !remove);
    }
}
