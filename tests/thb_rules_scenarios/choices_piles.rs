//! Private partitions made by the opponent, including empty piles.
use crate::support::*;
use crate::thb::branch;
use rustmage as _;
use rustmage_core::cards::authored::{CardRules, one};
use rustmage_core::{cards::*, engine::*};

const SPLIT: CardRules = CardRules {
    effect: Effect::Spell(
        one(TargetRule::Player {
            opponent_only: true,
        }),
        &[
            Instruction::OpponentPartitionsHiddenLibraryPiles(3),
            Instruction::GainLife(PlayerSet::Controller, 2),
        ],
    ),
    ..CardRules::EMPTY
};

#[test]
fn only_the_opponent_sees_the_face_down_pile_until_the_controller_chooses() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &SPLIT)]);
    for p in [Player::P0, Player::P1] {
        let other = p.other();
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Divination", Zone::Hand);
        let [deeper, a, b, c] = ["Plains", "Shock", "Grizzly Bears", "Opt"]
            .map(|name| put(&mut g, p, name, Zone::Library))
            .map(|id| g.object_ref(id));
        cast(&mut g, spell, Some(Target::Player(other)));
        act(&mut g, Action::Pass);
        act(&mut g, Action::Pass);
        assert_eq!(g.actor(), Some(other));
        assert!(g.observe(p).library_piles.is_none());
        assert!(g.observe(p).zone_reveals.is_empty());
        let views = g.observe(other).library_piles.unwrap();
        assert_eq!(
            views
                .remaining
                .iter()
                .map(|o| o.reference)
                .collect::<Vec<_>>(),
            [c, b, a]
        );
        let assign = |object, pile| Action::AssignLibraryPile { object, pile };
        let choose = |pile| Action::ChooseLibraryPile { pile };
        use LibraryPile::{FaceDown, FaceUp};
        reject(&mut g, assign(deeper, FaceDown));
        reject(&mut g, choose(FaceUp));
        branch(&mut g, assign(b, FaceDown));
        assert!(g.observe(p).library_piles.is_none());
        reject(&mut g, assign(b, FaceUp));
        branch(&mut g, assign(c, FaceDown));
        let mut all_down = g.clone();
        branch(&mut g, assign(a, FaceUp));
        assert_eq!(g.actor(), Some(p));
        let views = g.observe(p).library_piles.unwrap();
        assert!(
            views.face_down.is_none()
                && views.remaining.is_empty()
                && views.revealed_piles.is_none()
        );
        assert_eq!(views.face_down_count, 2);
        assert_eq!(views.face_up[0].reference, a);
        assert_eq!(
            g.observe(other)
                .library_piles
                .unwrap()
                .face_down
                .unwrap()
                .len(),
            2
        );
        branch(&mut g, choose(FaceDown));
        settle(&mut g);
        for obj in [b, c] {
            assert_eq!(g.object_view(obj.card).zone, Zone::Hand);
            assert!(g.observe(other).objects.iter().any(|o| o.id == obj.card));
        }
        assert_eq!(g.object_view(a.card).zone, Zone::Graveyard);
        assert_eq!(g.top_library_card(p), Some(deeper.card));
        assert_eq!(g.state.players[p.index()].life, 22);
        branch(&mut all_down, assign(a, FaceDown));
        branch(&mut all_down, choose(FaceUp));
        settle(&mut all_down);
        for obj in [a, b, c] {
            assert_eq!(all_down.object_view(obj.card).zone, Zone::Graveyard);
        }
    }
}
