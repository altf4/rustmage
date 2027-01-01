use super::*;

#[path = "../ktk_support/exile.rs"]
mod rules;

fn free(card: CardId) -> Action {
    Action::AnnounceExileFree {
        card,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

pub(super) fn exercise(audit: &mut Audit) {
    {
        let mut t = Deal::new(&["Opt", "Grizzly Bears"])
            .rules("Opt", &rules::COUNTER)
            .start(audit);
        let bear = t.id("Grizzly Bears");
        t.cast("Grizzly Bears", None);
        t.cast("Opt", Some(Target::Spell(bear)));
        t.pass();
        assert_eq!(t.game().object_view(bear).zone, Zone::Exile);
        t.act(free(bear));
        t.finish_payment();
        t.pass();
        assert!(t.game().on_battlefield(bear));
    }
    {
        let mut t = Deal::new(&["Divination"])
            .top(&["Shock", "Grizzly Bears", "Island", "Hill Giant"])
            .rules("Divination", &rules::NONCREATURES)
            .start(audit);
        t.resolve("Divination");
        t.reject(free(t.id("Grizzly Bears")));
        t.act(free(t.id("Shock")));
        t.act(Action::ChooseTarget {
            target: Target::Player(P1),
        });
        t.finish_payment();
        t.pass();
        assert_eq!(t.game().state.players[P1.index()].life, 18);
    }
    let mut t = Deal::new(&["Damnable Pact"])
        .other_top(&["Grizzly Bears", "Shock", "Hill Giant"])
        .rules("Damnable Pact", &rules::EXILE_X)
        .start(audit);
    t.announce("Damnable Pact");
    t.act(Action::ChooseX { value: 3 });
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.pass();
    let cast = |object| Action::CastExiledDuringResolution {
        object,
        face: CastFace::Normal,
    };
    let giant = t.game().object_ref(t.id("Hill Giant"));
    let bear = t.game().object_ref(t.id("Grizzly Bears"));
    let shock = t.game().object_ref(t.id("Shock"));
    t.reject(cast(giant));
    t.act(cast(bear));
    t.finish_payment();
    t.reject(cast(bear));
    t.act(cast(shock));
    t.act(Action::ChooseTarget {
        target: Target::Player(P1),
    });
    t.finish_payment();
    t.act(Action::FinishResolutionCasts);
    t.pass();
    t.pass();
    assert_eq!(t.game().state.players[P1.index()].life, 18);
    assert!(t.game().on_battlefield(bear.card));
    assert_eq!(t.game().object_view(giant.card).zone, Zone::Exile);
}
