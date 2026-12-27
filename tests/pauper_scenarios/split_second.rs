use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

use crate::flows::spree;
#[test]
fn split_second_stops_spells_and_nonmana_activations_until_resolution() {
    for mode in 0..2 {
        let mut g = scenario(P);
        let a = put(&mut g, P, "Hill Giant", Zone::Battlefield);
        let b = put(&mut g, P, "Bone Saw", Zone::Battlefield);
        let m = put(&mut g, P, "Mogg Fanatic", Zone::Battlefield);
        let mountain = put(&mut g, P, "Mountain", Zone::Battlefield);
        let card = put(&mut g, P, "Shock", Zone::Hand);
        let s = put(&mut g, P, "Siege Smash", Zone::Hand);
        let cast = Action::AnnounceCast { card };
        let ability = Action::AnnounceActivate {
            card: m,
            ability: 0,
            counter_payment: Counters::default(),
        };
        for action in [&cast, &ability] {
            assert!(g.legal_actions().contains(action));
        }
        spree(
            &mut g,
            s,
            mode,
            &[Target::Card(if mode == 0 { b } else { a })],
        );
        assert!(g.observe(P).stack.last().unwrap().split_second);
        reject(&mut g, cast.clone());
        reject(&mut g, ability.clone());
        crate::flows::apply_raw_and_index(&mut g, Action::TapMana { card: mountain });
        settle(&mut g);
        for action in [&cast, &ability] {
            assert!(g.legal_actions().contains(action));
        }
        assert_eq!(g.on_battlefield(b), mode == 1);
        assert_eq!(stats(&g, a), if mode == 0 { (3, 3) } else { (6, 5) });
        assert_eq!(g.keywords(a).contains(Keywords::TRAMPLE), mode == 1);
    }
}
