//! Combat tricks and graveyard costs using the printed cards.
use crate::{
    activation,
    flows::{advance, attack},
    forks::branch,
    passes,
    support::*,
    target_card,
};
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn both_bloodrush_costs_discard_before_damage_and_only_shaman_can_buy_itself_back() {
    for (name, price, pumped) in [
        ("Pyrewild Shaman", [0, 0, 0, 1, 0, 1], (5, 3)),
        ("Rubblebelt Maaka", [0, 0, 0, 1, 0, 0], (5, 5)),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let bear = put(&mut g, P, "Bear Cub", Zone::Battlefield);
        let idle = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        reject(&mut g, activation(card, 0));
        attack(&mut g, bear);
        g.state.players[0].mana = price;
        act(&mut g, activation(card, 0));
        reject(&mut g, target_card(idle));
        act(&mut g, target_card(bear));
        branch(&mut g, Action::PayCosts { payment: price });
        assert_eq!(g.state.players[0].mana, [0; 6]);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        assert_eq!(stats(&g, bear), (2, 2));
        settle(&mut g);
        assert_eq!(stats(&g, bear), pumped);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.state.players[1].life, 15);
        if name == "Pyrewild Shaman" {
            assert_eq!(g.state.stack.len(), 1);
            let payment = [0, 0, 0, 0, 0, 3];
            g.state.players[0].mana = payment;
            passes(&mut g);
            let mut decline = g.clone();
            branch(&mut decline, Action::DeclineResolutionMana);
            assert_eq!(decline.object_view(card).zone, Zone::Graveyard);
            assert_eq!(decline.state.players[0].mana, payment);
            branch(&mut g, Action::PayResolutionMana { payment });
            assert_eq!(g.object_view(card).zone, Zone::Hand);
            assert_eq!(g.state.players[0].mana, [0; 6]);
        } else {
            assert!(g.state.stack.is_empty());
        }
        g.finish_cleanup();
        assert_eq!(stats(&g, bear), (2, 2));
    }
}

#[test]
fn mossdog_reaches_a_flier_then_scavenges_only_at_sorcery_speed() {
    let mut g = scenario(P);
    let dog = put(&mut g, P, "Thrashing Mossdog", Zone::Battlefield);
    let flier = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    let mut combat = scenario(Q);
    let blocker = put(&mut combat, P, "Thrashing Mossdog", Zone::Battlefield);
    let drake = put(&mut combat, Q, "Wind Drake", Zone::Battlefield);
    attack(&mut combat, drake);
    advance(&mut combat, |g| g.state.pending == Pending::Blockers);
    branch(
        &mut combat,
        Action::Block {
            blocker,
            attacker: drake,
        },
    );
    act(&mut combat, Action::FinishBlockers);
    advance(&mut combat, |g| g.state.step == Step::CombatDamage);
    assert_eq!(combat.object_view(drake).zone, Zone::Graveyard);
    assert_eq!(combat.object_view(blocker).damage, 2);
    assert_eq!(stats(&combat, blocker), (3, 3));

    reject(&mut g, activation(dog, 0));
    g.move_object(dog, Zone::Graveyard);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 5];
    reject(&mut g, activation(dog, 0));
    let price = [0, 0, 0, 0, 2, 4];
    g.state.players[0].mana = price;
    g.state.step = Step::Upkeep;
    reject(&mut g, activation(dog, 0));
    g.state.step = Step::Main1;
    act(&mut g, activation(dog, 0));
    act(&mut g, target_card(flier));
    branch(&mut g, Action::PayCosts { payment: price });
    assert_eq!(g.object_view(dog).zone, Zone::Exile);
    assert_eq!(stats(&g, flier), (2, 2));
    settle(&mut g);
    assert_eq!(g.counter_count(flier, CounterKind::PlusOne), 3);
    assert_eq!(stats(&g, flier), (5, 5));
}

#[test]
fn skylasher_flashes_in_through_a_counter_and_blocks_a_blue_flier_without_damage() {
    let mut g = scenario(Q);
    let flier = put(&mut g, Q, "Wind Drake", Zone::Battlefield);
    let insect = put(&mut g, P, "Skylasher", Zone::Hand);
    let counter = put(&mut g, Q, "Essence Scatter", Zone::Hand);
    attack(&mut g, flier);
    act(&mut g, Action::Pass);
    g.state.players[0].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut g, insect, None);
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 1, 0, 0, 0, 1];
    cast(&mut g, counter, Some(Target::Spell(insect)));
    settle(&mut g);
    assert_eq!(g.object_view(counter).zone, Zone::Graveyard);
    assert_eq!(g.object_view(insect).zone, Zone::Battlefield);
    assert_eq!(stats(&g, insect), (2, 2));
    advance(&mut g, |g| g.state.pending == Pending::Blockers);
    branch(
        &mut g,
        Action::Block {
            blocker: insect,
            attacker: flier,
        },
    );
    act(&mut g, Action::FinishBlockers);
    advance(&mut g, |g| g.state.step == Step::CombatDamage);
    assert_eq!(g.object_view(flier).zone, Zone::Graveyard);
    assert_eq!(g.object_view(insect).damage, 0);
    assert_eq!(g.object_view(insect).zone, Zone::Battlefield);
    assert_eq!(g.state.players[0].life, 20);
}

#[test]
fn mending_touch_saves_even_an_opponents_creature_from_one_destruction() {
    let mut g = scenario(P);
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let land = put(&mut g, Q, "Island", Zone::Battlefield);
    let spell = put(&mut g, P, "Mending Touch", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target_card(land));
    branch(&mut g, target_card(bear));
    pay(&mut g);
    settle(&mut g);
    for expected in [Zone::Battlefield, Zone::Graveyard] {
        let shock = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, shock, Some(Target::Card(bear)));
        settle(&mut g);
        let view = g.object_view(bear);
        assert_eq!(view.zone, expected);
        if expected == Zone::Battlefield {
            assert!(view.tapped);
            assert_eq!(view.damage, 0);
        }
    }
}

#[test]
fn weapon_surge_overloads_without_targets_and_fixes_the_group_at_resolution() {
    let mut g = scenario(P);
    let spell = put(&mut g, P, "Weapon Surge", Zone::Hand);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    let mut normal = g.clone();
    act(&mut normal, Action::AnnounceCast { card: spell });
    reject(&mut normal, target_card(foe));
    act(&mut normal, target_card(ally));
    branch(
        &mut normal,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    let late = put(&mut normal, P, "Bear Cub", Zone::Battlefield);
    settle(&mut normal);
    assert_eq!(stats(&normal, ally), (3, 2));
    assert!(normal.keywords(ally).contains(Keywords::FIRST_STRIKE));
    assert_eq!(stats(&normal, late), (2, 2));

    branch(
        &mut g,
        Action::AnnounceOverload {
            card: spell,
            face: CastFace::Normal,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    reject(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    act(
        &mut g,
        Action::PayCosts {
            payment: [0, 0, 0, 1, 0, 1],
        },
    );
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    settle(&mut g);
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    for id in [ally, other] {
        assert_eq!(stats(&g, id), (3, 2));
        assert!(g.keywords(id).contains(Keywords::FIRST_STRIKE));
    }
    assert_eq!(stats(&g, late), (2, 2));
    assert_eq!(stats(&g, foe), (3, 3));
    assert!(!g.keywords(foe).contains(Keywords::FIRST_STRIKE));
    g.finish_cleanup();
    assert_eq!(stats(&g, ally), (2, 2));
    assert!(!g.keywords(other).contains(Keywords::FIRST_STRIKE));
}
