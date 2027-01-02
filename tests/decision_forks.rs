use rustmage::{
    Action, Card, Config, DecisionKind, DeckRules, Error, ForkError, Hypothesis, OutsideGameConfig,
    OutsideGameMode,
    Player::{self, P0, P1},
    SearchGame, SearchPosition, SearchReplay, policy,
};

fn decks(hidden: Card) -> [Vec<Card>; 2] {
    [vec![Card::Forest; 7], vec![hidden; 7]]
}

fn config(hidden: Card, seed: u64) -> Config {
    Config {
        decks: decks(hidden),
        seed,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    }
}

fn position(host: &SearchGame) -> SearchPosition {
    let game = host.game();
    host.search_position(game.actor().unwrap(), game.revision())
        .unwrap()
}

// These decks have no mulligans, searches or shuffles after setup. The viewer's
// hand and subsequent draws give the order of first sightings. The opponent
// shows at most six cards, so all of them can start in their opening hand.
pub(super) fn opening_order(position: &SearchPosition) -> [Vec<usize>; 2] {
    #[derive(serde::Deserialize)]
    struct View {
        objects: Vec<Object>,
    }
    #[derive(serde::Deserialize)]
    struct Object {
        id: usize,
    }
    let mut seen = Vec::new();
    for frame in position.frames() {
        let view: View = serde_json::from_slice(frame.observation()).unwrap();
        for object in view.objects {
            if !seen.contains(&object.id) {
                seen.push(object.id);
            }
        }
    }
    let [ours, theirs] = position.deck_sizes();
    [0..ours, ours..ours + theirs].map(|ids| {
        let mut order: Vec<_> = seen.iter().copied().filter(|id| ids.contains(id)).collect();
        order.extend(ids.clone().filter(|id| !seen.contains(id)));
        order.into_iter().rev().map(|id| id - ids.start).collect()
    })
}

fn pool(hidden: Vec<Card>) -> OutsideGameConfig {
    OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![], hidden],
    }
}

#[test]
fn owned_evidence_is_independent_of_live_secrets_and_randomness() {
    let a = SearchGame::new(config(Card::Island, 3)).unwrap();
    let b =
        SearchGame::new_with_outside(config(Card::Swamp, 97), pool(vec![Card::Plains])).unwrap();
    let pa = position(&a);
    let pb = position(&b);
    assert_eq!(pa, pb);
    assert_eq!(pa.main(), &[Card::Forest; 7]);
    assert!(pa.outside().is_empty());
    assert_eq!(a.search_position(P1, 0), Err(ForkError::WrongActor));
    assert_eq!(a.search_position(P0, 1), Err(ForkError::StaleRevision));
    drop((a, b));
    let proposal =
        Hypothesis::new(decks(Card::Mountain), 123, vec![]).with_outside(pool(vec![Card::Forest]));
    let mut raw = SearchGame::from_hypothesis(&pa, proposal.clone(), 42).unwrap();
    let mut indexed = SearchGame::from_hypothesis(&pb, proposal, 42).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    assert!(
        raw.game()
            .observe(P1)
            .objects
            .iter()
            .all(|o| o.card == Card::Mountain)
    );
    let snapshot = raw.snapshot();
    SearchGame::take_frame_captures();
    assert_eq!(raw.apply(P1, Action::Keep), Err(Error::WrongActor));
    assert_eq!(raw.apply(P0, Action::Pass), Err(Error::IllegalAction));
    assert_eq!(raw.snapshot(), snapshot);
    // A rejected raw proposal has no replay output. In particular it
    // must not serialize every choice in a potentially large menu.
    assert_eq!(SearchGame::take_frame_captures(), 0);
    let i = raw
        .game()
        .legal_actions()
        .iter()
        .position(|a| *a == Action::Mulligan)
        .unwrap();
    raw.apply_at(&pa, Action::Mulligan).unwrap();
    assert_eq!(indexed.snapshot(), snapshot);
    SearchGame::take_frame_captures();
    indexed.apply_index(P0, 0, i).unwrap();
    assert_eq!(SearchGame::take_frame_captures(), 2);
    for host in [&mut raw, &mut indexed] {
        host.apply(P1, Action::Keep).unwrap();
        assert_eq!(host.game().decision_kind(), Some(DecisionKind::Bottom));
        assert_eq!(position(host).current().shuffles(), [1, 0]);
    }
    assert_eq!(raw.snapshot(), indexed.snapshot());
    raw.restore(&snapshot).unwrap();
    assert_eq!(raw.snapshot(), snapshot);
    assert_eq!(raw.apply_at(&pa, Action::Keep), Err(Error::StaleRevision));
    assert_eq!(raw.apply_index(P0, 0, i), Err(Error::StaleRevision));
    assert_eq!(raw.snapshot(), snapshot);
    let restored = position(&raw);
    assert_eq!(restored.frames().count(), 1);
    assert_ne!(restored.revision(), pa.revision());
    let world = SearchGame::from_hypothesis(
        &restored,
        Hypothesis::new(decks(Card::Island), 8, vec![]),
        9,
    )
    .unwrap();
    assert_eq!(position(&world), restored);
    raw.apply(P1, Action::Concede).unwrap();
    assert_eq!(raw.game().decision_kind(), None);
    assert_eq!(
        raw.search_position(P0, raw.game().revision()),
        Err(ForkError::GameOver)
    );
}

