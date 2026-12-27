//! Conditional sacrifice costs, counters, graveyard choices and private library ordering.
use crate::flows::{apply_raw_and_index, choose_targets};

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn exact_cost(g: &mut Game, payment: Mana, start: Action) {
    if let Some(i) = payment.iter().position(|x| *x > 0) {
        let mut short = payment;
        short[i] -= 1;
        g.state.players[0].mana = short;
        reject(g, start.clone());
    }
    g.state.players[0].mana = payment;
    apply_raw_and_index(g, start);
}

const Q: Player = Player::P1;

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn ally(g: &mut Game, name: &str) -> CardId {
    put(g, P, name, Zone::Battlefield)
}

#[test]
fn sacrifices_use_intersection_and_alternative_filters() {
    for material in ["Bear Cub", "Short Bow"] {
        let mut g = scenario(P);
        let id = ally(&mut g, "Mold Folk");
        let foreign = put(&mut g, Q, material, Zone::Battlefield);
        reject(&mut g, activate(id, 0));
        let chosen = ally(&mut g, material);
        exact_cost(&mut g, [0, 0, 0, 0, 0, 1], activate(id, 0));
        for invalid in [id, foreign] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let object = g.object_ref(chosen);
        apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        pay(&mut g);
        assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(stats(&g, id), (1, 1));
        settle(&mut g);
        assert_eq!(stats(&g, id), (2, 2));
        assert_eq!(g.keywords(id), Keywords::LIFELINK);
    }
    for (material, mana) in [
        ("Walking Corpse", 2),
        ("Meteor Golem", 7),
        ("Soldevi Adnate", 2),
    ] {
        let mut g = scenario(P);
        let card = ally(&mut g, "Soldevi Adnate");
        let chosen = if material == "Soldevi Adnate" {
            card
        } else {
            ally(&mut g, material)
        };
        let foreign = put(&mut g, Q, material, Zone::Battlefield);
        let cub = ally(&mut g, "Bear Cub");
        let bow = ally(&mut g, "Short Bow");
        g.state.players[0].mana = [0; 6];
        apply_raw_and_index(
            &mut g,
            Action::AnnounceMana {
                card,
                ability: 0,
                counter_payment: Counters::default(),
                production: [0; 6],
            },
        );
        for invalid in [cub, bow, foreign] {
            let object = g.object_ref(invalid);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let object = g.object_ref(chosen);
        apply_raw_and_index(&mut g, Action::ChooseAdditionalCost { object });
        if matches!(g.state.pending, Pending::PayCosts { .. }) {
            pay(&mut g);
        }
        assert!(g.state.stack.is_empty());
        assert_eq!(g.object_view(chosen).zone, Zone::Graveyard);
        assert_eq!(g.state.players[0].mana, [0, 0, mana, 0, 0, 0], "{material}");
    }
}

#[test]
fn entry_payments_scale_sunburst_and_devour() {
    for (mana, colors) in [([1; 6], 5), ([0, 0, 0, 0, 0, 6], 0)] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Sawtooth Thresher", Zone::Hand);
        g.state.players[0].mana = mana;
        cast(&mut g, card, None);
        settle(&mut g);
        assert_eq!(stats(&g, card), (1 + colors, 1 + colors));
        let spend = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::of(CounterKind::PlusOne, 2),
        };
        if colors == 0 {
            reject(&mut g, spend);
            continue;
        }
        apply_raw_and_index(&mut g, spend);
        pay(&mut g);
        assert_eq!(stats(&g, card), (4, 4));
        settle(&mut g);
        assert_eq!(stats(&g, card), (8, 8));
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, card), (4, 4));
    }
    let mut g = scenario(P);
    let card = put(&mut g, P, "Thorn-Thrash Viashino", Zone::Hand);
    let fodder = [0; 2].map(|_| ally(&mut g, "Bear Cub"));
    let foreign = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let bow = ally(&mut g, "Short Bow");
    cast(&mut g, card, None);
    pass_pair(&mut g);
    for id in [foreign, bow] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseEntryDevour { object });
    }
    for id in fodder {
        let object = g.object_ref(id);
        apply_raw_and_index(&mut g, Action::ChooseEntryDevour { object });
    }
    if g.legal_actions().contains(&Action::FinishEntryDevour) {
        act(&mut g, Action::FinishEntryDevour);
    }
    settle(&mut g);
    for id in fodder {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(stats(&g, card), (6, 6));
    exact_cost(&mut g, [0, 0, 0, 0, 1, 0], activate(card, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.keywords(card), Keywords::TRAMPLE);
}

#[test]
fn the_douser_counts_a_changeling_only_once() {
    let mut g = scenario(P);
    let card = ally(&mut g, "Silvergill Douser");
    ally(&mut g, "Moonglove Changeling");
    ally(&mut g, "Merrow Levitator");
    put(&mut g, Q, "Merrow Levitator", Zone::Battlefield);
    let target = put(&mut g, Q, "Ancient Brontodon", Zone::Battlefield);
    apply_raw_and_index(&mut g, activate(card, 0));
    choose_targets(&mut g, &[Target::Card(target)]);
    pay(&mut g);
    settle(&mut g);
    assert!(g.object_view(card).tapped);
    assert_eq!(stats(&g, target), (6, 9));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert_eq!(stats(&g, target), (9, 9));
}

#[test]
fn the_obligated_player_chooses_the_graveyard_card() {
    for accept in [false, true] {
        let mut g = scenario(P);
        let card = ally(&mut g, "Merrow Bonegnawer");
        let own = put(&mut g, P, "Forest", Zone::Graveyard);
        let land = put(&mut g, Q, "Island", Zone::Graveyard);
        let creature = put(&mut g, Q, "Walking Corpse", Zone::Graveyard);
        apply_raw_and_index(&mut g, activate(card, 0));
        choose_targets(&mut g, &[Target::Player(Q)]);
        pay(&mut g);
        pass_pair(&mut g);
        assert_eq!(g.actor(), Some(Q));
        let object = g.object_ref(own);
        reject(&mut g, Action::Sacrifice { object });
        let object = g.object_ref(land);
        apply_raw_and_index(&mut g, Action::Sacrifice { object });
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Exile);
        assert_eq!(g.object_view(creature).zone, Zone::Graveyard);
        assert!(g.object_view(card).tapped);
        let spell = put(&mut g, P, "Walking Corpse", Zone::Hand);
        cast(&mut g, spell, None);
        pass_pair(&mut g);
        apply_raw_and_index(&mut g, Action::ChooseOptional { accept });
        settle(&mut g);
        assert_eq!(g.object_view(card).tapped, !accept);
    }
}

