//! Aura layers, granted abilities, attachment legality and escape.
use super::a_constellation::{soldiers, target};
use super::a_creatures::{activation, cleanup, declare, passes};
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn attach(g: &mut Game, p: Player, name: &str, host: CardId) -> CardId {
    let card = put(g, p, name, Zone::Hand);
    cast(g, card, Some(Target::Card(host)));
    settle(g);
    assert_eq!(
        g.object_view(card).attached_to,
        Some(g.object_ref(host)),
        "{name}"
    );
    card
}

#[test]
fn alseid_sacrifices_itself_then_chooses_a_color_for_a_controlled_creature_or_enchantment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let alseid = put(&mut g, p, "Alseid of Life's Bounty", Zone::Hand);
    cast(&mut g, alseid, None);
    settle(&mut g);
    assert!(g.keywords(alseid).contains(Keywords::LIFELINK));
    let bearer = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let aura = attach(&mut g, p, "Indomitable Will", bearer);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    act(&mut g, activation(alseid, 0));
    reject(&mut g, target(other));
    reject(&mut g, target(land));
    for recipient in [aura, bearer] {
        let mut ready = g.clone();
        aim(&mut ready, Target::Card(recipient));
        pay(&mut ready);
        assert_eq!(ready.object_view(alseid).zone, Zone::Graveyard);
        assert_eq!(ready.state.players[p.index()].mana, [0; 6]);
        passes(&mut ready);
        reject(&mut ready, Action::ChooseKeyword { index: 5 });
        for (index, keyword) in [
            Keywords::PROTECTION_WHITE,
            Keywords::PROTECTION_BLUE,
            Keywords::PROTECTION_BLACK,
            Keywords::PROTECTION_RED,
            Keywords::PROTECTION_GREEN,
        ]
        .into_iter()
        .enumerate()
        {
            let mut child = ready.clone();
            branch(
                &mut child,
                Action::ChooseKeyword {
                    index: index as u16,
                },
            );
            settle(&mut child);
            assert!(child.keywords(recipient).contains(keyword));
            let falls = recipient == bearer && index == 0;
            assert_eq!(
                child.object_view(aura).zone,
                if falls {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
            cleanup(&mut child);
            assert!(!child.keywords(recipient).contains(keyword));
        }
    }
}

#[test]
fn presence_grants_the_creature_controller_the_combat_damage_trigger() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let bearer = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let aura = attach(&mut g, p, "Commanding Presence", bearer);
    assert_eq!(stats(&g, bearer), (4, 4));
    assert!(g.keywords(bearer).contains(Keywords::FIRST_STRIKE));
    cleanup(&mut g);
    declare(&mut g, &[bearer]);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.step, Step::FirstStrikeDamage);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE - 4);
    assert_eq!(g.state.stack.last().unwrap().controller, q);
    g.move_object(aura, Zone::Hand);
    settle(&mut g);
    soldiers(&g, q, 1);
    soldiers(&g, p, 0);
    assert_eq!(stats(&g, bearer), (2, 2));
    assert!(!g.keywords(bearer).contains(Keywords::FIRST_STRIKE));
}

fn check_prevented(g: &Game, host: CardId, attacker: CardId) {
    let mut combat = g.clone();
    combat.state.active = combat.object_view(host).controller;
    combat.give_priority();
    combat.state.step = Step::Attackers;
    combat.state.pending = Pending::Attackers;
    reject(&mut combat, Action::Attack { card: host });
    let mut blocks = g.clone();
    declare(&mut blocks, &[attacker]);
    passes(&mut blocks);
    reject(
        &mut blocks,
        Action::Block {
            attacker,
            blocker: host,
        },
    );
}

