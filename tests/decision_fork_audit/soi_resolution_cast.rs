use super::*;

#[path = "../soi_support/resolution_cast.rs"]
mod casts;

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Think Twice", "Think Twice", "Phyrexian Arena"])
            .rules("Phyrexian Arena", &casts::ECHO)
            .start(audit);
        let first = t.id("Think Twice");
        t.resolve("Think Twice");
        let grave = t.game().object_ref(first);
        t.resolve("Phyrexian Arena");
        t.cast("Think Twice", None);
        t.act(Action::ChooseTarget {
            target: Target::Card(first),
        });
        t.pass();
        assert_eq!(t.kind(), K::ResolutionCasts);
        t.act(Action::CastExiledDuringResolution {
            object: grave,
            face: CastFace::Normal,
        });
        t.finish_payment();
        t.act(Action::FinishResolutionCasts);
        let cast = t.game().state.stack.last().unwrap().cast.unwrap();
        assert_eq!(cast.origin, Zone::Graveyard);
        assert_eq!(cast.method, CastMethod::Normal);
        t.pass();
        t.pass();
        assert_eq!(t.game().state.players[P0.index()].cards_drawn_this_turn, 3);
    }
    let mut t = Deal::new(&["Magistrate's Scepter", "Shock", "Think Twice"])
        .rules("Magistrate's Scepter", &casts::CHARGES)
        .start(audit);
    t.resolve("Magistrate's Scepter");
    t.announce_ability("Magistrate's Scepter", 0);
    t.finish_payment();
    t.pass();
    assert_eq!(t.kind(), K::ResolutionCasts);
    assert!(t.game().observe(P1).resolution_free_casts.is_none());
    t.reject(Action::CastFreeDuringResolution {
        object: t.game().object_ref(t.id("Think Twice")),
        face: CastFace::Normal,
    });
    t.act(Action::CastFreeDuringResolution {
        object: t.game().object_ref(t.id("Shock")),
        face: CastFace::Normal,
    });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.act(Action::FinishResolutionCasts);
    let cast = t.game().state.stack.last().unwrap().cast.unwrap();
    assert_eq!(cast.origin, Zone::Hand);
    assert_eq!(cast.method, CastMethod::Free);
    assert_eq!(cast.payment, [0; 6]);
    t.pass();
    assert_eq!(t.game().state.players[P1.index()].life, 18);
}
