//! A Background selects its controller's commander by ownership.
use crate::flows::{advance, apply_raw_and_index, resolve};
use crate::support::*;
use crate::triggered::play;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;
const Q: Player = Player::P1;
const LEGEND: &str = "Kenrith, the Returned King";

fn commander_with_background(name: &str) -> (Game, CardId, CardId) {
    let commander = Card::from_name(LEGEND).unwrap();
    let mut deck = vec![Card::Forest; 12];
    deck[0] = commander;
    let mut g = Game::new_with_commanders(
        Config {
            decks: [deck, vec![Card::Island; 12]],
            seed: 23,
            starting_player: P,
            deck_rules: DeckRules::Freeform,
        },
        [Some(commander), None],
    )
    .unwrap();
    for player in [P, Q] {
        g.apply(player, Action::Keep).unwrap();
    }
    for _ in 0..10 {
        if g.state.step == Step::Main1 && g.state.pending == Pending::Priority {
            break;
        }
        let action = if matches!(g.state.pending, Pending::OpeningHand { .. }) {
            Action::FinishOpeningHand
        } else {
            Action::Pass
        };
        act(&mut g, action);
    }
    g.state.players[0].mana = [8; 6];
    let background = play(&mut g, name);
    resolve(&mut g);
    assert!(g.has_subtype(background, "Background"));
    let id = g.state.players[0].commander.unwrap().0;
    (g, id, background)
}

#[test]
fn sage_gives_a_stolen_commander_its_own_draws() {
    let (mut g, id, background) = commander_with_background("Candlekeep Sage");
    let ordinary = put(&mut g, P, LEGEND, Zone::Hand);
    g.move_object(ordinary, Zone::Battlefield);
    resolve(&mut g);
    g.move_object(ordinary, Zone::Graveyard);
    resolve(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    put(&mut g, Q, "Candlekeep Sage", Zone::Battlefield);
    let mut entry = g.entry_move(id, Zone::Battlefield, false);
    entry.controller = Q;
    g.stage_entries(vec![entry], None);
    resolve(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 1);
    let mut lost = g.clone();
    lost.move_object(background, Zone::Hand);
    lost.move_object(id, Zone::Hand);
    resolve(&mut lost);
    assert_eq!(lost.state.players[1].cards_drawn_this_turn, 1);
    g.move_object(id, Zone::Exile);
    resolve(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
}

#[test]
fn fist_grants_double_strike_only_to_a_declared_commander() {
    let (mut g, id, background) = commander_with_background("Flaming Fist");
    let bear = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    g.move_object(id, Zone::Battlefield);
    resolve(&mut g);
    g.state.objects[id as usize].summoning_sick = false;
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [bear, id] {
        act(&mut g, Action::Attack { card });
    }
    apply_raw_and_index(&mut g, Action::FinishAttackers);
    assert_eq!(g.state.stack.len(), 1);
    assert!(!g.keywords(id).contains(Keywords::DOUBLE_STRIKE));
    let mut blink = g.clone();
    blink.move_object(id, Zone::Exile);
    blink.move_object(id, Zone::Battlefield);
    resolve(&mut blink);
    assert!(!blink.keywords(id).contains(Keywords::DOUBLE_STRIKE));
    g.move_object(background, Zone::Graveyard);
    resolve(&mut g);
    assert!(g.keywords(id).contains(Keywords::DOUBLE_STRIKE));
    assert!(!g.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
    g.begin_step(Step::Cleanup);
    g.finish_cleanup();
    assert!(!g.keywords(id).contains(Keywords::DOUBLE_STRIKE));
}
