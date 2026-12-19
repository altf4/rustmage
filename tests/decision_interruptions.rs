use rustmage::{
    Action, Card, Config, DecisionKind, DeckRules, Hypothesis, LibraryDestination,
    Player::{P0, P1},
    SearchGame, Zone, ZoneReplacementKind, policy,
};

#[test]
fn surveil_replacement_replays_the_forked_library_choice_and_hidden_hand() {
    // Undercity Sewers surveils Progenitus. Leyline of the Void competes
    // with its shuffle effect while the land's trigger is still resolving.
    let progenitus = Card::from_name("Progenitus").unwrap();
    let decks = |hidden| {
        let mut active = vec![progenitus; 10];
        active[0] = Card::from_name("Undercity Sewers").unwrap();
        let mut opponent = vec![hidden; 7];
        opponent[0] = Card::from_name("Leyline of the Void").unwrap();
        [active, opponent]
    };
    let mut live = SearchGame::new(Config {
        decks: decks(Card::Forest),
        seed: 7,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    while live.game().decision_kind() != Some(DecisionKind::EffectLibrary) {
        let game = live.game();
        assert!(game.revision() < 40);
        let actions = game.legal_actions();
        let index = policy::smoke_index(game, &actions);
        live.apply_index(game.actor().unwrap(), game.revision(), index)
            .unwrap();
    }
    let graveyard = LibraryDestination::Graveyard;
    let card = live
        .game()
        .legal_actions()
        .into_iter()
        .find_map(|a| match a {
            Action::ArrangeLibrary { card, destination } if destination == graveyard => Some(card),
            _ => None,
        })
        .unwrap();
    // Assign the opening hand plus the surveilled top from the player's
    // observations. The remaining two slots can be in either order.
    let opening = live.search_position(P0, live.game().revision()).unwrap();
    let first = opening.frames().next().unwrap();
    let view: serde_json::Value = serde_json::from_slice(first.observation()).unwrap();
    let hand: Vec<_> = view["objects"]
        .as_array()
        .unwrap()
        .iter()
        .map(|o| o["id"].as_u64().unwrap() as usize)
        .collect();
    let mut order: Vec<_> = (0..10)
        .filter(|id| !hand.contains(id) && *id != card as usize)
        .collect();
    order.push(card as usize);
    order.extend(hand);
    let proposal = Hypothesis::new(decks(Card::Island), 42, vec![])
        .with_opening_order([order, (0..7).collect()])
        .infer_opponent_actions();
    let fork = |host: &SearchGame| {
        let position = host.search_position(P0, host.game().revision()).unwrap();
        SearchGame::from_hypothesis(&position, proposal.clone(), 123).unwrap()
    };
    let mut direct = fork(&live);
    for host in [&mut direct, &mut live] {
        host.apply(
            P0,
            Action::ArrangeLibrary {
                card,
                destination: graveyard,
            },
        )
        .unwrap();
        assert_eq!(
            host.game().decision_kind(),
            Some(DecisionKind::ZoneReplacement)
        );
        assert!(host.game().observe(P1).zone_replacement_choice.is_none());
    }
    let suspended = live.snapshot();
    let suspended_frame = live
        .search_position(P0, live.game().revision())
        .unwrap()
        .frames()
        .count()
        - 1;
    for effect in [
        ZoneReplacementKind::Exile,
        ZoneReplacementKind::RevealShuffle,
    ] {
        let mut resumed = fork(&live);
        let mut reference = direct.clone();
        let action = Action::ChooseZoneReplacement { effect };
        reference.apply(P0, action.clone()).unwrap();
        let game = resumed.game();
        let index = game
            .legal_actions()
            .iter()
            .position(|a| *a == action)
            .unwrap();
        resumed.apply_index(P0, game.revision(), index).unwrap();
        assert_eq!(resumed.game().decision_kind(), Some(DecisionKind::Priority));
        // Replaying the suspended transaction must not rewind to the
        // hypothesis history seed. Direct play already uses the simulation seed.
        assert_eq!(resumed.game().state.rng, reference.game().state.rng);
        assert_eq!(
            resumed.game().state.players[0].library,
            reference.game().state.players[0].library
        );
        for viewer in [P0, P1] {
            assert_eq!(
                serde_json::to_vec(&resumed.game().observe(viewer)).unwrap(),
                serde_json::to_vec(&reference.game().observe(viewer)).unwrap()
            );
        }
        let peer = resumed.game().observe(P1);
        let exiled = effect == ZoneReplacementKind::Exile;
        assert_eq!(peer.players[0].library_count, 2 + usize::from(!exiled));
        assert_eq!(
            peer.objects
                .iter()
                .any(|o| o.card == progenitus && o.zone == Zone::Exile),
            exiled
        );
        let hand: Vec<_> = peer
            .objects
            .iter()
            .filter(|o| o.zone == Zone::Hand && o.owner == P1)
            .map(|o| o.card)
            .collect();
        assert_eq!(hand, vec![Card::Island; 6]);
        // A later fork may hypothesize an earlier switch of streams. Check
        // the actual hidden library as well as both public continuations.
        let later = resumed
            .search_position(P0, resumed.game().revision())
            .unwrap();
        let history = proposal.clone().with_history_seed(suspended_frame, 123);
        let mut next = SearchGame::from_hypothesis(&later, history, 456).unwrap();
        assert_eq!(
            next.game().state.players[0].library,
            resumed.game().state.players[0].library
        );
        assert!(matches!(
            SearchGame::from_hypothesis(
                &later,
                proposal
                    .clone()
                    .with_history_seed(later.frames().count() - 1, 123),
                456
            ),
            Err(rustmage::ForkError::InvalidSeedFrame)
        ));
        next.apply(P0, Action::Pass).unwrap();
        assert_eq!(live.snapshot(), suspended);
    }
}
