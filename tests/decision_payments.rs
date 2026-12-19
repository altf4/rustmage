use rustmage::{
    Action, Card, Config, Counters, DecisionKind, DeckRules, Error, Hypothesis, OutsideGameConfig,
    OutsideGameMode,
    Player::{P0, P1},
    SearchGame, Zone, policy,
};

#[test]
fn companion_abort_forks_inside_a_mana_ability_and_between_dependent_reversals() {
    let companion = Card::from_name("Keruga, the Macrosage").unwrap();
    let shores = Card::from_name("Unknown Shores").unwrap();
    let outside = |hidden| OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![companion], vec![hidden]],
    };
    let mut setup = Config {
        decks: [vec![Card::Forest; 10], vec![Card::Plains; 10]],
        seed: 7,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    };
    setup.decks[0][0] = shores;
    let mut live = SearchGame::new_with_companions(setup.clone(), outside(Card::Swamp)).unwrap();

    // Wait until four lands are available. Filtering green to blue costs one
    // mana, leaving exactly three mana for the companion special action.
    let mut lands = 0;
    while lands < 4 {
        let game = live.game();
        assert!(game.revision() < 240);
        let actor = game.actor().unwrap();
        let menu = game.legal_actions();
        let action = if menu.contains(&Action::PlayLand { card: 0 }) {
            Action::PlayLand { card: 0 }
        } else if let Some(land) = menu.iter().find(|a| matches!(a, Action::PlayLand { .. })) {
            land.clone()
        } else if menu.contains(&Action::BeginCompanion) {
            Action::Pass
        } else {
            menu[policy::smoke_index(game, &menu)].clone()
        };
        if actor == P0 && matches!(action, Action::PlayLand { .. }) {
            lands += 1;
        }
        live.apply(actor, action).unwrap();
    }
    let proposal = Hypothesis::new(setup.decks, 111, vec![])
        .with_outside(outside(Card::Island))
        .with_opening_order(crate::decision_forks::opening_order(
            &live.search_position(P0, live.game().revision()).unwrap(),
        ))
        .infer_opponent_actions();
    let fork = |host: &SearchGame| {
        assert_eq!(host.game().actor(), Some(P0));
        let position = host.search_position(P0, host.game().revision()).unwrap();
        let world = SearchGame::from_hypothesis(&position, proposal.clone(), 321).unwrap();
        assert_eq!(world.game().actor(), Some(P0));
        world
    };
    let forests: Vec<_> = live
        .game()
        .observe(P0)
        .objects
        .iter()
        .filter(|o| o.zone == Zone::Battlefield && o.card == Card::Forest)
        .map(|o| o.id)
        .collect();
    assert_eq!(forests.len(), 3);
    let green = [0, 0, 0, 0, 1, 0];
    let blue = [0, 1, 0, 0, 0, 0];
    live.apply(P0, Action::BeginCompanion).unwrap();
    live.apply(
        P0,
        Action::AnnounceMana {
            card: 0,
            ability: 1,
            counter_payment: Counters::default(),
            production: blue,
        },
    )
    .unwrap();
    live.apply(P0, Action::TapMana { card: forests[0] })
        .unwrap();
    assert_eq!(live.game().decision_kind(), Some(DecisionKind::PayCosts));
    let original = live.snapshot();
    let mut payment = fork(&live);
    payment
        .apply(P0, Action::PayCosts { payment: green })
        .unwrap();
    assert_eq!(
        payment.game().decision_kind(),
        Some(DecisionKind::CompanionPayment)
    );
    let saved = payment.snapshot();
    let old_revision = payment.game().revision();
    payment.apply(P0, Action::AbortCompanion).unwrap();
    assert_eq!(
        payment.game().decision_kind(),
        Some(DecisionKind::ManaRollback)
    );
    assert!(payment.game().observe(P1).mana_rollback.is_none());

    for keep in [false, true] {
        let mut first = fork(&payment);
        let event = first.game().observe(P0).mana_rollback.unwrap();
        assert_eq!(
            (event.index, event.total, event.definition),
            (0, 2, Card::Forest)
        );
        first
            .apply(P0, Action::ChooseManaRollback { keep })
            .unwrap();
        let mut second = fork(&first);
        let event = second.game().observe(P0).mana_rollback.unwrap();
        assert_eq!(
            (event.index, event.definition, event.payment),
            (1, shores, green)
        );
        // Shores can only retain its activation if its payment survived.
        assert_eq!(event.can_keep, keep);
        second
            .apply(P0, Action::ChooseManaRollback { keep })
            .unwrap();
        assert_eq!(second.game().decision_kind(), Some(DecisionKind::Priority));
        assert_eq!(second.game().actor(), Some(P0));
        let view = second.game().observe(P0);
        assert_eq!(view.players[0].mana, if keep { blue } else { [0; 6] });
        for id in [0, forests[0]] {
            assert_eq!(
                view.objects.iter().find(|o| o.id == id).unwrap().tapped,
                keep
            );
        }
        assert!(view.actions.contains(&Action::BeginCompanion));
        assert_eq!(
            second.game().observe(P1).owned_outside.unwrap()[1],
            Some(vec![Card::Island])
        );
    }

    payment.restore(&saved).unwrap();
    assert_eq!(
        payment.apply_index(P0, old_revision, 0),
        Err(Error::StaleRevision)
    );
    assert_eq!(payment.snapshot(), saved);
    let mut committed = fork(&payment);
    for &card in &forests[1..] {
        committed.apply(P0, Action::TapMana { card }).unwrap();
    }
    committed
        .apply(
            P0,
            Action::PayCompanion {
                payment: [0, 1, 0, 0, 2, 0],
            },
        )
        .unwrap();
    assert_eq!(committed.game().actor(), Some(P0));
    let view = committed.game().observe(P0);
    assert!(
        view.objects
            .iter()
            .any(|o| o.zone == Zone::Hand && o.card == companion)
    );
    assert_eq!(view.players[0].mana, [0; 6]);
    assert_eq!(live.snapshot(), original);
}
