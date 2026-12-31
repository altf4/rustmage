//! Fate Reforged black and red cards through real declarations, costs and resolution.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const P: Player = Player::P0;
const Q: Player = Player::P1;

fn passes(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}
fn advance(g: &mut Game, done: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if done(g) {
            return;
        }
        choose(g, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("unreached turn step {:?}", g.state.step);
}
fn attack(g: &mut Game, attackers: &[CardId]) {
    advance(g, |g| g.state.pending == Pending::Attackers);
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}
fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}
fn dash(g: &Game, id: CardId) -> Action {
    Action::AnnounceDash {
        object: g.object_ref(id),
        face: CastFace::Normal,
        origin: PaidCastOrigin::Ordinary,
        flash_surcharge: false,
    }
}
fn dashed(g: &mut Game, name: &str) -> CardId {
    let card = put(g, P, name, Zone::Hand);
    let action = dash(g, card);
    act(g, action);
    pay(g);
    settle(g);
    card
}
fn order_triggers(g: &mut Game) {
    for _ in 0..12 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("too many simultaneous triggers");
}

#[test]
fn dash_pays_each_exact_alternative_then_grants_haste_and_returns_at_end_step() {
    for (name, mana, size) in [
        ("Mardu Scout", [0, 0, 0, 1, 0, 1], (3, 1)),
        ("Mardu Strike Leader", [0, 0, 1, 0, 0, 3], (3, 2)),
        ("Mardu Shadowspear", [0, 0, 1, 0, 0, 1], (1, 1)),
        ("Goblin Heelcutter", [0, 0, 0, 1, 0, 2], (3, 2)),
        ("Vaultbreaker", [0, 0, 0, 1, 0, 2], (4, 2)),
        ("Flamerush Rider", [0, 0, 0, 2, 0, 2], (3, 3)),
    ] {
        let mut g = scenario(P);
        let card = put(&mut g, P, name, Zone::Hand);
        let mut ordinary = g.clone();
        cast(&mut ordinary, card, None);
        settle(&mut ordinary);
        assert_eq!(stats(&ordinary, card), size, "{name}");
        assert!(!ordinary.keywords(card).contains(Keywords::HASTE), "{name}");
        assert!(ordinary.observe(P).delayed_returns.is_empty());
        let action = dash(&g, card);
        let pip = if mana[2] == 1 { 2 } else { 3 };
        let mut short = mana;
        short[pip] -= 1;
        short[5] += 1;
        g.state.players[0].mana = short;
        reject(&mut g, action.clone());
        g.state.players[0].mana = mana;
        if name == "Mardu Scout" {
            reject(&mut g, Action::AnnounceCast { card });
        }
        act(&mut g, action);
        pay(&mut g);
        let cast = g.state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.method, CastMethod::Dash, "{name}");
        assert_eq!(cast.payment, mana, "{name}");
        settle(&mut g);
        assert!(g.keywords(card).contains(Keywords::HASTE), "{name}");
        assert_eq!(
            g.observe(P).delayed_returns[0].returning.object,
            g.object_ref(card)
        );
        advance(&mut g, |g| {
            g.state.step == Step::End && !g.state.stack.is_empty()
        });
        settle(&mut g);
        assert_eq!(g.object_view(card).zone, Zone::Hand, "{name}");
    }
}

#[test]
fn mardu_attackers_drain_once_and_leave_a_black_warrior_outside_combat() {
    let mut g = scenario(P);
    let leader = dashed(&mut g, "Mardu Strike Leader");
    let spear = dashed(&mut g, "Mardu Shadowspear");
    attack(&mut g, &[leader, spear]);
    order_triggers(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 19);
    assert_eq!(g.state.players[0].life, 20);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 1);
    let warrior = tokens[0];
    assert_eq!(stats(&g, warrior), (2, 1));
    assert!(g.has_subtype(warrior, "Warrior"));
    assert_eq!(g.object_view(warrior).colors, colors::BLACK);
    assert!(!g.object_view(warrior).tapped);
    assert!(!g.state.attackers.iter().any(|a| a.card == warrior));
    advance(&mut g, |g| {
        g.object_view(leader).zone == Zone::Hand && g.object_view(spear).zone == Zone::Hand
    });
    assert!(g.on_battlefield(warrior));
    assert_eq!(g.state.players[1].life, 15);
}

#[test]
fn rider_copies_another_attacker_until_end_of_combat_before_dash_returns_it() {
    let mut g = scenario(P);
    let rider = dashed(&mut g, "Flamerush Rider");
    let donor = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    attack(&mut g, &[rider, donor]);
    reject(&mut g, target(rider));
    reject(&mut g, target(idle));
    act(&mut g, target(donor));
    settle(&mut g);
    let copy = g.controlled_token_ids(P).next().unwrap();
    assert_eq!(g.object_view(copy).card, Card::HillGiant);
    assert!(g.object_view(copy).tapped);
    assert!(g.state.attackers.iter().any(|a| a.card == copy));
    assert_eq!(g.declared_attackers_this_turn(P), 2);
    advance(&mut g, |g| {
        g.state.step == Step::EndCombat && !g.state.stack.is_empty()
    });
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 11);
    assert!(!g.on_battlefield(copy));
    assert!(g.on_battlefield(rider) && g.on_battlefield(donor));
    advance(&mut g, |g| g.object_view(rider).zone == Zone::Hand);
    assert!(g.on_battlefield(donor));
}

#[test]
fn heelcutter_stops_only_the_chosen_blocker_for_the_rest_of_the_turn() {
    let mut g = scenario(P);
    let goblin = dashed(&mut g, "Goblin Heelcutter");
    let bear = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    attack(&mut g, &[goblin]);
    assert!(g.legal_actions().contains(&target(goblin)));
    act(&mut g, target(bear));
    settle(&mut g);
    passes(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker: bear,
            attacker: goblin,
        },
    );
    assert!(g.legal_actions().contains(&Action::Block {
        blocker: other,
        attacker: goblin
    }));
    assert!(g.keywords(bear).contains(Keywords::CANT_BLOCK));
    advance(&mut g, |g| g.state.active == Q);
    assert!(!g.keywords(bear).contains(Keywords::CANT_BLOCK));
}

#[test]
fn vaultbreaker_offers_a_private_discard_before_drawing_on_attack() {
    let mut g = scenario(P);
    let attacker = dashed(&mut g, "Vaultbreaker");
    let next = put(&mut g, P, "Island", Zone::Library);
    attack(&mut g, &[attacker]);
    let mut empty = g.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[0].cards_drawn_this_turn, 0);
    let card = put(&mut g, P, "Shock", Zone::Hand);
    passes(&mut g);
    assert_eq!(
        g.observe(P).effect_choice.unwrap().candidates,
        [g.object_ref(card)]
    );
    assert!(g.observe(Q).effect_choice.is_none());
    let mut declined = g.clone();
    act(&mut declined, Action::DeclineEffectPayment);
    settle(&mut declined);
    assert_eq!(declined.object_view(card).zone, Zone::Hand);
    assert_eq!(declined.object_view(next).zone, Zone::Library);
    act(&mut g, Action::Discard { card });
    if g.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut g, Action::FinishEffectChoice);
    }
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    assert_eq!(g.object_view(next).zone, Zone::Hand);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
}
