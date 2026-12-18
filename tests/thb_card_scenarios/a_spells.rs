//! Target eligibility, resolution, escape payments and private selection.
use super::a_constellation::target;
use super::a_creatures::{cleanup, declare, passes, scry};
use super::a_grave::play;
use crate::support::*;
use crate::thb::{aim, branch, escape_action, pay_escape};
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[test]
fn revoke_exiles_even_an_indestructible_artifact_or_enchantment() {
    let p = Player::P1;
    let mut g = scenario(p);
    let artifact = put(&mut g, p, "Soul-Guide Lantern", Zone::Battlefield);
    let god = put(&mut g, p.other(), "Heliod, Sun-Crowned", Zone::Battlefield);
    let creature = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Revoke Existence", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(creature));
    for id in [artifact, god] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Exile);
    }
}

pub(super) fn scry_two(g: &mut Game, p: Player) {
    let seen = scry(g, p, 2);
    for (card, destination) in [
        (seen[0], LibraryDestination::Bottom),
        (seen[1], LibraryDestination::Top),
    ] {
        branch(g, Action::ArrangeLibrary { card, destination });
    }
    let deck = &g.state.players[p.index()].library;
    assert_eq!(deck.first(), Some(&seen[0]));
    assert_eq!(deck.last(), Some(&seen[1]));
}

#[test]
fn chain_shrinks_before_scrying_and_neither_effect_happens_for_a_stale_target() {
    let p = Player::P1;
    let mut g = scenario(p);
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Chain to Memory", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(victim)));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Hand);
    stale.move_object(victim, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stats(&stale, victim), (2, 2));
    passes(&mut g);
    assert_eq!(stats(&g, victim), (-2, 2));
    scry_two(&mut g, p);
    settle(&mut g);
    cleanup(&mut g);
    assert_eq!(stats(&g, victim), (2, 2));
}