#[test]
fn apathy_exiles_its_last_bearer_only_if_the_same_object_remains() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let aura = attach(&mut g, p, "Dreadful Apathy", bearer);
    check_prevented(&g, bearer, attacker);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    act(&mut g, activation(aura, 0));
    pay(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let mut attached = g.clone();
    settle(&mut attached);
    assert_eq!(attached.object_view(bearer).zone, Zone::Exile);
    assert_eq!(attached.object_view(aura).zone, Zone::Graveyard);
    g.move_object(aura, Zone::Graveyard);
    let mut stale = g.clone();
    stale.move_object(bearer, Zone::Exile);
    stale.move_object(bearer, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(bearer));
    settle(&mut g);
    assert_eq!(g.object_view(bearer).zone, Zone::Exile);
}

#[test]
fn four_tasks_replace_the_bearers_abilities_until_it_destroys_the_punishment() {
    let p = Player::P1;
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Sunmane Pegasus", Zone::Battlefield);
    let attacker = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let aura = attach(&mut g, p, "Heliod's Punishment", bearer);
    check_prevented(&g, bearer, attacker);
    let granted = Action::AnnounceAttachedAbility {
        grantor: g.object_ref(aura),
        ability: 0,
    };
    reject(&mut g, granted.clone());
    for before in (1..=4).rev() {
        g.state.priority = p.other();
        assert_eq!(g.counter_count(aura, CounterKind::Task), before);
        assert!(!g.keywords(bearer).contains(Keywords::FLYING));
        reject(&mut g, activation(bearer, 0));
        branch(&mut g, granted.clone());
        pay(&mut g);
        assert!(g.object_view(bearer).tapped);
        assert_eq!(g.counter_count(aura, CounterKind::Task), before);
        if before == 4 {
            let mut empty = g.clone();
            empty.pay_counters(aura, &Counters::of(CounterKind::Task, 4));
            settle(&mut empty);
            assert_eq!(empty.object_view(aura).zone, Zone::Graveyard);
            let mut stale = g.clone();
            stale.move_object(aura, Zone::Hand);
            settle(&mut stale);
            assert_eq!(stale.object_view(aura).zone, Zone::Hand);
            assert!(stale.keywords(bearer).contains(Keywords::FLYING));
        }
        settle(&mut g);
        assert_eq!(g.on_battlefield(aura), before > 1);
        g.untap_objects(&[bearer], untap_rules::UntapCause::Effect);
    }
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    assert!(g.keywords(bearer).contains(Keywords::FLYING));
    g.state.priority = p.other();
    reject(&mut g, granted);
    assert!(g.legal_actions().contains(&activation(bearer, 0)));
}

#[test]
fn flash_auras_distinguish_controller_limits_and_the_mantles_independent_entry_trigger() {
    let p = Player::P1;
    for (name, own, expected) in [
        ("Indomitable Will", false, (3, 4)),
        ("Starlit Mantle", true, (3, 3)),
    ] {
        let mut g = scenario(p.other());
        let mine = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let them = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let aura = put(&mut g, p, name, Zone::Hand);
        act(&mut g, Action::Pass);
        act(&mut g, Action::AnnounceCast { card: aura });
        if own {
            reject(&mut g, target(them));
        }
        let host = if own { mine } else { them };
        aim(&mut g, Target::Card(host));
        pay(&mut g);
        passes(&mut g);
        assert_eq!(stats(&g, host), expected);
        assert!(!g.keywords(host).contains(Keywords::HEXPROOF));
        assert_eq!(g.state.stack.len(), usize::from(own));
        let mut retained = g.clone();
        settle(&mut retained);
        assert_eq!(retained.keywords(host).contains(Keywords::HEXPROOF), own);
        cleanup(&mut retained);
        assert!(!retained.keywords(host).contains(Keywords::HEXPROOF));
        assert_eq!(stats(&retained, host), expected);
        g.move_object(aura, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(stats(&g, host), (2, 2));
        assert_eq!(g.keywords(host).contains(Keywords::HEXPROOF), own);
    }
}

#[test]
fn blessing_checks_for_an_enchantment_or_aura_at_resolution() {
    let p = Player::P0;
    for (name, add_aura, protected) in [
        ("Bear Cub", false, false),
        ("Bear Cub", true, true),
        ("Nyxborn Courser", false, true),
    ] {
        let mut g = scenario(p);
        let host = put(&mut g, p, name, Zone::Battlefield);
        let spell = put(&mut g, p, "Karametra's Blessing", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(host)));
        if add_aura {
            let aura = put(&mut g, p.other(), "Indomitable Will", Zone::Hand);
            act(&mut g, Action::Pass);
            cast(&mut g, aura, Some(Target::Card(host)));
            passes(&mut g);
        }
        let (power, toughness) = stats(&g, host);
        settle(&mut g);
        assert_eq!(stats(&g, host), (power + 2, toughness + 2));
        for k in [Keywords::HEXPROOF, Keywords::INDESTRUCTIBLE] {
            assert_eq!(g.keywords(host).contains(k), protected);
        }
        cleanup(&mut g);
        assert_eq!(stats(&g, host), (power, toughness));
        assert_eq!(g.keywords(host), Keywords::NONE);
    }
}