#[test]
fn seers_reorder_exactly_the_looked_at_cards_privately() {
    for (name, look, mana) in [
        ("Crystal Seer", 4, [0; 6]),
        ("Descendant of Soramaro", 3, [0, 1, 0, 0, 0, 1]),
        ("Gilt-Leaf Seer", 2, [0, 0, 0, 0, 1, 0]),
        ("Information Dealer", 3, [0; 6]),
    ] {
        let mut g = scenario(P);
        let cards = ["Island", "Forest", "Mountain", "Swamp", "Plains"]
            .map(|n| put(&mut g, P, n, Zone::Library));
        let card = if name == "Crystal Seer" {
            let card = put(&mut g, P, name, Zone::Hand);
            cast(&mut g, card, None);
            pass_pair(&mut g);
            card
        } else {
            let card = ally(&mut g, name);
            if name == "Information Dealer" {
                put(&mut g, Q, "Civic Guildmage", Zone::Battlefield);
                ally(&mut g, "Moonglove Changeling");
                ally(&mut g, "Bear Cub");
            } else if name == "Descendant of Soramaro" {
                for _ in 0..3 {
                    put(&mut g, P, "Forest", Zone::Hand);
                }
                put(&mut g, Q, "Forest", Zone::Hand);
            }
            exact_cost(&mut g, mana, activate(card, 0));
            pay(&mut g);
            card
        };
        pass_pair(&mut g);
        assert_eq!(
            g.observe(P).library_selection.unwrap().remaining.len(),
            look,
            "{name}"
        );
        assert!(g.observe(Q).library_selection.is_none());
        reject(
            &mut g,
            Action::SelectLibrary {
                card: cards[4 - look],
            },
        );
        for &chosen in &cards[5 - look..] {
            apply_raw_and_index(&mut g, Action::SelectLibrary { card: chosen });
        }
        act(&mut g, Action::FinishLibrarySelection);
        settle(&mut g);
        let result: Vec<_> = g.state.players[0]
            .library
            .iter()
            .rev()
            .take(5)
            .copied()
            .collect();
        assert_eq!(&result[..look], &cards[5 - look..]);
        assert!(result[look..].iter().rev().eq(&cards[..5 - look]));
        if name == "Crystal Seer" {
            exact_cost(&mut g, [0, 1, 0, 0, 0, 4], activate(card, 0));
            pay(&mut g);
            settle(&mut g);
            assert_eq!(g.object_view(card).zone, Zone::Hand);
        }
    }
}