#[test]
fn divine_exiles_only_a_countered_creature_or_enchantment_while_drain_scries_even_if_uncounterable()
{
    let p = Player::P0;
    let q = p.other();
    for name in [
        "Bear Cub",
        "Glorious Anthem",
        "Divination",
        "Hullbreaker Horror",
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, spell, None);
        act(&mut g, Action::Pass);
        let mut drain = g.clone();
        let counter = put(&mut drain, q, "Memory Drain", Zone::Hand);
        cast(&mut drain, counter, Some(Target::Spell(spell)));
        passes(&mut drain);
        let can_counter = name != "Hullbreaker Horror";
        assert_eq!(
            drain.object_view(spell).zone,
            if can_counter {
                Zone::Graveyard
            } else {
                Zone::Stack
            }
        );
        scry_two(&mut drain, q);
        settle(&mut drain);
        assert_eq!(drain.on_battlefield(spell), !can_counter);
        let divine = put(&mut g, q, "Deny the Divine", Zone::Hand);
        if name == "Divination" {
            reject(&mut g, Action::AnnounceCast { card: divine });
            continue;
        }
        cast(&mut g, divine, Some(Target::Spell(spell)));
        settle(&mut g);
        assert_eq!(
            g.object_view(spell).zone,
            if can_counter {
                Zone::Exile
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn dismissal_checks_opposing_control_and_scorn_returns_zero_to_three_distinct_objects() {
    let p = Player::P1;
    let mut root = scenario(p);
    let own = put(&mut root, p, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut root, p, "Hill Giant", Zone::Battlefield);
    root.change_controller(root.object_ref(stolen), p.other());
    let enchant = put(&mut root, p.other(), "Glorious Anthem", Zone::Battlefield);
    let dual = put(&mut root, p.other(), "Nyxborn Courser", Zone::Battlefield);
    let land = put(&mut root, p.other(), "Island", Zone::Battlefield);

    let mut instant = root.clone();
    let dismissal = put(&mut instant, p, "Stern Dismissal", Zone::Hand);
    act(&mut instant, Action::AnnounceCast { card: dismissal });
    reject(&mut instant, target(own));
    reject(&mut instant, target(land));
    for card in [stolen, enchant] {
        let mut g = instant.clone();
        aim(&mut g, Target::Card(card));
        pay(&mut g);
        let mut lost = g.clone();
        lost.change_controller(lost.object_ref(card), p);
        settle(&mut lost);
        assert!(lost.on_battlefield(card));
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand);
        assert_eq!(g.hand_count(if card == stolen { p } else { p.other() }), 1);
    }

    let scorn = put(&mut root, p, "Sea God's Scorn", Zone::Hand);
    act(&mut root, Action::AnnounceCast { card: scorn });
    reject(&mut root, target(land));
    let mut none = root.clone();
    branch(&mut none, Action::FinishTargets);
    pay(&mut none);
    settle(&mut none);
    assert!(none.on_battlefield(own));
    branch(&mut root, target(own));
    reject(&mut root, target(own));
    act(&mut root, target(stolen));
    act(&mut root, target(enchant));
    reject(&mut root, target(dual));
    if root.legal_actions().contains(&Action::FinishTargets) {
        act(&mut root, Action::FinishTargets);
    }
    pay(&mut root);
    let mut stale = root.clone();
    stale.move_object(stolen, Zone::Exile);
    stale.move_object(stolen, Zone::Battlefield);
    settle(&mut stale);
    assert!(stale.on_battlefield(stolen));
    assert_eq!(stale.object_view(own).zone, Zone::Hand);
    assert_eq!(stale.object_view(enchant).zone, Zone::Hand);
    settle(&mut root);
    assert_eq!(root.hand_count(p), 2);
    assert_eq!(root.hand_count(p.other()), 1);
    assert!(root.on_battlefield(dual));
}

pub(super) fn escape(
    g: &mut Game,
    p: Player,
    id: CardId,
    target: Option<Target>,
    mana: Mana,
    fuel: &[CardId],
) {
    let action = escape_action(g, id, None);
    g.state.players[p.index()].mana = mana;
    g.state.players[p.index()].mana[5] -= 1;
    reject(g, action.clone());
    g.state.players[p.index()].mana = mana;
    branch(g, action);
    if let Some(target) = target {
        aim(g, target);
    }
    pay_escape(g, fuel);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(fuel.iter().all(|&id| g.object_view(id).zone == Zone::Exile));
    assert_eq!(g.object_view(id).zone, Zone::Stack);
}

#[test]
fn glimpse_can_escape_on_an_opponents_turn_with_five_other_cards() {
    let p = Player::P0;
    let mut g = scenario(p.other());
    let spell = put(&mut g, p, "Glimpse of Freedom", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, spell, None);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    act(&mut g, Action::Pass);
    let mut fuel: Vec<_> = (0..4)
        .map(|_| put(&mut g, p, "Forest", Zone::Graveyard))
        .collect();
    let action = escape_action(&g, spell, None);
    reject(&mut g, action);
    fuel.push(put(&mut g, p, "Island", Zone::Graveyard));
    escape(&mut g, p, spell, None, [0, 1, 0, 0, 0, 2], &fuel);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn sleep_taps_and_freezes_one_untap_including_an_already_tapped_escape_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    g.tap_objects(&[second]);
    let spell = put(&mut g, p, "Sleep of the Dead", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(first)));
    settle(&mut g);
    assert!(g.object_view(first).tapped);
    let fuel = [(); 3].map(|_| put(&mut g, p, "Forest", Zone::Graveyard));
    let mut off = g.clone();
    off.state.active = p.other();
    let action = escape_action(&off, spell, None);
    reject(&mut off, action);
    escape(
        &mut g,
        p,
        spell,
        Some(Target::Card(second)),
        [0, 1, 0, 0, 0, 2],
        &fuel,
    );
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    g.state.active = p.other();
    for tapped in [true, false] {
        assert!(!g.untap_active_player());
        for id in [first, second] {
            assert_eq!(g.object_view(id).tapped, tapped);
        }
    }
}

#[test]
fn oblivion_can_mill_its_own_escape_cost_and_then_target_the_opponent() {
    let p = Player::P1;
    let mut g = scenario(p);
    let fuel = g.state.players[p.index()].library[4..].to_vec();
    let spell = put(&mut g, p, "Sweet Oblivion", Zone::Hand);
    cast(&mut g, spell, Some(Target::Player(p)));
    settle(&mut g);
    assert!(
        fuel.iter()
            .all(|&id| g.object_view(id).zone == Zone::Graveyard)
    );
    assert_eq!(g.state.players[p.index()].library.len(), 4);
    escape(
        &mut g,
        p,
        spell,
        Some(Target::Player(p.other())),
        [0, 1, 0, 0, 0, 3],
        &fuel,
    );
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].library.len(), 4);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn thirst_draws_first_and_discarding_two_is_legal_even_with_an_enchantment() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Nyxborn Courser", Zone::Library);
    let aura = put(&mut g, p, "Indomitable Will", Zone::Library);
    let land = put(&mut g, p, "Forest", Zone::Library);
    play(&mut g, p, "Thirst for Meaning");
    assert_eq!(g.hand_count(p), 3);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    assert!(g.observe(p.other()).effect_choice.is_none());
    reject(&mut g, Action::Discard { card: land });
    for card in [body, aura] {
        let mut one = g.clone();
        branch(&mut one, Action::Discard { card });
        settle(&mut one);
        assert_eq!(one.hand_count(p), 2);
        assert_eq!(one.object_view(card).zone, Zone::Graveyard);
    }
    branch(&mut g, Action::DeclineEffectPayment);
    assert!(g.observe(p.other()).effect_choice.is_none());
    act(&mut g, Action::Discard { card: aura });
    reject(&mut g, Action::Discard { card: aura });
    act(&mut g, Action::Discard { card: land });
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
    assert_eq!(g.object_view(body).zone, Zone::Hand);
}