#[test]
fn eyes_escape_requires_a_legal_creature_and_two_other_cards() {
    let p = Player::P1;
    let mut g = scenario(p);
    let eyes = put(&mut g, p, "Sentinel's Eyes", Zone::Graveyard);
    let fuel = [0, 1].map(|_| put(&mut g, p, "Forest", Zone::Graveyard));
    let escape = escape_action(&g, eyes, None);
    reject(&mut g, escape.clone());
    let host = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 0];
    branch(&mut g, escape);
    aim(&mut g, Target::Card(host));
    pay_escape(&mut g, &fuel);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    for card in fuel {
        assert_eq!(g.object_view(card).zone, Zone::Exile);
    }
    settle(&mut g);
    assert_eq!(g.object_view(eyes).attached_to, Some(g.object_ref(host)));
    assert_eq!(stats(&g, host), (3, 3));
    assert!(g.keywords(host).contains(Keywords::VIGILANCE));
    g.move_object(host, Zone::Hand);
    g.state_based_actions();
    assert_eq!(g.object_view(eyes).zone, Zone::Graveyard);
}

#[test]
fn fish_remains_an_enchantment_and_keeps_counters_and_later_grants() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Alseid of Life's Bounty", Zone::Battlefield);
    g.add_counter(host, CounterKind::PlusOne, 1);
    let fish = attach(&mut g, p, "Ichthyomorphosis", host);
    let view = g.object_view(host);
    assert_eq!(
        (view.kinds, view.colors, stats(&g, host)),
        (1 | 32, 2, (1, 2))
    );
    assert!(view.has_subtype("Fish") && !view.has_subtype("Nymph"));
    assert!(!view.keywords.contains(Keywords::LIFELINK));
    reject(&mut g, activation(host, 0));
    attach(&mut g, p, "Sentinel's Eyes", host);
    assert!(g.keywords(host).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&g, host), (2, 3));
    g.move_object(fish, Zone::Hand);
    let original = g.object_view(host);
    assert!(original.has_subtype("Nymph") && !original.has_subtype("Fish"));
    assert_eq!(original.colors, 1);
    assert!(g.keywords(host).contains(Keywords::LIFELINK));
    assert_eq!(stats(&g, host), (3, 3));
}

#[test]
fn stars_enchantment_has_no_power_for_hawkeye() {
    let p = Player::P0;
    let q = Player::P1;
    for (enchant, expected) in [(false, 16), (true, 18)] {
        let mut g = scenario(p);
        let hawk = put(&mut g, p, "Hawkeye, Young Avenger", Zone::Battlefield);
        if enchant {
            attach(&mut g, p, "One with the Stars", hawk);
            assert_eq!(g.object_view(hawk).kinds, 32);
        }
        let shock = put(&mut g, p, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Player(q)));
        settle(&mut g);
        assert_eq!(
            g.state.players[q.index()].life,
            expected,
            "enchanted = {enchant}"
        );
    }
}

