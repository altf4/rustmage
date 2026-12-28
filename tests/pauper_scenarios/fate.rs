use crate::support::*;
use rustmage_core::engine::*;
const P: Player = Player::P0;

use super::keywords::pass_pair;
use crate::flows::{advance, apply_raw_and_index};
const Q: Player = Player::P1;

#[test]
fn move_a_live_aura_and_draw_even_when_one_target_is_gone() {
    for invalid in [false, true] {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        let aura = put(&mut g, P, "Holy Strength", Zone::Hand);
        cast(&mut g, aura, Some(Target::Card(a)));
        settle(&mut g);
        let s = put(&mut g, P, "Aura Finesse", Zone::Hand);
        announce(&mut g, s, &[Target::Card(aura), Target::Card(b)]);
        if invalid {
            g.move_object(b, Zone::Exile);
        }
        settle(&mut g);
        assert_eq!(
            g.state.objects[aura as usize].attached_to,
            Some(g.object_ref(if invalid { a } else { b }))
        );
        assert_eq!(g.hand_count(P), 1);
    }
}
#[test]
fn only_the_dead_card_returns_to_its_owner() {
    for moved in [false, true] {
        let mut g = scenario(P);
        let a = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
        g.record_control(g.object_ref(a), P, None);
        let s = put(&mut g, P, "Graceful Reprieve", Zone::Hand);
        cast(&mut g, s, Some(Target::Card(a)));
        settle(&mut g);
        let burn = put(&mut g, P, "Shock", Zone::Hand);
        cast(&mut g, burn, Some(Target::Card(a)));
        pass_pair(&mut g);
        assert_eq!(g.object_view(a).zone, Zone::Graveyard);
        if moved {
            g.move_object(a, Zone::Exile);
            g.move_object(a, Zone::Graveyard);
        }
        settle(&mut g);
        assert_eq!(g.on_battlefield(a), !moved);
        if !moved {
            assert_eq!(g.object_view(a).controller, Q);
            assert!(!g.object_view(a).tapped);
        }
    }
}
#[test]
fn combatant_sacrifices_check_current_status_not_attack_history() {
    let mut g = scenario(P);
    let a = put(&mut g, P, "Grizzly Bears", Zone::Battlefield);
    let b = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let c = put(&mut g, P, "Elite Vanguard", Zone::Battlefield);
    let s = put(&mut g, P, "Celestial Flare", Zone::Hand);
    advance(&mut g, |g| g.state.pending == Pending::Attackers);
    for card in [a, b] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    let mut later = g.clone();
    advance(&mut later, |g| g.state.step == Step::Main2);
    later.state.players[0].mana[0] = 2;
    cast(&mut later, s, Some(Target::Player(P)));
    settle(&mut later);
    assert!(later.on_battlefield(a) && later.on_battlefield(b));
    g.state.players[0].mana[0] = 2;
    cast(&mut g, s, Some(Target::Player(P)));
    pass_pair(&mut g);
    let invalid = Action::Sacrifice {
        object: g.object_ref(c),
    };
    reject(&mut g, invalid);
    let pick = Action::Sacrifice {
        object: g.object_ref(a),
    };
    apply_raw_and_index(&mut g, pick);
    settle(&mut g);
    assert_eq!(g.object_view(a).zone, Zone::Graveyard);
    assert!(g.on_battlefield(b));
}
