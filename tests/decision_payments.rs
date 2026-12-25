use rustmage::{
    Action, Card, Config, Counters, DecisionKind, DeckRules, Error, Hypothesis, OutsideGameConfig,
    OutsideGameMode,
    Player::{P0, P1},
    SearchGame, Zone, policy,
};

use rustmage_core::cards::{
    authored::{CardExtras, CardRules},
    *,
};

const SELF_SHUFFLER: CardRules = CardRules {
    effect: Effect::Creature(3, 3),
    extras: &CardExtras {
        opening_hand_battlefield: true,
        zone_replacement: Some(ZoneReplacementRule::RevealShuffleSelf),
        ..CardExtras::EMPTY
    },
    activated: &[ActivatedAbility {
        exhaust: false,
        guard: ActivationGuard::Always,
        origin: ActivationOrigin::Battlefield,
        cycling: false,
        cost: ActivationCost {
            sacrifice: true,
            ..ActivationCost::ZERO
        },
        targets: TargetPlan::NONE,
        program: &[Instruction::AddMana(ManaProduction::Fixed([
            0, 0, 0, 0, 0, 3,
        ]))],
        sorcery: false,
        once_per_turn: false,
    }],
    ..CardRules::EMPTY
};

// A library cast leaves a gap. Its rollback must restore that spell above the
// shuffled cards, even when only the sacrificed permanent was shuffled.
#[test]
fn retained_shuffle_restores_a_reversed_library_spell_at_the_top() {
    use crate::support::{put, scenario};
    use rustmage_core::engine::{cast_rollback::CastRollback, search_game::StreamChange};
    const TOP: &[StaticAbilityGroup] = &[StaticAbilityGroup {
        line: 0,
        first_layer: AbilityLayer::Rule,
        fragments: &[StaticAbilityFragment::CastFromLibraryTop(
            CastFilter::InstantSorcery,
        )],
    }];
    const PROVIDER: CardRules = CardRules {
        effect: Effect::Creature(2, 2),
        static_groups: TOP,
        extras: &CardExtras {
            static_ability_groups: TOP,
            ..CardExtras::EMPTY
        },
        ..CardRules::EMPTY
    };
    let _rules = fixture_rules::activate(&[
        (Card::HillGiant, &SELF_SHUFFLER),
        (Card::GrizzlyBears, &PROVIDER),
    ]);
    for (remaining, pay_life) in [(1, false), (0, false), (2, true)] {
        let mut game = scenario(P0);
        while game.state.players[0].library.len() > remaining {
            let top = *game.state.players[0].library.last().unwrap();
            game.move_object(top, Zone::Hand);
        }
        put(&mut game, P0, "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, P0, "Hill Giant", Zone::Battlefield);
        let town = pay_life.then(|| {
            let ashiok = put(
                &mut game,
                P0,
                "Ashiok, Wicked Manipulator",
                Zone::Battlefield,
            );
            game.add_counter(ashiok, CounterKind::Loyalty, 5);
            put(&mut game, P0, "Starting Town", Zone::Battlefield)
        });
        let spell = put(&mut game, P0, "Introduction to Prophecy", Zone::Library);
        let seen = game.object_ref(spell);
        if pay_life {
            game.remember_private_library_top(P0, P1, seen);
        } else if remaining == 1 {
            game.remember_library_top(P0, seen);
        }
        let known = game.observe(P1).known_library_top[0];
        game.state.players[0].mana = [0; 6];
        // Scope the fixture to the foreign-choice failure checkpoint, as in
        // fin_mana_engine. Announcement, sacrifice and reversal use real actions.
        game.state.cast_rollback = Some(Box::new(CastRollback::new(game.state.clone(), P0, spell)));
        game.apply(P0, Action::AnnounceCast { card: spell })
            .unwrap();
        let mana = game
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::ActivateMana { card, .. } if *card == source))
            .unwrap();
        game.apply(P0, mana).unwrap();
        let mut expected = game.state.players[0].library.to_vec();
        assert!(expected.contains(&source) && !expected.contains(&spell));
        let replaced = town.map(|card| Action::ActivateMana {
            card,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 1, 0, 0, 0, 0],
        });
        // Ashiok would exile the actual top card. That choice must
        // happen at priority, outside the retained shuffle.
        if let Some(action) = &replaced {
            crate::support::reject(&mut game, action.clone());
        }
        expected.push(spell);
        game.finish_cast_rollback(false);
        game.state.change_stream(StreamChange {
            seed: 456,
            final_root: true,
        });
        assert_eq!(game.decision_kind(), Some(DecisionKind::ManaRollback));
        assert!(game.observe(P0).mana_rollback.unwrap().can_keep);
        game.apply(P0, Action::ChooseManaRollback { keep: true })
            .unwrap();
        assert_eq!(game.state.players[0].library.as_slice(), expected);
        assert_eq!(game.decision_kind(), Some(DecisionKind::Priority));
        assert_eq!(game.state.rng.0, 456);
        if pay_life {
            assert_eq!(game.private_library_top(P1, P0), Some(seen));
        } else if remaining == 1 {
            assert_eq!(game.public_library_top(P0), Some(seen));
            assert!(known.is_some());
            assert_eq!(game.observe(P1).known_library_top[0], known);
        }
        if let Some(action) = replaced {
            game.apply(P0, action).unwrap();
            assert_eq!(game.object_view(spell).zone, Zone::Exile);
            assert_ne!(game.private_library_top(P1, P0), Some(seen));
            assert_eq!(
                game.state.players[0].library.as_slice(),
                &expected[..expected.len() - 1]
            );
        }
    }
}