#[test]
fn reject_inconsistent_registration_actions_chance_and_earlier_evidence() {
    let mut game = SearchGame::new(config(Card::Island, 5)).unwrap();
    game.apply(P0, Action::Mulligan).unwrap();
    game.apply(P1, Action::Keep).unwrap();
    let root = position(&game);
    let proposal = || Hypothesis::new(decks(Card::Island), 14, vec![Action::Keep]);
    let mut wrong = decks(Card::Island);
    wrong[0][6] = Card::Plains;
    assert!(matches!(
        SearchGame::from_hypothesis(&root, Hypothesis::new(wrong, 14, vec![Action::Keep]), 7),
        Err(ForkError::RegistrationMismatch)
    ));
    assert!(matches!(
        SearchGame::from_hypothesis(&root, Hypothesis::new(decks(Card::Island), 14, vec![]), 7),
        Err(ForkError::WrongActionCount)
    ));
    assert!(matches!(
        SearchGame::from_hypothesis(
            &root,
            Hypothesis::new(decks(Card::Island), 14, vec![Action::Mulligan]),
            7
        ),
        Err(ForkError::IncompatibleHistory { .. })
    ));
    assert!(matches!(
        SearchGame::from_hypothesis(
            &root,
            proposal().with_opening_order([vec![0; 7], (0..7).collect()]),
            7
        ),
        Err(ForkError::InvalidOrder)
    ));
    assert!(matches!(
        SearchGame::from_hypothesis(
            &root,
            proposal().with_shuffles([vec![vec![1; 7]], vec![]]),
            7
        ),
        Err(ForkError::InvalidOrder)
    ));
    assert!(matches!(
        SearchGame::from_hypothesis(
            &root,
            Hypothesis::new(decks(Card::Island), 14, vec![]).with_inference_limit(0),
            7
        ),
        Err(ForkError::InferenceLimit { .. })
    ));
    let mut world = SearchGame::from_hypothesis(
        &root,
        proposal().with_shuffles([vec![(0..7).collect()], vec![]]),
        7,
    )
    .unwrap();
    assert_eq!(position(&world), root);
    let choices: Vec<_> = world
        .game()
        .legal_actions()
        .into_iter()
        .filter(|a| matches!(a, Action::Bottom { .. }))
        .collect();
    let mut other = world.clone();
    world.apply(P0, choices[0].clone()).unwrap();
    other.apply(P0, choices[1].clone()).unwrap();
    assert_ne!(world.snapshot(), other.snapshot());
    assert_eq!(position(&game), root);
}

