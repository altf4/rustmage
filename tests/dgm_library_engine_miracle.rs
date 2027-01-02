//! A miracle permission prices the exact hand card during the draw step.
use crate::{forks::branch, passes, support::*};
use rustmage as _;
use rustmage_core::engine::*;

#[test]
fn hand_miracle_spends_its_granted_cost_and_keeps_the_hand_origin() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Lorehold, the Historian", Zone::Battlefield);
    let drawn = put(&mut g, p, "Think Twice", Zone::Library);
    g.state.step = Step::Upkeep;
    passes(&mut g);
    assert!(g.observe(p.other()).miracle.is_none());
    branch(&mut g, Action::RevealMiracle);
    let payment = [0, 0, 0, 0, 0, 2];
    g.state.players[p.index()].mana = payment;
    passes(&mut g);
    let object = g.object_ref(drawn);
    let offer = Action::CastFreeDuringResolution {
        object,
        face: CastFace::Normal,
    };
    assert!(g.legal_actions().contains(&offer));
    let mut short = g.clone();
    short.state.players[p.index()].mana[5] = 1;
    reject(&mut short, offer.clone());
    branch(&mut g, offer);
    reject(&mut g, Action::PayCosts { payment: [0; 6] });
    branch(&mut g, Action::PayCosts { payment });
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut g, Action::FinishResolutionCasts);
    }
    let cast = g.state.stack[0].cast.unwrap();
    assert_eq!(
        (cast.origin, cast.method),
        (Zone::Hand, CastMethod::Miracle)
    );
    assert_eq!(cast.payment, payment);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    settle(&mut g);
    assert_eq!(g.object_view(drawn).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
}