#[test]
fn retaining_irreversible_mana_does_not_reshuffle_or_spend_the_fork_stream() {
    let _rules = fixture_rules::activate(&[(Card::HillGiant, &SELF_SHUFFLER)]);
    let companion = Card::from_name("Keruga, the Macrosage").unwrap();
    let outside = OutsideGameConfig {
        mode: OutsideGameMode::CasualCollection,
        pools: [vec![companion], vec![]],
    };
    let mut decks = [vec![Card::Forest; 8], vec![Card::Island; 8]];
    decks[0][0] = Card::HillGiant;
    let mut host = SearchGame::new_with_companions(
        Config {
            decks: decks.clone(),
            seed: 7,
            starting_player: P0,
            deck_rules: DeckRules::Freeform,
        },
        outside.clone(),
    )
    .unwrap();
    let mut opponent = Vec::new();
    let land = loop {
        let game = host.game();
        assert!(game.revision() < 30);
        let actor = game.actor().unwrap();
        let menu = game.legal_actions();
        let action = menu[policy::smoke_index(game, &menu)].clone();
        if actor == P1 {
            opponent.push(action.clone());
        }
        host.apply(actor, action.clone()).unwrap();
        if let Action::PlayLand { card } = action {
            break card;
        }
    };
    host.apply(P0, Action::BeginCompanion).unwrap();
    let activate = host
        .game()
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::ActivateMana { card: 0, .. }))
        .unwrap();
    // Rollback freezes the prefix through the last irreversible
    // event instead of exploring subsets of its funding history.
    let mut prefix = host.game().clone();
    prefix.apply(P0, Action::TapMana { card: land }).unwrap();
    prefix.apply(P0, activate.clone()).unwrap();
    prefix.apply(P0, Action::AbortCompanion).unwrap();
    let saved = prefix.snapshot();
    let first = prefix.observe(P0).mana_rollback.unwrap();
    assert!(first.can_keep && !first.can_reverse);
    assert!(
        !prefix
            .legal_actions()
            .contains(&Action::ChooseManaRollback { keep: false })
    );
    assert_eq!(
        prefix.apply(P0, Action::ChooseManaRollback { keep: false }),
        Err(Error::IllegalAction)
    );
    assert_eq!(prefix.snapshot(), saved);
    for _ in 0..2 {
        prefix
            .apply(P0, Action::ChooseManaRollback { keep: true })
            .unwrap();
    }
    assert_eq!(prefix.decision_kind(), Some(DecisionKind::Priority));
    assert!(prefix.object_view(land).tapped);
    assert_eq!(prefix.object_view(0).zone, Zone::Library);
    host.apply(P0, activate).unwrap();
    host.apply(P0, Action::TapMana { card: land }).unwrap();
    host.apply(P0, Action::AbortCompanion).unwrap();
    let root = host.search_position(P0, host.game().revision()).unwrap();
    assert_eq!(root.current().shuffles(), [1, 0]);
    let before = host.snapshot();
    // The independent history uses a two-card library after the sacrifice.
    // Different simulation seeds would produce both permutations if the
    // completed shuffle were performed a second time.
    let opening = crate::decision_forks::opening_order(&root);
    let other = opening[0][0] as rustmage::CardId;
    let hypothesis = Hypothesis::new(decks, 111, opponent)
        .with_outside(outside)
        .with_opening_order(opening);
    for order in [vec![0, other], vec![other, 0]] {
        let proposal = hypothesis
            .clone()
            .with_shuffles([vec![order.clone()], vec![]]);
        let replay = rustmage::SearchReplay::new(&root, proposal).unwrap();
        for seed in 0..8 {
            let mut world = replay.fork(seed).unwrap();
            let rollback = world.game().state.cast_rollback.as_ref().unwrap();
            let committed = rollback.replay.as_ref().unwrap().current.players[0]
                .library
                .clone();
            assert_eq!(committed.as_slice(), order);
            assert!(world.game().observe(P0).mana_rollback.unwrap().irreversible);
            world
                .apply_at(&root, Action::ChooseManaRollback { keep: true })
                .unwrap();
            assert_eq!(
                world.game().decision_kind(),
                Some(DecisionKind::ManaRollback)
            );
            assert_eq!(world.game().state.players[0].library, committed);
            assert_eq!(world.game().state.rng.0, seed);
            world
                .apply(P0, Action::ChooseManaRollback { keep: false })
                .unwrap();
            assert_eq!(world.game().decision_kind(), Some(DecisionKind::Priority));
            assert_eq!(world.game().state.players[0].library, committed);
            assert_eq!(world.game().state.rng.0, seed);
            assert_eq!(
                world
                    .search_position(P0, world.game().revision())
                    .unwrap()
                    .current()
                    .shuffles(),
                [1, 0]
            );
        }
    }
    assert!(host.snapshot() == before);
}

