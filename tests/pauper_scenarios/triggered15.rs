//! Printed suspend from hand, the upkeep countdown, and the resulting permanent.
use crate::flows::{advance, apply_raw_and_index, resolve, start_step};
use crate::keywords::{pass_pair, pay_activation, triggered};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;
const W: Mana = [1, 0, 0, 0, 0, 0];
const U: Mana = [0, 1, 0, 0, 0, 0];
const R: Mana = [0, 0, 0, 1, 0, 0];
const G: Mana = [0, 0, 0, 0, 1, 0];

fn suspend(g: &mut Game, name: &str, time: u64, payment: Mana) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    g.state.players[P.index()].mana = payment;
    let object = g.object_ref(card);
    act(g, Action::AnnounceSuspend { object });
    apply_raw_and_index(g, Action::PaySuspend { payment });
    assert_eq!(g.object_view(card).zone, Zone::Exile, "{name}");
    assert!(g.state.stack.is_empty());
    assert_eq!(g.state.players[P.index()].mana, [0; 6]);
    let object = g.object_ref(card);
    for left in (1..=time).rev() {
        assert_eq!(g.counter_count(card, CounterKind::Time), left, "{name}");
        start_step(g, Step::Upkeep);
        if left > 1 {
            resolve(g);
        }
    }
    advance(g, |g| {
        matches!(g.state.pending, Pending::ResolutionCasts { .. })
    });
    assert_eq!(g.counter_count(card, CounterKind::Time), 0);
    act(
        g,
        Action::CastExiledDuringResolution {
            object,
            face: CastFace::Normal,
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    act(g, Action::PayCosts { payment: [0; 6] });
    act(g, Action::FinishResolutionCasts);
    resolve(g);
    assert!(g.on_battlefield(card), "{name}");
    assert!(g.keywords(card).contains(Keywords::HASTE), "{name}");
    card
}

#[test]
fn suspended_creatures_keep_their_keywords_and_gain_haste() {
    for (name, time, payment, keyword, body) in [
        ("Durkwood Baloth", 5, G, Keywords::NONE, (5, 5)),
        (
            "Errant Ephemeron",
            4,
            [0, 1, 0, 0, 0, 1],
            Keywords::FLYING,
            (4, 4),
        ),
        ("Gargadon", 4, [0, 0, 0, 1, 0, 1], Keywords::TRAMPLE, (7, 5)),
        (
            "Giant Dustwasp",
            4,
            [0, 0, 0, 0, 1, 1],
            Keywords::FLYING,
            (3, 3),
        ),
        ("Keldon Halberdier", 4, R, Keywords::FIRST_STRIKE, (4, 1)),
    ] {
        let mut g = scenario(P);
        let id = suspend(&mut g, name, time, payment);
        assert_eq!(stats(&g, id), body);
        if keyword != Keywords::NONE {
            assert!(g.keywords(id).contains(keyword), "{name}");
        }
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::Attack { card: id });
        let mut paid = scenario(P);
        let ordinary = play(&mut paid, name);
        resolve(&mut paid);
        assert!(!paid.keywords(ordinary).contains(Keywords::HASTE));
        advance(&mut paid, |g| g.state.pending == Pending::Attackers);
        reject(&mut paid, Action::Attack { card: ordinary });
    }
}

#[test]
fn giant_taps_nonwhite_creatures_on_both_sides() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Gingerbrute", Zone::Battlefield);
    let white = put(&mut g, Q, "Bishop's Soldier", Zone::Battlefield);
    let giant = suspend(&mut g, "Ivory Giant", 5, W);
    assert!(g.object_view(own).tapped && g.object_view(other).tapped);
    assert!(!g.object_view(white).tapped && !g.object_view(giant).tapped);
}

#[test]
fn knight_strengthens_only_other_allies() {
    let mut g = scenario(P);
    let mine = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let knight = suspend(&mut g, "Knight of Old Benalia", 5, W);
    assert_eq!(stats(&g, mine), (3, 3));
    assert_eq!(stats(&g, foe), (2, 2));
    assert_eq!(stats(&g, knight), (3, 3));
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    act(&mut g, Action::FinishAttackers);
    advance(&mut g, |g| {
        g.state.active == Q && g.state.step == Step::Upkeep
    });
    assert_eq!(stats(&g, mine), (2, 2));
}

#[test]
fn shaman_rechecks_your_tapped_lands() {
    let mut g = scenario(P);
    let their_land = put(&mut g, Q, "Island", Zone::Battlefield);
    g.tap_objects(&[their_land]);
    suspend(&mut g, "Nantuko Shaman", 1, [0, 0, 0, 0, 2, 2]);
    assert_eq!(g.hand_count(P), 1);
    let mut g = scenario(P);
    let land = put(&mut g, P, "Island", Zone::Battlefield);
    play(&mut g, "Nantuko Shaman");
    pass_pair(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    act(&mut g, Action::TapMana { card: land });
    resolve(&mut g);
    assert_eq!(g.hand_count(P), 0);
    play(&mut g, "Nantuko Shaman");
    pass_pair(&mut g);
    assert!(g.state.stack.is_empty());
}

#[test]
fn sower_can_tap_for_each_color_immediately() {
    let mut g = scenario(P);
    let card = suspend(&mut g, "Rift Sower", 2, G);
    for index in 0..6 {
        let mut fork = g.clone();
        let mut production = [0; 6];
        production[index] = 1;
        let action = Action::ActivateMana {
            card,
            ability: 0,
            production,
            payment: [0; 6],
            counter_payment: Counters::default(),
        };
        if index == 5 {
            reject(&mut fork, action);
        } else {
            act(&mut fork, action);
            assert_eq!(fork.state.players[P.index()].mana, production);
            assert!(fork.object_view(card).tapped);
        }
    }
}

#[test]
fn suspended_creatures_can_still_pay_to_grow() {
    for (name, time, mana, base, boosted) in [
        ("Shade of Trokair", 3, W, (1, 2), (2, 3)),
        ("Viscerid Deepwalker", 4, U, (2, 3), (3, 3)),
    ] {
        let mut g = scenario(P);
        let id = suspend(&mut g, name, time, mana);
        assert_eq!(stats(&g, id), base);
        pay_activation(&mut g, id, 0, mana, None);
        resolve(&mut g);
        assert_eq!(stats(&g, id), boosted);
        advance(&mut g, |g| g.state.pending == Pending::Attackers);
        act(&mut g, Action::FinishAttackers);
        advance(&mut g, |g| {
            g.state.active == Q && g.state.step == Step::Upkeep
        });
        assert_eq!(stats(&g, id), base);
    }
}

#[test]
fn squid_taps_the_selected_players_lands() {
    for target in [P, Q] {
        let mut g = scenario(P);
        let other = put(&mut g, target.other(), "Swamp", Zone::Battlefield);
        let a = put(&mut g, target, "Mountain", Zone::Battlefield);
        let b = put(&mut g, target, "Forest", Zone::Battlefield);
        let bear = put(&mut g, target, "Bear Cub", Zone::Battlefield);
        let squid = play(&mut g, "Gulf Squid");
        triggered(&mut g, &[Target::Player(target)]);
        assert!(g.object_view(a).tapped && g.object_view(b).tapped);
        for id in [other, bear, squid] {
            assert!(!g.object_view(id).tapped);
        }
    }
}
