//! Paid creatures, combat timing and private scry decisions.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

pub(super) fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
pub(super) fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
pub(super) fn cleanup(g: &mut Game) {
    let active = g.state.active;
    g.state.step = Step::End;
    g.give_priority();
    passes(g);
    assert_eq!(g.state.active, active.other());
}
pub(super) fn declare(g: &mut Game, cards: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in cards {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[test]
fn nyxborn_enchantment_creatures_contribute_two_symbols_and_no_abilities() {
    let p = Player::P0;
    for (name, mana, body, types, color) in [
        (
            "Nyxborn Courser",
            [2, 0, 0, 0, 0, 1],
            (2, 4),
            ["Centaur", "Scout"],
            ChoiceColor::White,
        ),
        (
            "Nyxborn Seaguard",
            [0, 2, 0, 0, 0, 2],
            (2, 5),
            ["Merfolk", "Soldier"],
            ChoiceColor::Blue,
        ),
    ] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        g.state.players[p.index()].mana = mana;
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        let o = g.object_view(card);
        assert_eq!(
            (o.zone, o.kinds, stats(&g, card)),
            (Zone::Battlefield, 1 | 32, body),
            "{name}"
        );
        assert!(types.into_iter().all(|kind| o.has_subtype(kind)));
        assert!(!o.card.has_rules_abilities());
        assert_eq!(
            g.amount_value(
                AmountValue::Stat(StatValue::Devotion(color)),
                o.reference,
                p
            ),
            2
        );
    }
}

#[test]
fn flash_creatures_can_block_immediately_but_only_the_gull_can_attack() {
    let p = Player::P1;
    for (name, attacking, body, keyword, mana) in [
        (
            "Riptide Turtle",
            "Bear Cub",
            (0, 5),
            Keywords::DEFENDER,
            [0, 1, 0, 0, 0, 1],
        ),
        (
            "Vexing Gull",
            "Healer's Hawk",
            (2, 2),
            Keywords::FLYING,
            [0, 1, 0, 0, 0, 2],
        ),
    ] {
        let mut g = scenario(p.other());
        let attacker = put(&mut g, p.other(), attacking, Zone::Battlefield);
        let blocker = put(&mut g, p, name, Zone::Hand);
        declare(&mut g, &[attacker]);
        act(&mut g, Action::Pass);
        g.state.players[p.index()].mana = mana;
        cast(&mut g, blocker, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(stats(&g, blocker), body, "{name}");
        assert!(g.keywords(blocker).contains(keyword));
        let mut next = g.clone();
        passes(&mut g);
        branch(&mut g, Action::Block { attacker, blocker });
        act(&mut g, Action::FinishBlockers);
        cleanup(&mut next);
        next.state.step = Step::Attackers;
        next.state.pending = Pending::Attackers;
        assert_eq!(
            next.legal_actions()
                .contains(&Action::Attack { card: blocker }),
            keyword == Keywords::FLYING
        );
    }
}

pub(super) fn scry(g: &mut Game, p: Player, count: usize) -> Vec<CardId> {
    let cards = g.observe(p).library_choice.unwrap().remaining;
    assert_eq!(cards.len(), count);
    assert!(g.observe(p.other()).library_choice.is_none());
    cards.iter().map(|c| c.id).collect()
}

#[test]
fn sentry_scries_once_on_entry_and_witness_can_pay_to_repeat_it() {
    let p = Player::P1;
    for (name, repeats) in [("Rumbling Sentry", false), ("Witness of Tomorrows", true)] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Hand);
        let top = put(&mut g, p, "Island", Zone::Library);
        cast(&mut g, source, None);
        passes(&mut g);
        if repeats {
            assert!(g.state.stack.is_empty());
            assert!(g.keywords(source).contains(Keywords::FLYING));
            g.state.players[p.index()].mana = [0, 2, 0, 0, 0, 6];
        }
        for turn in 0..=usize::from(repeats) {
            if repeats {
                act(&mut g, activation(source, 0));
                pay(&mut g);
            }
            passes(&mut g);
            let card = scry(&mut g, p, 1)[0];
            if turn == 0 {
                assert_eq!(card, top);
                branch(
                    &mut g,
                    Action::ArrangeLibrary {
                        card,
                        destination: LibraryDestination::Bottom,
                    },
                );
                assert_eq!(g.state.players[p.index()].library[0], top);
            } else {
                assert_ne!(card, top);
                act(
                    &mut g,
                    Action::ArrangeLibrary {
                        card,
                        destination: LibraryDestination::Top,
                    },
                );
                assert_eq!(g.state.players[p.index()].library.last(), Some(&card));
            }
            settle(&mut g);
        }
        if repeats {
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
            reject(&mut g, activation(source, 0));
        }
    }
}

#[test]
fn pegasus_gains_lifelink_and_vigilance_only_for_the_turn() {
    let p = Player::P0;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Sunmane Pegasus", Zone::Battlefield);
    assert_eq!(g.keywords(card), Keywords::FLYING);
    g.state.players[p.index()].mana = [1, 0, 0, 0, 0, 1];
    act(&mut g, activation(card, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert!(g.keywords(card).contains(Keywords::LIFELINK));
    assert!(g.keywords(card).contains(Keywords::VIGILANCE));
    declare(&mut g, &[card]);
    assert!(!g.object_view(card).tapped);
    passes(&mut g);
    act(&mut g, Action::FinishBlockers);
    passes(&mut g);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 2);
    cleanup(&mut g);
    assert_eq!(g.keywords(card), Keywords::FLYING);
}

#[test]
fn philosophy_is_sacrificed_on_payment_and_draws_three_only_on_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Eidolon of Philosophy", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    g.state.players[p.index()].mana = [0, 1, 0, 0, 0, 5];
    reject(&mut g, activation(source, 0));
    g.state.players[p.index()].mana[5] = 6;
    branch(&mut g, activation(source, 0));
    pay(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 3);
    assert_eq!(g.hand_count(p), 3);
}