#[test]
fn companion_abort_forks_after_filtering_and_between_independent_tap_reversals() {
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
    let mut nested = live.clone();
    nested.apply(P0, Action::BeginCompanion).unwrap();
    let original_nested = nested.snapshot();
    assert_eq!(
        nested.apply(
            P0,
            Action::AnnounceMana {
                card: 0,
                ability: 1,
                counter_payment: Counters::default(),
                production: blue,
            }
        ),
        Err(Error::IllegalAction)
    );
    assert_eq!(nested.snapshot(), original_nested);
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
    assert_eq!(payment.game().decision_kind(), Some(DecisionKind::Priority));
    payment.apply(P0, Action::BeginCompanion).unwrap();
    // A companion costs three generic. A full pool admits 56 splits,
    // but accepting or rejecting a raw action needs one direct check.
    let mut many = payment.game().clone();
    many.state.players[P0.index()].mana = [3; 6];
    assert_eq!(
        many.legal_actions()
            .iter()
            .filter(|a| matches!(a, Action::PayCompanion { .. }))
            .count(),
        56
    );
    for (payment, legal) in [([3, 0, 0, 0, 0, 0], true), ([u32::MAX; 6], false)] {
        let proposed = Action::PayCompanion { payment };
        let mut checked = 0;
        let found =
            many.visit_unfiltered_actions(&std::cell::Cell::new(0), Some(&proposed), &mut |a| {
                if matches!(a, Action::PayCompanion { .. }) {
                    checked += 1;
                }
                a == proposed
            });
        assert_eq!(found, legal);
        assert_eq!(checked, usize::from(legal));
        let mut branch = many.clone();
        let before = branch.snapshot();
        assert_eq!(branch.apply(P0, proposed).is_ok(), legal);
        if !legal {
            assert_eq!(branch.snapshot(), before);
        }
    }

    for &card in &forests[1..] {
        payment.apply(P0, Action::TapMana { card }).unwrap();
    }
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
            (1, Card::Forest, [0; 6])
        );
        assert!(event.can_keep);
        second
            .apply(P0, Action::ChooseManaRollback { keep })
            .unwrap();
        assert_eq!(second.game().decision_kind(), Some(DecisionKind::Priority));
        assert_eq!(second.game().actor(), Some(P0));
        let view = second.game().observe(P0);
        assert_eq!(
            view.players[0].mana,
            if keep { [0, 1, 0, 0, 2, 0] } else { blue }
        );
        for id in [0, forests[0]] {
            assert!(view.objects.iter().find(|o| o.id == id).unwrap().tapped);
        }
        for &id in &forests[1..] {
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

/// The first hidden answer offered to the opponent would overflow mana.
/// Inferring that answer must leave the other branch available.
#[test]
fn inference_tries_decline_after_an_overflowing_optional_payment() {
    let _rules = fixture_rules::activate(&[(
        Card::Shock,
        &CardRules {
            effect: Effect::Spell(
                TargetPlan::NONE,
                &[
                    Instruction::MayPlayer {
                        player: PlayerSet::Opponent,
                        skip: 2,
                    },
                    Instruction::AddMana(ManaProduction::Fixed([u32::MAX, 0, 0, 0, 0, 0])),
                    Instruction::AddMana(ManaProduction::Fixed([1, 0, 0, 0, 0, 0])),
                ],
            ),
            ..CardRules::EMPTY
        },
    )]);
    let mut decks = [vec![Card::Mountain; 7], vec![Card::Island; 7]];
    decks[0][0] = Card::Shock;
    let mut host = SearchGame::new(Config {
        decks: decks.clone(),
        seed: 7,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    let accept = Action::ChooseOptional { accept: true };
    let decline = Action::ChooseOptional { accept: false };
    let mut explicit = Vec::new();
    loop {
        let game = host.game();
        assert!(game.revision() < 60, "expected Shock's optional effect");
        let actor = game.actor().unwrap();
        let menu = game.try_legal_actions().unwrap();
        if menu.contains(&accept) {
            assert_eq!(actor, P1);
            assert_eq!(menu.iter().find(|a| **a != Action::Concede), Some(&accept));
            break;
        }
        let action = menu[policy::smoke_index(game, &menu)].clone();
        if actor == P1 {
            explicit.push(action.clone());
        }
        host.apply(actor, action).unwrap();
    }
    let before = host.snapshot();
    assert!(matches!(
        host.apply(P1, accept.clone()),
        Err(Error::CapacityExceeded(_))
    ));
    assert_eq!(host.snapshot(), before);
    host.apply(P1, decline).unwrap();
    let position = host.search_position(P0, host.game().revision()).unwrap();
    let order = crate::decision_forks::opening_order(&position);
    let proposal =
        |actions| Hypothesis::new(decks.clone(), 11, actions).with_opening_order(order.clone());
    explicit.push(accept);
    assert!(matches!(
        SearchGame::from_hypothesis(&position, proposal(explicit), 13),
        Err(rustmage::ForkError::EvidenceUnavailable)
    ));
    let inferred =
        SearchGame::from_hypothesis(&position, proposal(vec![]).infer_opponent_actions(), 13)
            .unwrap();
    assert_eq!(inferred.game().legal_actions(), host.game().legal_actions());
}