#[test]
fn companions_defer_the_opening_shuffle_until_the_second_declaration() {
    let mut host = SearchGame::new_with_companions(config(Card::Island, 5), pool(vec![])).unwrap();
    for viewer in [P0, P1, P0] {
        let root = position(&host);
        assert_eq!(root.viewer(), viewer);
        let proposal = Hypothesis::new(decks(Card::Island), 21, vec![])
            .with_outside(pool(vec![]))
            .infer_opponent_actions();
        let world = SearchGame::from_hypothesis(&root, proposal, 99).unwrap();
        assert_eq!(position(&world), root);
        if host.game().decision_kind() == Some(DecisionKind::CompanionChoice) {
            host.apply(viewer, Action::ChooseCompanion { index: None })
                .unwrap();
        }
    }
    assert_eq!(host.game().decision_kind(), Some(DecisionKind::Mulligan));
}

#[test]
fn full_game_every_revision_can_be_forked_and_resumed() {
    let mut config = config(Card::Island, 26);
    for deck in &mut config.decks {
        deck.resize(9, deck[0]);
    }
    let mut host = SearchGame::new(config.clone()).unwrap();
    let mut reference = host.clone();
    let mut history = Vec::<(Player, Action)>::new();
    let mut visited = std::collections::BTreeSet::new();
    while let Some(actor) = host.game().actor() {
        assert!(history.len() < 300);
        let root = position(&host);
        let before = host.snapshot();
        let actions = host.game().legal_actions();
        let index = policy::smoke_index(host.game(), &actions);
        // A deterministic reference trajectory for this test only. A separate
        // cross-deal test above verifies that real hidden cards are unnecessary.
        let opponents = history
            .iter()
            .filter(|(p, _)| *p != actor)
            .map(|(_, a)| a.clone())
            .collect();
        let hypothesis = Hypothesis::new(config.decks.clone(), 26, opponents);
        let mut branch = SearchGame::from_hypothesis(&root, hypothesis, 42).unwrap();
        assert_eq!(position(&branch), root);
        visited.insert(host.game().decision_kind().unwrap());
        branch.apply_index(actor, root.revision(), index).unwrap();
        assert_eq!(host.snapshot(), before);
        host.apply_at(&root, actions[index].clone()).unwrap();
        rustmage_core::engine::Game::with_full_sba_checks(|| {
            reference
                .apply_index(actor, root.revision(), index)
                .unwrap();
        });
        assert_eq!(reference.snapshot(), host.snapshot());
        assert_eq!(
            reference.game().legal_actions(),
            host.game().legal_actions()
        );
        history.push((actor, actions[index].clone()));
        for viewer in [P0, P1] {
            assert_eq!(
                serde_json::to_vec(&host.game().observe(viewer)).unwrap(),
                serde_json::to_vec(&branch.game().observe(viewer)).unwrap()
            );
        }
    }
    assert!(host.game().outcome().is_some());
    for kind in [
        DecisionKind::Mulligan,
        DecisionKind::Priority,
        DecisionKind::Attackers,
    ] {
        assert!(visited.contains(&kind), "{visited:?}");
    }
    assert!(DecisionKind::ALL.contains(&DecisionKind::SpendTurnSkip));
    assert!(DecisionKind::ALL.contains(&DecisionKind::GuessManaValue));
    assert!(DecisionKind::ALL.contains(&DecisionKind::EntryTributeOrder));
    assert!(DecisionKind::ALL.contains(&DecisionKind::EntryTribute));
    assert_eq!(DecisionKind::ALL.len(), 165);
}

