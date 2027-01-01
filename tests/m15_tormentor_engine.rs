//! A targeted upkeep payment can be a sacrifice, life, or neither.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "m15_support/tormentor.rs"]
mod costs;

const SACRIFICE: Action = Action::ChooseResolutionCost { index: 0 };
const LIFE: Action = Action::ChooseResolutionCost { index: 1 };
const PAY: Action = Action::PayResolutionMana { payment: [0; 6] };

fn upkeep(g: &mut Game) {
    g.begin_step(Step::Upkeep);
    g.give_priority();
    g.prepare_triggers();
}

fn target_opponent(g: &mut Game, p: Player) {
    upkeep(g);
    reject(
        g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    act(
        g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn payment(g: &mut Game, p: Player) {
    target_opponent(g, p);
    act(g, Action::Pass);
    act(g, Action::Pass);
    assert_eq!(g.actor(), Some(p.other()));
}

#[test]
fn target_can_switch_between_sacrificing_paying_life_and_declining_before_commit() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &costs::WATCH)]);
    for p in [Player::P0, Player::P1] {
        let q = p.other();
        let mut g = scenario(p);
        let source = spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
        let victim = put(&mut g, q, "Bear Cub", Zone::Battlefield);
        let land = put(&mut g, q, "Island", Zone::Battlefield);
        put(&mut g, p, "Rest in Peace", Zone::Battlefield);
        payment(&mut g, p);
        reject(&mut g, PAY);
        act(&mut g, SACRIFICE);
        reject(&mut g, PAY);
        for id in [source, land] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        let object = g.object_ref(victim);
        act(&mut g, Action::ChooseAdditionalCost { object });
        let mut paid = g.clone();
        act(&mut paid, PAY);
        settle(&mut paid);
        assert_eq!(paid.object_view(victim).zone, Zone::Exile);
        assert_eq!(paid.state.players[q.index()].life, 20);
        assert_eq!(paid.state.players[p.index()].cards_drawn_this_turn, 0);
        act(&mut g, LIFE);
        assert_eq!(g.observe(q).resolution_payment.unwrap().life, Some(3));
        let mut declined = g.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        settle(&mut declined);
        assert_eq!(declined.state.players[p.index()].cards_drawn_this_turn, 1);
        assert_eq!(declined.state.players[q.index()].life, 20);
        assert!(declined.on_battlefield(victim));
        act(&mut g, PAY);
        settle(&mut g);
        assert!(g.on_battlefield(victim));
        assert_eq!(g.state.players[q.index()].life, 17);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    }
}

#[test]
fn targeted_resolution_costs_exclude_impossible_choices_and_honor_replacements() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &costs::WATCH)]);
    let p = Player::P0;
    let q = p.other();
    for life in [2, 3, 4] {
        for protected in [false, true] {
            let mut g = scenario(p);
            spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
            g.state.players[q.index()].life = life;
            if protected {
                let tamiyo = put(&mut g, q, "Tamiyo, Collector of Tales", Zone::Battlefield);
                g.add_counter(tamiyo, CounterKind::Loyalty, 5);
                put(&mut g, q, "Bear Cub", Zone::Battlefield);
            }
            if life == 4 {
                let ashiok = put(&mut g, q, "Ashiok, Wicked Manipulator", Zone::Battlefield);
                g.add_counter(ashiok, CounterKind::Loyalty, 5);
            }
            payment(&mut g, p);
            reject(&mut g, SACRIFICE);
            let library = g.state.players[q.index()].library.len();
            match life {
                2 => {
                    reject(&mut g, LIFE);
                    act(&mut g, Action::DeclineResolutionMana);
                    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
                }
                3 => {
                    act(&mut g, LIFE);
                    act(&mut g, PAY);
                    assert_eq!(g.state.players[q.index()].life, 0);
                    assert!(g.outcome().is_some());
                }
                _ => {
                    act(&mut g, LIFE);
                    act(&mut g, PAY);
                    assert_eq!(g.state.players[q.index()].life, 4);
                    assert_eq!(g.state.players[q.index()].library.len(), library - 3);
                    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
                }
            }
        }
    }
}

#[test]
fn no_optional_payment_or_draw_when_the_only_target_becomes_illegal() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &costs::WATCH)]);
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    spawn(&mut g, p, Card::HillGiant, Zone::Battlefield);
    let mut blocked = g.clone();
    put(&mut blocked, q, "Leyline of Sanctity", Zone::Battlefield);
    upkeep(&mut blocked);
    assert!(blocked.state.stack.is_empty());
    assert_eq!(blocked.state.players[p.index()].cards_drawn_this_turn, 0);
    let shield = put(&mut g, q, "Surge of Salvation", Zone::Hand);
    target_opponent(&mut g, p);
    act(&mut g, Action::Pass);
    cast(&mut g, shield, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[q.index()].life, 20);
}