#[test]
fn stars_removes_vadriks_power_discount() {
    let p = Player::P0;
    for enchant in [false, true] {
        let mut g = scenario(p);
        let v = put(&mut g, p, "Vadrik, Astral Archmage", Zone::Hand);
        cast(&mut g, v, None);
        settle(&mut g);
        if enchant {
            attach(&mut g, p, "One with the Stars", v);
            assert_eq!(g.object_view(v).kinds, 32);
        }
        let spell = put(&mut g, p, "Quick Study", Zone::Hand);
        g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 0];
        let can_cast = g.legal_actions().iter().any(|a| {
            matches!(
                a,
                Action::Cast { card, .. } | Action::AnnounceCast { card } if *card == spell
            )
        });
        if can_cast {
            cast(&mut g, spell, None);
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
        }
        assert_eq!(can_cast, !enchant, "enchanted = {enchant}");
    }
}

#[test]
fn stars_preserves_liberators_counters_until_it_is_a_creature_again() {
    let p = Player::P0;
    let mut g = scenario(p);
    let lib = put(
        &mut g,
        p,
        "Liberator, Urza's Battlethopter",
        Zone::Battlefield,
    );
    let stars = attach(&mut g, p, "One with the Stars", lib);
    assert_eq!(g.object_view(lib).kinds, 32);
    let before = g.counter_count(lib, CounterKind::PlusOne);
    let spell = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(Player::P1)));
    settle(&mut g);
    assert_eq!(g.counter_count(lib, CounterKind::PlusOne), before + 1);
    assert_eq!(stats(&g, lib), (0, 0));
    g.move_object(stars, Zone::Hand);
    let counters = i128::from(before) + 1;
    assert_eq!(stats(&g, lib), (1 + counters, 2 + counters));
}

#[test]
fn stars_preserves_abilities_colors_and_enchantment_subtypes_and_drops_illegal_auras() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p.other(), "Sunmane Pegasus", Zone::Battlefield);
    let aura = attach(&mut g, p, "Indomitable Will", host);
    let mut on_aura = g.clone();
    attach(&mut on_aura, p, "One with the Stars", aura);
    assert!(on_aura.has_subtype(aura, "Aura"));
    assert_eq!(stats(&on_aura, host), (3, 5));
    let stars = attach(&mut g, p, "One with the Stars", host);
    let view = g.object_view(host);
    assert_eq!((view.kinds, view.colors), (32, 1));
    assert!(!view.has_subtype("Pegasus") && view.keywords.contains(Keywords::FLYING));
    assert_eq!(g.object_view(aura).zone, Zone::Graveyard);
    g.move_object(stars, Zone::Hand);
    assert!(g.is_creature(host) && g.has_subtype(host, "Pegasus"));
    assert_eq!(stats(&g, host), (2, 3));
}

#[test]
fn stars_keeps_an_animated_land_enchanted_after_the_animation_expires() {
    let p = Player::P0;
    let mut g = scenario(p);
    let foundry = put(&mut g, p, "Mishra's Foundry", Zone::Battlefield);
    act(&mut g, activation(foundry, 1));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(foundry).kinds, 1 | 2 | 16);
    let stars = attach(&mut g, p, "One with the Stars", foundry);
    assert_eq!(g.object_view(foundry).kinds, 32);
    assert!(!g.has_subtype(foundry, "Assembly-Worker"));
    cleanup(&mut g);
    assert_eq!(g.object_view(foundry).kinds, 32);
    assert_eq!(
        g.object_view(stars).attached_to,
        Some(g.object_ref(foundry))
    );
    g.move_object(stars, Zone::Hand);
    assert_eq!(g.object_view(foundry).kinds, 2);
}
