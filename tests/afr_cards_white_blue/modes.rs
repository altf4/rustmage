use super::*;
use crate::support::{act, cast, put, reject, scenario, settle};
use rustmage::{CounterKind, Keywords, Zone};

fn mode(game: &mut Game, card: CardId, index: u16) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseMode { mode: index });
}

#[test]
fn the_clerics_three_entry_modes_have_independent_targets_and_outcomes() {
    let p = Player::P1;
    let mut root = scenario(p);
    let cleric = put(&mut root, p, "Dawnbringer Cleric", Zone::Hand);
    let enchantment = put(&mut root, p.other(), "Wizard Class", Zone::Battlefield);
    let dead = put(&mut root, p.other(), "Grizzly Bears", Zone::Graveyard);
    cast(&mut root, cleric, None);
    pass_pair(&mut root);
    for index in 0..3 {
        let mut game = root.clone();
        act(&mut game, Action::ChooseMode { mode: index });
        match index {
            1 => {
                reject(&mut game, target(dead));
                act(&mut game, target(enchantment));
            }
            2 => {
                reject(&mut game, target(enchantment));
                act(&mut game, target(dead));
            }
            _ => {}
        }
        settle(&mut game);
        assert_eq!(
            game.observe(p).players[p.index()].life,
            if index == 0 { 22 } else { 20 }
        );
        assert_eq!(
            visible(&game, p, enchantment).zone,
            if index == 1 {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
        assert_eq!(
            visible(&game, p, dead).zone,
            if index == 2 {
                Zone::Exile
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn watch_and_paladin_affect_the_present_creatures_and_the_monk_counts_the_second_cast_once() {
    let p = Player::P0;
    let mut game = scenario(p);
    let monk = put(&mut game, p, "Monk of the Open Hand", Zone::Battlefield);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let paladin = put(&mut game, p, "Devoted Paladin", Zone::Hand);
    let watch = put(&mut game, p, "You Hear Something on Watch", Zone::Hand);
    let later = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, paladin, None);
    pass_pair(&mut game);
    let base = visible(&game, p, paladin).power;
    settle(&mut game);
    assert_eq!(visible(&game, p, paladin).power, base + 1);
    assert!(
        visible(&game, p, bear)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
    mode(&mut game, watch, 0);
    finish_announcement(&mut game);
    settle(&mut game);
    cast(&mut game, later, None);
    settle(&mut game);
    let snapshot = visible(&game, p, monk);
    assert_eq!(snapshot.counters.get(CounterKind::PlusOne), 1);
    assert_eq!((snapshot.power, visible(&game, p, bear).power), (4, 4));
    assert_eq!(visible(&game, p, later).power, 2);
    assert_eq!(visible(&game, p, foe).power, 2);
    next_main(&mut game, p.other());
    assert_eq!(visible(&game, p, monk).power, 2);
    assert_eq!(visible(&game, p, bear).power, 2);
    assert!(
        !visible(&game, p, bear)
            .keywords
            .contains(Keywords::VIGILANCE)
    );
}

#[test]
fn the_watch_damage_mode_requires_an_attacking_creature() {
    let p = Player::P1;
    let mut game = scenario(p.other());
    let attack = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let idle = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "You Hear Something on Watch", Zone::Hand);
    let lands = [0, 1].map(|_| put(&mut game, p, "Plains", Zone::Battlefield));
    let declare = Action::Attack { card: attack };
    advance_to(&mut game, &declare);
    act(&mut game, declare);
    act(&mut game, Action::FinishAttackers);
    if game.actor() != Some(p) {
        act(&mut game, Action::Pass);
    }
    for card in lands {
        act(&mut game, Action::TapMana { card });
    }
    mode(&mut game, spell, 1);
    reject(&mut game, target(idle));
    act(&mut game, target(attack));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(visible(&game, p, attack).zone, Zone::Graveyard);
    assert_eq!(game.observe(p).players[p.index()].life, 20);
}

#[test]
fn a_guard_can_tap_either_side_or_make_a_friendly_target_illegal_to_a_pending_spell() {
    let p = Player::P1;
    let mut root = scenario(p);
    let ally = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    let guard = put(&mut root, p, "You See a Guard Approach", Zone::Hand);
    let shock = put(&mut root, p.other(), "Shock", Zone::Hand);
    let mut tap = root.clone();
    mode(&mut tap, guard, 0);
    act(&mut tap, target(enemy));
    finish_announcement(&mut tap);
    settle(&mut tap);
    assert!(visible(&tap, p, enemy).tapped);
    act(&mut root, Action::Pass);
    cast(&mut root, shock, Some(Target::Card(ally)));
    if root.actor() != Some(p) {
        act(&mut root, Action::Pass);
    }
    mode(&mut root, guard, 1);
    reject(&mut root, target(enemy));
    act(&mut root, target(ally));
    finish_announcement(&mut root);
    settle(&mut root);
    let protected = visible(&root, p, ally);
    assert_eq!((protected.zone, protected.damage), (Zone::Battlefield, 0));
    assert!(protected.keywords.contains(Keywords::HEXPROOF));
    next_main(&mut root, p.other());
    assert!(
        !visible(&root, p, ally)
            .keywords
            .contains(Keywords::HEXPROOF)
    );
}

#[test]
fn river_bounces_a_nonland_or_gives_one_creature_unblockable_for_the_turn() {
    let p = Player::P0;
    let mut root = scenario(p);
    let ally = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut root, p.other(), "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut root, p, "Island", Zone::Battlefield);
    let enchantment = put(&mut root, p.other(), "Wizard Class", Zone::Battlefield);
    let spell = put(&mut root, p, "You Come to a River", Zone::Hand);
    let mut bounce = root.clone();
    mode(&mut bounce, spell, 0);
    reject(&mut bounce, target(land));
    act(&mut bounce, target(enchantment));
    finish_announcement(&mut bounce);
    settle(&mut bounce);
    assert_eq!(visible(&bounce, p.other(), enchantment).zone, Zone::Hand);
    mode(&mut root, spell, 1);
    assert!(root.legal_actions().contains(&target(enemy)));
    act(&mut root, target(ally));
    finish_announcement(&mut root);
    settle(&mut root);
    assert_eq!(visible(&root, p, ally).power, 3);
    let attack = Action::Attack { card: ally };
    advance_to(&mut root, &attack);
    act(&mut root, attack);
    act(&mut root, Action::FinishAttackers);
    advance_to(&mut root, &Action::FinishBlockers);
    reject(
        &mut root,
        Action::Block {
            blocker: enemy,
            attacker: ally,
        },
    );
    next_main(&mut root, p.other());
    assert_eq!(visible(&root, p, ally).power, 2);
}

#[test]
fn villains_lair_counters_a_stack_spell_or_draws_before_its_owners_discards() {
    let p = Player::P0;
    let mut root = scenario(p);
    let victim = put(&mut root, p, "Grizzly Bears", Zone::Hand);
    let spell = put(&mut root, p, "You Find the Villains' Lair", Zone::Hand);
    let kept = put(&mut root, p, "Hill Giant", Zone::Hand);
    let mut counter = root.clone();
    cast(&mut counter, victim, None);
    mode(&mut counter, spell, 0);
    act(
        &mut counter,
        Action::ChooseTarget {
            target: Target::Spell(victim),
        },
    );
    finish_announcement(&mut counter);
    settle(&mut counter);
    assert_eq!(visible(&counter, p, victim).zone, Zone::Graveyard);
    mode(&mut root, spell, 1);
    finish_announcement(&mut root);
    pass_pair(&mut root);
    assert_eq!(root.actor(), Some(p));
    let state = root.observe(p);
    assert_eq!(state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(state.players[p.index()].hand_count, 4);
    let drawn = state
        .objects
        .iter()
        .find(|o| o.owner == p && o.zone == Zone::Hand && o.card == rustmage::Card::Forest)
        .unwrap()
        .id;
    act(&mut root, Action::Discard { card: victim });
    act(&mut root, Action::Discard { card: drawn });
    settle(&mut root);
    assert_eq!(visible(&root, p, kept).zone, Zone::Hand);
    assert_eq!(visible(&root, p, drawn).zone, Zone::Graveyard);
    assert_eq!(root.observe(p).players[p.index()].hand_count, 2);
}
