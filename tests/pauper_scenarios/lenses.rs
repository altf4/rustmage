use crate::support::*;
use rustmage_core::{cards::*, engine::*};
const P: Player = Player::P0;

#[test]
fn the_two_lenses_remember_only_the_face_down_cards_actually_seen() {
    let q = P.other();
    for (name, top) in [("Keeper of the Lens", false), ("Lens of Clarity", true)] {
        let mut g = scenario(q);
        let lens = put(&mut g, P, name, Zone::Battlefield);
        let a = put(&mut g, q, "Bubble Smuggler", Zone::Hand);
        let b = put(&mut g, q, "Bubble Smuggler", Zone::Hand);
        let mut unseen = g.clone();
        unseen.move_object(lens, Zone::Graveyard);
        for branch in [&mut unseen, &mut g] {
            act(branch, Action::AnnounceDisguise { card: a });
            pay(branch);
            settle(branch);
        }
        assert_eq!(unseen.observe(P).face_down_permanents[0].underlying, None);
        let seen = Card::from_name("Bubble Smuggler");
        assert_eq!(g.observe(P).face_down_permanents[0].underlying, seen);
        assert_eq!(g.observe(P).known_library_top[0].is_some(), top);
        assert!(g.observe(q).known_library_top[0].is_none());
        // Compare the public permanent reference, never a private hand handle.
        let first = g.observe(P).face_down_permanents[0].object;
        g.move_object(lens, Zone::Graveyard);
        act(&mut g, Action::AnnounceDisguise { card: b });
        pay(&mut g);
        settle(&mut g);
        let view = g.observe(P);
        assert_eq!(view.face_down_permanents.len(), 2);
        assert!(
            view.face_down_permanents
                .iter()
                .any(|r| r.object == first && r.underlying == seen)
        );
        assert!(
            view.face_down_permanents
                .iter()
                .any(|r| r.object != first && r.underlying.is_none())
        );
        assert!(
            g.observe(q)
                .face_down_permanents
                .iter()
                .all(|r| r.underlying == seen)
        );
    }
}
