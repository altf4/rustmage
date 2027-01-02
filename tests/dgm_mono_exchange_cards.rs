use crate::{forks::branch, passes, pay_if_pending, support::*, target_card};
use Zone::{Battlefield, Exile, Graveyard, Hand, Library};
use rustmage_core::{engine::*, rng::Rng};

#[test]
fn possibility_storm_exchanges_an_overloaded_spell_for_one_half_and_bottoms_only_its_batch() {
    for owner in [Player::P0, Player::P1] {
        let p = Player::P0;
        let mut g = scenario(p);
        let storm = put(&mut g, owner, "Possibility Storm", Battlefield);
        let artifact = put(&mut g, p, "Ornithopter", Battlefield);
        let spell = put(&mut g, p, "Weapon Surge", Hand);
        let hidden = put(&mut g, p, "Shock", Library);
        let hit = put(&mut g, p, "Wear // Tear", Library);
        let miss = put(&mut g, p, "Bear Cub", Library);
        let other = put(&mut g, p, "Island", Exile);
        let untouched = g.state.players[1].library.clone();
        let cost = [0, 0, 0, 1, 0, 1];
        g.state.players[0].mana = cost;
        act(
            &mut g,
            Action::AnnounceOverload {
                card: spell,
                face: CastFace::Normal,
                flash_surcharge: false,
                origin: PaidCastOrigin::Ordinary,
            },
        );
        branch(&mut g, Action::PayCosts { payment: cost });
        assert_eq!(g.state.stack.len(), 2);
        let seed = Rng(131);
        g.state.rng = seed;
        passes(&mut g);
        assert_eq!(g.actor(), Some(p));
        let batch = [spell, miss, hit].map(|id| g.object_ref(id));
        for viewer in [p, p.other()] {
            let view = g.observe(viewer);
            let visible = view.cascade.unwrap();
            assert_eq!(visible.controller, p);
            assert_eq!(visible.exiled, batch);
            assert_eq!(view.resolution_free_casts.unwrap().remaining, [batch[2]]);
            assert!(view.objects.iter().all(|o| o.id != hidden));
        }
        let free = |face| Action::CastExiledDuringResolution {
            object: batch[2],
            face,
        };
        reject(&mut g, free(CastFace::Fused));
        assert!(g.legal_actions().contains(&free(CastFace::SplitLeft)));
        let verify = |g: &Game, mut cards: Vec<_>| {
            let mut rng = seed;
            rng.shuffle(&mut cards);
            assert_eq!(g.state.rng, rng);
            assert_eq!(&g.state.players[0].library[..cards.len()], cards);
            assert_eq!(g.top_library_card(p), Some(hidden));
            assert_eq!(g.state.players[1].library, untouched);
            assert_eq!(g.object_view(other).zone, Exile);
        };
        let mut declined = g.clone();
        branch(&mut declined, Action::FinishResolutionCasts);
        verify(&declined, vec![spell, miss, hit]);
        assert!(declined.state.stack.is_empty());
        branch(&mut g, free(CastFace::SplitRight));
        act(&mut g, target_card(storm));
        pay_if_pending(&mut g);
        assert_eq!(g.state.stack.len(), 1);
        let cast = g.state.stack[0].cast.unwrap();
        assert_eq!(
            (cast.origin, cast.method, cast.face, cast.payment),
            (Exile, CastMethod::Free, CastFace::SplitRight, [0; 6])
        );
        verify(&g, vec![spell, miss]);
        settle(&mut g);
        assert_eq!(g.object_view(storm).zone, Graveyard);
        assert_eq!(g.object_view(hit).zone, Graveyard);
        assert_eq!(stats(&g, artifact), (0, 2));
    }
}