#[test]
fn mystic_mills_the_actual_damage_once_even_when_a_single_event_hits_two_recipients() {
    let p = Player::P1;
    let mut root = scenario(p);
    let mystic = play(&mut root, p, "Towering-Wave Mystic");
    let bear = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    let pump = put(&mut root, p, "Fully Grown", Zone::Hand);
    cast(&mut root, pump, Some(Target::Card(mystic)));
    settle(&mut root);
    assert_eq!(stats(&root, mystic), (5, 4));
    for shield in [false, true] {
        let mut g = root.clone();
        if shield {
            g.add_counter(bear, CounterKind::Shield, 1);
        }
        let spell = put(&mut g, p, "Ram Through", Zone::Hand);
        announce(&mut g, spell, &[Target::Card(mystic), Target::Card(bear)]);
        passes(&mut g);
        assert_eq!(g.state.players[p.other().index()].life, STARTING_LIFE - 3);
        assert_eq!(g.on_battlefield(bear), shield);
        aim(&mut g, Target::Player(p));
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(mystic, Zone::Hand);
        settle(&mut g);
        assert_eq!(
            g.state.players[p.index()].library.len(),
            if shield { 5 } else { 3 }
        );
        assert_eq!(g.state.players[p.other().index()].library.len(), 8);
    }

    let mut g = scenario(p);
    let mystic = put(&mut g, p, "Towering-Wave Mystic", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    declare(&mut g, &[mystic]);
    passes(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker: mystic,
            blocker,
        },
    );
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.object_view(mystic).zone, Zone::Graveyard);
    aim(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].library.len(), 6);
}

#[test]
fn thirst_discards_as_many_as_possible_after_empty_draws_are_skipped() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Living Conundrum", Zone::Battlefield);
    let cards = g.state.players[p.index()].library.clone();
    for &id in &cards[1..] {
        g.move_object(id, Zone::Exile);
    }
    play(&mut g, p, "Thirst for Meaning");
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut g, Action::DeclineEffectPayment);
    }
    if g.legal_actions()
        .contains(&Action::Discard { card: cards[0] })
    {
        branch(&mut g, Action::Discard { card: cards[0] });
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    assert_eq!(g.object_view(cards[0]).zone, Zone::Graveyard);
    assert_eq!(g.outcome(), None);
}
