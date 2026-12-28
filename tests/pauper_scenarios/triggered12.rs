//! Entry payments, optional card picks, and a delayed trigger for a flying attacker.
use crate::flows::{advance, attack, resolve};
use crate::keywords::pass_pair;
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;

#[test]
fn horde_must_sacrifice_without_a_paid_random_discard() {
    let mut empty = scenario(P);
    let id = play(&mut empty, "Balduvian Horde");
    resolve(&mut empty);
    assert_eq!(empty.object_view(id).zone, Zone::Graveyard);
    let mut g = scenario(P);
    let a = put(&mut g, P, "Island", Zone::Hand);
    let b = put(&mut g, P, "Swamp", Zone::Hand);
    let id = play(&mut g, "Balduvian Horde");
    pass_pair(&mut g);
    pass_pair(&mut g);
    let mut skip = g.clone();
    act(&mut skip, Action::ChooseOptional { accept: false });
    resolve(&mut skip);
    assert_eq!(skip.object_view(id).zone, Zone::Graveyard);
    assert_eq!(skip.hand_count(P), 2);
    crate::flows::apply_raw_and_index(&mut g, Action::ChooseOptional { accept: true });
    resolve(&mut g);
    assert!(g.on_battlefield(id));
    assert_eq!(g.hand_count(P), 1);
    assert_ne!(g.object_view(a).zone, g.object_view(b).zone);
    assert!(
        [a, b]
            .iter()
            .any(|id| g.object_view(*id).zone == Zone::Graveyard)
    );
}

#[test]
fn hussar_keeps_the_selection_even_without_white_mana() {
    for (payment, destination) in [
        ([1, 1, 0, 0, 0, 1], Zone::Battlefield),
        ([0, 1, 0, 0, 0, 2], Zone::Graveyard),
    ] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Island", Zone::Library);
        let b = put(&mut g, P, "Swamp", Zone::Library);
        let card = put(&mut g, P, "Bear Cub", Zone::Library);
        g.state.players[P.index()].mana = payment;
        let source = play(&mut g, "Court Hussar");
        advance(&mut g, |g| {
            g.legal_actions().contains(&Action::SelectLibrary { card })
        });
        act(&mut g, Action::SelectLibrary { card });
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            act(&mut g, Action::FinishLibrarySelection);
        }
        act(&mut g, Action::OrderLibraryBottom { card: b });
        if g.legal_actions()
            .contains(&Action::OrderLibraryBottom { card: a })
        {
            act(&mut g, Action::OrderLibraryBottom { card: a });
        }
        resolve(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand);
        assert_eq!(g.object_view(source).zone, destination);
        let bottom = &g.state.players[P.index()].library[..2];
        assert!(bottom.contains(&a) && bottom.contains(&b));
    }
}

#[test]
fn spider_rewards_blocking_flyers_at_end_of_combat() {
    for (owner, other, counters) in [
        (Q, "Ornithopter", 1),
        (Q, "Bear Cub", 0),
        (P, "Ornithopter", 0),
    ] {
        let mut g = scenario(P);
        let spider = put(&mut g, owner, "Frostweb Spider", Zone::Battlefield);
        assert!(g.object_view(spider).snow);
        let rival = put(&mut g, owner.other(), other, Zone::Battlefield);
        let (attacker, blocker) = if owner == P {
            (spider, rival)
        } else {
            (rival, spider)
        };
        attack(&mut g, attacker);
        advance(&mut g, |g| g.state.pending == Pending::Blockers);
        act(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        advance(&mut g, |g| g.state.step == Step::CombatDamage);
        assert_eq!(g.counter_count(spider, CounterKind::PlusOne), 0);
        advance(&mut g, |g| g.state.step == Step::EndCombat);
        resolve(&mut g);
        assert_eq!(g.counter_count(spider, CounterKind::PlusOne), counters);
    }
}

#[test]
fn rosecot_grows_only_when_the_knight_takes_no_card() {
    for pick in [None, Some("Manakin"), Some("Glorious Anthem")] {
        let mut g = scenario(P);
        let bad = put(&mut g, P, "Bear Cub", Zone::Library);
        let card = put(&mut g, P, pick.unwrap_or("Manakin"), Zone::Library);
        let id = play(&mut g, "Rosecot Knight");
        pass_pair(&mut g);
        pass_pair(&mut g);
        reject(&mut g, Action::SelectLibrary { card: bad });
        if pick.is_some() {
            act(&mut g, Action::SelectLibrary { card });
        }
        if g.legal_actions().contains(&Action::FinishLibrarySelection) {
            act(&mut g, Action::FinishLibrarySelection);
        }
        resolve(&mut g);
        assert_eq!(
            g.object_view(card).zone,
            if pick.is_some() {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
        assert_eq!(
            g.counter_count(id, CounterKind::PlusOne),
            u64::from(pick.is_none())
        );
        assert!(g.keywords(id).contains(Keywords::VIGILANCE));
    }
}