#[test]
fn a_reshuffle_cannot_erase_what_the_actor_saw_before_mulliganing() {
    let mut setup = config(Card::Plains, 7);
    setup.decks[0] = [vec![Card::Forest; 14], vec![Card::Island; 14]].concat();
    let mut host = SearchGame::new(setup.clone()).unwrap();
    let seen = host.game().observe(P0).objects;
    host.apply(P0, Action::Mulligan).unwrap();
    host.apply(P1, Action::Keep).unwrap();
    let current = host.game().observe(P0);
    let old = |card| {
        seen.iter()
            .find(|o| o.card == card && !current.objects.iter().any(|now| now.id == o.id))
            .unwrap()
            .id as usize
    };
    // The same identities are out of sight at the root. Changing their
    // assignments would silently contradict the player's first hand.
    let root = position(&host);
    let correct = Hypothesis::new(setup.decks.clone(), 7, vec![Action::Keep]);
    let mut replay = SearchReplay::new(&root, correct).unwrap();
    setup.decks[0].swap(old(Card::Forest), old(Card::Island));
    let mut candidate = SearchGame::new(setup.clone()).unwrap();
    candidate.apply(P0, Action::Mulligan).unwrap();
    candidate.apply(P1, Action::Keep).unwrap();
    assert_eq!(position(&candidate).current(), position(&host).current());
    assert_ne!(position(&candidate), position(&host));
    assert_eq!(
        replay.advance(&position(&candidate), vec![]),
        Err(ForkError::IncompatibleHistory { frame: 0 })
    );
    assert_eq!(replay.position(), &root);
    assert_eq!(position(&replay.fork(17).unwrap()), root);
    let wrong = Hypothesis::new(setup.decks, 7, vec![Action::Keep]);
    assert!(matches!(
        SearchGame::from_hypothesis(&position(&host), wrong, 17),
        Err(ForkError::IncompatibleHistory { frame: 0 })
    ));
}

#[test]
fn replay_advances_only_through_compatible_history_and_stays_usable_after_rejection() {
    let mut host = SearchGame::new(config(Card::Island, 5)).unwrap();
    let opening = position(&host);
    let initial = host.snapshot();
    let proposal = |opponent| Hypothesis::new(decks(Card::Swamp), 41, opponent);
    let mut replay = SearchReplay::new(&opening, proposal(vec![])).unwrap();
    assert_eq!(opening.history_len(), 0);

    host.apply(P0, Action::Keep).unwrap();
    assert_eq!(
        replay.advance(&position(&host), vec![]),
        Err(ForkError::WrongActor)
    );
    host.apply(P1, Action::Keep).unwrap();
    let next = position(&host);
    assert_eq!(next.history_len(), 2);
    assert_eq!(
        replay.advance(&next, vec![]),
        Err(ForkError::WrongActionCount)
    );
    assert!(matches!(
        replay.advance(&next, vec![Action::Mulligan]),
        Err(ForkError::IncompatibleHistory { .. })
    ));
    let different = SearchGame::new_with_outside(
        config(Card::Island, 5),
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![Card::Shock], vec![]],
        },
    )
    .unwrap();
    assert_eq!(
        replay.advance(&position(&different), vec![]),
        Err(ForkError::RegistrationMismatch)
    );
    assert_eq!(replay.position(), &opening);

    replay.advance(&next, vec![Action::Keep]).unwrap();
    let saved = host.snapshot();
    let mut rollout = replay.fork(101).unwrap();
    let direct = SearchGame::from_hypothesis(&next, proposal(vec![Action::Keep]), 101).unwrap();
    assert_eq!(rollout.snapshot(), direct.snapshot());
    rollout.apply(P0, Action::Concede).unwrap();
    assert_eq!(replay.fork(101).unwrap().snapshot(), direct.snapshot());
    assert_ne!(
        replay.fork(202).unwrap().game().state.rng,
        direct.game().state.rng
    );
    assert_eq!(host.snapshot(), saved);

    // A restore can yield a newer revision with exactly the same history.
    host.restore(&saved).unwrap();
    let restored = position(&host);
    assert!(restored.revision() > next.revision());
    replay.advance(&restored, vec![]).unwrap();
    assert_eq!(position(&replay.fork(101).unwrap()), restored);
    host.restore(&initial).unwrap();
    assert_eq!(
        replay.advance(&position(&host), vec![]),
        Err(ForkError::IncompatibleHistory { frame: 0 })
    );
    host.apply(P0, Action::Mulligan).unwrap();
    host.apply(P1, Action::Keep).unwrap();
    // The length matches again, but the viewer made a different choice.
    assert_eq!(
        replay.advance(&position(&host), vec![]),
        Err(ForkError::IncompatibleHistory { frame: 0 })
    );
    assert_eq!(replay.position(), &restored);
    assert_eq!(replay.fork(101).unwrap().snapshot(), direct.snapshot());
}
