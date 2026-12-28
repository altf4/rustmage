//! Activation caps count commitments separately from successful resolutions.
use crate::flows::apply_raw_and_index;
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const BLACK: Mana = [0, 0, 1, 0, 0, 0];
const RED: Mana = [0, 0, 0, 1, 0, 0];
const COLORLESS: Mana = [0, 0, 0, 0, 0, 1];

fn activate(card: CardId, payment: Mana) -> Action {
    Action::Activate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
        target: None,
        payment,
    }
}

#[test]
fn the_activation_limit_counts_each_payment_before_the_pumps_resolve() {
    for (name, payment, printed, limit, base, life) in [
        (
            "Fire-Belly Changeling",
            RED,
            Keywords::CHANGELING,
            2,
            (1, 1),
            0,
        ),
        (
            "Phyrexian Battleflies",
            BLACK,
            Keywords::FLYING,
            2,
            (0, 1),
            0,
        ),
        ("Pit Imp", BLACK, Keywords::FLYING, 2, (0, 1), 0),
        ("Vampire Bats", BLACK, Keywords::FLYING, 2, (0, 1), 0),
        (
            "Roterothopter",
            [0, 0, 0, 0, 0, 2],
            Keywords::FLYING,
            2,
            (0, 2),
            0,
        ),
        ("Sewer Rats", BLACK, Keywords::NONE, 3, (1, 1), 1),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Battlefield);
        assert_eq!(g.keywords(card), printed, "{name}");
        if printed == Keywords::CHANGELING {
            assert!(g.has_subtype(card, "Angel") && g.has_subtype(card, "Goblin"));
        }
        let action = activate(card, payment);
        let announce = Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        };
        g.state.players[0].mana = [0; 6];
        reject(&mut g, announce.clone());
        for i in 1..=limit {
            g.state.players[0].mana = payment;
            apply_raw_and_index(&mut g, action.clone());
            assert_eq!(g.state.players[0].mana, [0; 6]);
            assert_eq!(g.state.players[0].life, 20 - i * life);
            assert_eq!(stats(&g, card), base);
        }
        g.state.players[0].mana = payment;
        reject(&mut g, action.clone());
        reject(&mut g, announce.clone());
        settle(&mut g);
        assert_eq!(stats(&g, card), (base.0 + limit, base.1), "{name}");
        reject(&mut g, action);
        g.begin_step(Step::Cleanup);
        g.finish_cleanup();
        assert_eq!(stats(&g, card), base);
    }
}

#[test]
fn both_filter_colors_draw_from_one_three_use_allowance() {
    for colored in [BLACK, RED] {
        let mut g = scenario(P);
        let card = put(&mut g, P, "Manaforge Cinder", Zone::Hand);
        g.state.players[0].mana = COLORLESS;
        reject(&mut g, Action::AnnounceCast { card });
        g.state.players[0].mana = colored;
        act(&mut g, Action::AnnounceCast { card });
        let cost = g
            .observe(P)
            .cost_choices
            .into_iter()
            .find(|c| c.cost.colored == colored && c.cost.generic == 0)
            .unwrap()
            .index;
        apply_raw_and_index(&mut g, Action::ChooseSpellCost { cost });
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.state.players[0].mana, [0; 6]);
        let filter = |production| Action::ActivateMana {
            card,
            ability: 0,
            payment: COLORLESS,
            counter_payment: Counters::default(),
            production,
        };
        g.state.players[0].mana = [0, 0, 0, 0, 0, 4];
        reject(&mut g, filter([1, 0, 0, 0, 0, 0]));
        for production in [BLACK, RED, BLACK] {
            apply_raw_and_index(&mut g, filter(production));
            assert!(g.state.stack.is_empty());
        }
        assert_eq!(g.state.players[0].mana, [0, 0, 2, 1, 0, 1]);
        for production in [BLACK, RED] {
            reject(&mut g, filter(production));
            reject(
                &mut g,
                Action::AnnounceMana {
                    card,
                    ability: 0,
                    production,
                    counter_payment: Counters::default(),
                },
            );
        }
    }
}

#[test]
fn only_the_third_successful_resolution_grants_first_strike() {
    let mut g = scenario(P);
    let card = put(&mut g, P, "Inner-Flame Igniter", Zone::Battlefield);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, P.other(), "Bear Cub", Zone::Battlefield);
    let counter = put(&mut g, P, "Tale's End", Zone::Hand);
    let pump = activate(card, [0, 0, 0, 1, 0, 2]);
    for step in 1..=4 {
        g.state.players[0].mana = [0, 0, 0, 1, 0, 2];
        apply_raw_and_index(&mut g, pump.clone());
        assert_eq!(g.state.players[0].mana, [0; 6]);
        if step == 2 {
            let target = Target::Stack(g.state.stack[0].id);
            g.state.players[0].mana = [0, 1, 0, 0, 0, 1];
            cast(&mut g, counter, Some(target));
        }
        settle(&mut g);
        let bonuses = if step == 1 { 1 } else { step - 1 };
        for id in [card, ally] {
            assert_eq!(stats(&g, id), (2 + bonuses, 2));
            assert_eq!(g.keywords(id).contains(Keywords::FIRST_STRIKE), step == 4);
        }
        assert_eq!(stats(&g, enemy), (2, 2));
        assert_eq!(g.keywords(enemy), Keywords::NONE);
    }
    let late = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.state.players[0].mana = [0, 0, 0, 1, 0, 2];
    apply_raw_and_index(&mut g, pump);
    settle(&mut g);
    assert_eq!(stats(&g, late), (3, 2));
    assert_eq!(g.keywords(late), Keywords::NONE);
    assert_eq!(stats(&g, ally), (6, 2));
    assert_eq!(g.keywords(ally), Keywords::FIRST_STRIKE);
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    for id in [card, ally, late] {
        assert_eq!(stats(&g, id), (2, 2));
        assert_eq!(g.keywords(id), Keywords::NONE);
    }
}
