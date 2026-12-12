use super::*;
fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn pick_top(game: &mut Game, spell: CardId, card: CardId) {
    cast(game, spell, None);
    pass_pair(game);
    assert!(
        game.observe(game.actor().unwrap().other())
            .library_selection
            .is_none()
    );
    act(game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(game, Action::FinishLibrarySelection);
    }
    while game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::OrderLibraryBottom { .. }))
    {
        choose(game, |a| matches!(a, Action::OrderLibraryBottom { .. }));
    }
}

fn child(game: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: game.object_ref(id),
        face,
    }
}

#[test]
fn only_an_eligible_instant_face_is_offered_and_an_uncast_card_stays_private_in_hand() {
    let p = Player::P0;
    for (name, face, eligible) in [
        ("Shock", CastFace::Normal, true),
        ("Quick Study", CastFace::Normal, false),
        ("Cease // Desist", CastFace::SplitLeft, true),
        ("Picklock Prankster", CastFace::Adventure, true),
        ("Hill Giant", CastFace::Normal, false),
    ] {
        let mut game = scenario(p);
        let card = put(&mut game, p, name, Zone::Library);
        let spell = spawn(
            &mut game,
            p,
            Card::from_name("Discover the Impossible").unwrap(),
            Zone::Hand,
        );
        pick_top(&mut game, spell, card);
        assert!(matches!(
            game.state.pending,
            Pending::ResolutionCasts { .. }
        ));
        assert!(
            !game
                .observe(p.other())
                .objects
                .iter()
                .any(|row| row.id == card)
        );
        assert!(
            game.observe(p.other())
                .resolution_free_casts
                .unwrap()
                .remaining
                .is_empty()
        );
        assert_eq!(
            game.legal_actions().contains(&child(&game, card, face)),
            eligible,
            "{name} on {face:?}"
        );
        if name == "Shock" {
            let mut casting = game.clone();
            let action = child(&casting, card, face);
            act(&mut casting, action);
            act(
                &mut casting,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
            if matches!(casting.state.pending, Pending::PayCosts { .. }) {
                pay(&mut casting);
            }
            if matches!(casting.state.pending, Pending::ResolutionCasts { .. }) {
                act(&mut casting, Action::FinishResolutionCasts);
            }
            settle(&mut casting);
            assert_eq!(casting.object_view(card).zone, Zone::Graveyard);
            assert_eq!(casting.state.players[p.other().index()].life, 18);
        }
        act(&mut game, Action::FinishResolutionCasts);
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        assert!(
            !game
                .observe(p.other())
                .objects
                .iter()
                .any(|row| row.id == card)
        );
    }
}
