//! A recorded payment must be indistinguishable from its individual actions.
use rustmage::{
    Action, AutoTapOptions, AutoTapStatus, Card, Config, DecisionKind, DeckRules, Error,
    Hypothesis,
    Player::{P0, P1},
    SearchGame, SearchReplay, Zone,
};

// The two deals from decision_fork_audit/fixture.rs give the same opening
// hands and library orders from independent streams. All actions below are
// scripted. Neither private cards nor a seed are read from the live game.
const LIVE: u64 = 66_080;
const SAMPLE: u64 = 231_424;
const ROLLOUT: u64 = 19;

fn decks() -> [Vec<Card>; 2] {
    let mut payer = vec![Card::Swamp; 12];
    payer[1] = Card::Island;
    payer[2] = Card::Island;
    payer[4] = Card::Plains;
    payer[5] = Card::Mountain;
    payer[6] = Card::from_name("Boom Box").unwrap();
    payer[8] = Card::from_name("Counterspell").unwrap();
    [payer, vec![Card::Forest; 12]]
}

fn setup(decks: [Vec<Card>; 2]) -> (SearchGame, [Vec<Action>; 2]) {
    setup_with(decks, |_| None)
}

fn setup_with(
    decks: [Vec<Card>; 2],
    mut extra: impl FnMut(&rustmage::Game) -> Option<Action>,
) -> (SearchGame, [Vec<Action>; 2]) {
    let mut live = SearchGame::new(Config {
        decks,
        seed: LIVE,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    let mut history = [Vec::new(), Vec::new()];
    let mut lands = [
        [1, 2, 4, 5].into_iter().peekable(),
        [14, 15, 16, 18].into_iter().peekable(),
    ];
    for _ in 0..300 {
        let game = live.game();
        let actor = game.actor().unwrap();
        let action = extra(game).unwrap_or_else(|| match game.decision_kind().unwrap() {
            DecisionKind::Mulligan => Action::Keep,
            DecisionKind::Attackers => Action::FinishAttackers,
            DecisionKind::Blockers => Action::FinishBlockers,
            DecisionKind::OpeningHand => Action::FinishOpeningHand,
            DecisionKind::X => Action::ChooseX { value: 0 },
            DecisionKind::Targets => {
                if game.legal_actions().contains(&Action::FinishTargets) {
                    Action::FinishTargets
                } else {
                    Action::ChooseTarget {
                        target: rustmage::Target::Player(P0),
                    }
                }
            }
            DecisionKind::Priority => {
                let land = &mut lands[actor.index()];
                if actor == P0 && land.peek().is_none() {
                    Action::AnnounceCast { card: 6 }
                } else if let Some(&card) = land.peek()
                    && game.legal_actions().contains(&Action::PlayLand { card })
                {
                    land.next();
                    Action::PlayLand { card }
                } else {
                    Action::Pass
                }
            }
            other => panic!("unexpected {other:?} in scripted deal"),
        });
        history[actor.index()].push(action.clone());
        if matches!(action, Action::AnnounceCast { .. }) {
            // Restore changes the host revision, independent of evidence length.
            // A reconstructed payer must still observe the same attempt ID.
            live.restore(&live.snapshot()).unwrap();
        }
        live.apply(actor, action).unwrap();
        if live.game().actor() == Some(P0)
            && live.game().decision_kind() == Some(DecisionKind::PayCosts)
        {
            return (live, history);
        }
    }
    panic!("did not reach the payment")
}

#[test]
fn hidden_library_cards_cannot_change_the_automatic_evidence_budget() {
    let mut before = None;
    for hidden in [
        Card::Island,
        Card::from_name("Ashiok, Wicked Manipulator").unwrap(),
    ] {
        let mut opponent = vec![Card::Island; 60];
        opponent[59] = hidden;
        let mut live = evidence_deal("Grizzly Bears", 2, 12, opponent);
        let game = live.game();
        let revision = game.revision();
        let attempt = game.attempt_view(P0).unwrap().attempt_id;
        let options = AutoTapOptions::default();
        let view = serde_json::to_vec(&game.observe(P0)).unwrap();
        let plan = live
            .plan_mana_payment(P0, revision, attempt, &options)
            .unwrap();
        if let Some((expected_view, expected_plan)) = &before {
            assert_eq!(&view, expected_view);
            assert_eq!(&plan, expected_plan);
        }
        assert_eq!(plan.status, AutoTapStatus::Completed);
        assert_eq!(
            live.auto_pay_mana(P0, revision, attempt, &options),
            Ok(plan.clone())
        );
        before = Some((view, plan));
    }
}

fn check_concealed_borrower(arrange: impl Fn([Vec<Card>; 2], Card) -> SearchGame) {
    let mut before = None;
    for hidden in [Card::Forest, Card::from_name("Mirran Safehouse").unwrap()] {
        let mut deal = decks();
        deal[0][6] = Card::from_name("Channeled Force").unwrap();
        let mut live = arrange(deal, hidden);
        // At X=0 the discard is empty but the spell still has an ordered
        // cost. Leave one Island and the Mountain untapped.
        for card in [1, 4] {
            live.apply(P0, Action::TapMana { card }).unwrap();
        }
        let game = live.game();
        let view = serde_json::to_vec(&game.observe(P0)).unwrap();
        let revision = game.revision();
        let attempt = game.attempt_view(P0).unwrap().attempt_id;
        let opt = AutoTapOptions::default();
        let plan = live.plan_mana_payment(P0, revision, attempt, &opt).unwrap();
        if let Some((expected_view, expected_plan)) = &before {
            assert_eq!(&view, expected_view);
            assert_eq!(&plan, expected_plan);
        }
        assert_eq!(plan.status, AutoTapStatus::Completed);
        assert_eq!(
            live.auto_pay_mana(P0, revision, attempt, &opt),
            Ok(plan.clone())
        );
        before = Some((view, plan));
    }
}

#[test]
fn a_borrower_in_the_opponents_hand_cannot_change_a_recorded_payment() {
    check_concealed_borrower(|mut deal, hidden| {
        for (i, slot) in deal[1].iter_mut().enumerate() {
            if ![14, 15, 16, 18].contains(&(12 + i)) {
                *slot = hidden;
            }
        }
        setup(deal).0
    });
}

#[test]
fn a_face_down_exile_cannot_change_a_recorded_payment() {
    // On the opponent's second turn Collector's Cage hides card 12.
    check_concealed_borrower(|mut deal, hidden| {
        deal[1][0] = hidden;
        deal[1][2] = Card::Plains;
        deal[1][3] = Card::Plains;
        deal[1][11] = Card::from_name("Collector's Cage").unwrap();
        let (live, _) = setup_with(deal, |game| {
            if game.actor() != Some(P1) {
                return None;
            }
            let actions = game.legal_actions();
            actions.into_iter().find(|a| {
                matches!(
                    a,
                    Action::AnnounceCast { card: 23 }
                        | Action::PutTrigger { .. }
                        | Action::SelectLibrary { card: 12 }
                        | Action::FinishLibrarySelection
                        | Action::PayCosts { .. }
                ) || (game.decision_kind() == Some(DecisionKind::PayCosts)
                    && matches!(a, Action::TapMana { card: 14 | 15 }))
            })
        });
        assert!(
            live.game()
                .observe(P1)
                .objects
                .iter()
                .any(|o| o.id == 12 && o.zone == Zone::Exile)
        );
        assert!(!live.game().observe(P0).objects.iter().any(|o| o.id == 12));
        live
    });
}

// Even a fully funded spell needs the entire pre-action menu for both seats.
// Do not project damage or counter placement from an unselected mana source.
fn check_floating_payment(mut live: SearchGame, source: u32, ability: u16) {
    live.apply(P0, Action::TapMana { card: 1 }).unwrap();
    let game = live.game();
    assert!(!game.legal_actions().iter().any(|a| {
        matches!(a, Action::ActivateMana { card, ability: index, .. }
            if *card == source && *index == ability)
    }));
    let revision = game.revision();
    let attempt = game.attempt_view(P0).unwrap().attempt_id;
    let options = AutoTapOptions::default();
    let root = live.snapshot();
    let pay = Action::PayCosts {
        payment: [0, 1, 0, 0, 0, 0],
    };
    let plain = game
        .plan_mana_payment(P0, revision, attempt, &options)
        .unwrap();
    assert_eq!(plain.actions, std::slice::from_ref(&pay));
    let plan = live
        .plan_mana_payment(P0, revision, attempt, &options)
        .unwrap();
    assert_eq!(plan, plain);
    assert_eq!(live.snapshot(), root);
    let mut manual = live.clone();
    manual.apply(P0, pay).unwrap();
    assert_eq!(
        live.auto_pay_mana(P0, revision, attempt, &options),
        Ok(plan)
    );
    assert_eq!(live.snapshot(), manual.snapshot());
    assert!(live.game().attempt_view(P0).is_none());
}

#[test]
fn an_unselected_painland_cannot_start_a_damage_projection_for_evidence() {
    let mut deal = decks();
    deal[0][5] = Card::from_name("Shivan Reef").unwrap();
    deal[0][6] = Card::from_name("Opt").unwrap();
    let (live, _) = setup(deal);
    check_floating_payment(live, 5, 1);
}

#[test]
fn an_unselected_stadium_cannot_start_a_counter_projection_for_evidence() {
    let mut deal = decks();
    deal[0][6] = Card::from_name("Strixhaven Stadium").unwrap();
    deal[0][8] = Card::from_name("Opt").unwrap();
    let (mut live, _) = setup(deal);
    for card in [2, 4, 5] {
        live.apply(P0, Action::TapMana { card }).unwrap();
    }
    live.apply(
        P0,
        Action::PayCosts {
            payment: [1, 1, 0, 1, 0, 0],
        },
    )
    .unwrap();
    live.apply(P0, Action::Pass).unwrap();
    live.apply(P1, Action::Pass).unwrap();
    live.apply(P0, Action::AnnounceCast { card: 8 }).unwrap();
    check_floating_payment(live, 6, 0);
}

#[test]
fn a_large_pre_action_menu_leaves_both_histories_unchanged() {
    // A recorded action must retain the entire pre-action menu, even
    // though unrecorded play can pay on a larger board of basic lands.
    check_evidence_plan("Grizzly Bears", 33, 24, AutoTapStatus::NeedsDecision);
}

#[test]
fn hands_do_not_consume_the_recorded_payment_battlefield_limit() {
    // Even this simple payment used to hand off at 22 lands because
    // hands and the announced spell counted as permanents.
    check_evidence_plan("Grizzly Bears", 22, 20, AutoTapStatus::Completed);
    check_evidence_plan("Grizzly Bears", 32, 24, AutoTapStatus::Completed);
}

#[test]
fn identical_basic_lands_share_proofs_across_recorded_payment_choices() {
    // Recording each pre-action menu needs at most one extra proof
    // for the remaining equivalent sources.
    check_evidence_plan("Gigantosaurus", 17, 20, AutoTapStatus::Completed);
}

fn evidence_deal(name: &str, minimum_lands: usize, deck: usize, opponent: Vec<Card>) -> SearchGame {
    let mut payer = vec![Card::Forest; deck];
    payer[6] = Card::from_name(name).unwrap();
    let mut live = SearchGame::new(Config {
        decks: [payer, opponent],
        seed: LIVE,
        starting_player: P0,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    let mut lands = 0;
    for _ in 0..1000 {
        let game = live.game();
        let actor = game.actor().unwrap();
        let action = match game.decision_kind().unwrap() {
            DecisionKind::Mulligan => Action::Keep,
            DecisionKind::OpeningHand => Action::FinishOpeningHand,
            DecisionKind::Attackers => Action::FinishAttackers,
            DecisionKind::Blockers => Action::FinishBlockers,
            DecisionKind::Priority => {
                let actions = game.legal_actions();
                let cast = Action::AnnounceCast { card: 6 };
                if actor == P0 && lands >= minimum_lands && actions.contains(&cast) {
                    cast
                } else if let Some(play) = actions
                    .into_iter()
                    .find(|a| matches!(a, Action::PlayLand { .. }))
                {
                    lands += 1;
                    play
                } else {
                    Action::Pass
                }
            }
            DecisionKind::PayCosts => break,
            other => panic!("unexpected {other:?}"),
        };
        live.apply(actor, action).unwrap();
    }
    live
}

fn check_evidence_plan(name: &str, minimum_lands: usize, deck: usize, expected: AutoTapStatus) {
    use rustmage_core::engine::funding::planner::{
        TEST_PAYMENT_PROJECTIONS,
        units::{TEST_UNIT_ALLOCATIONS, TEST_UNIT_STEPS},
    };
    let mut live = evidence_deal(name, minimum_lands, deck, vec![Card::Island; 32]);
    let objects = &live.game().state.objects;
    assert_eq!(
        objects
            .iter()
            .filter(|o| o.zone == Zone::Battlefield)
            .count(),
        minimum_lands
    );
    if minimum_lands >= 22 {
        assert!(
            objects
                .iter()
                .filter(|o| !matches!(o.zone, Zone::Library | Zone::Outside))
                .count()
                > 32
        );
    }
    let rev = live.game().revision();
    let id = live.game().attempt_view(P0).unwrap().attempt_id;
    let options = AutoTapOptions::default();
    let position = live.search_position(P0, rev).unwrap();
    let bytes = live.recorded_view_bytes();
    let root = live.snapshot();
    let raw = live
        .game()
        .plan_mana_payment(P0, rev, id, &options)
        .unwrap();
    assert_eq!(raw.status, AutoTapStatus::Completed);
    TEST_PAYMENT_PROJECTIONS.set(0);
    TEST_UNIT_STEPS.set(0);
    TEST_UNIT_ALLOCATIONS.set(0);
    let plan = live.plan_mana_payment(P0, rev, id, &options).unwrap();
    assert!(TEST_PAYMENT_PROJECTIONS.get() <= TEST_UNIT_ALLOCATIONS.get());
    let steps = TEST_UNIT_STEPS.get();
    let allocations = TEST_UNIT_ALLOCATIONS.get();
    assert!(allocations <= 64);
    assert!(steps <= allocations * live.game().state.objects.len());
    assert_eq!(
        plan.status, expected,
        "{minimum_lands} lands, {steps} inspected, {allocations} allocations"
    );
    assert_eq!(steps != 0, expected == AutoTapStatus::Completed);
    assert_eq!(live.snapshot(), root);
    assert_eq!(live.game().revision(), rev);
    assert_eq!(live.recorded_view_bytes(), bytes);
    let mut assisted = live.clone();
    if expected == AutoTapStatus::Completed {
        assert_eq!(plan, raw);
        assert!(allocations <= 5, "{allocations} allocations");
        assert_eq!(
            assisted.auto_pay_mana(P0, rev, id, &options),
            Ok(plan.clone())
        );
    } else {
        assert!(plan.actions.is_empty() && plan.payment.is_none());
        for limit in [0, usize::MAX] {
            TEST_UNIT_STEPS.set(0);
            assert_eq!(
                live.auto_pay_mana_with_limit(P0, rev, id, &options, limit),
                Ok(plan.clone())
            );
            assert_eq!(TEST_UNIT_STEPS.get(), steps);
            assert_eq!(live.snapshot(), root);
            assert_eq!(live.game().revision(), rev);
            assert_eq!(live.recorded_view_bytes(), bytes);
            assert_eq!(live.search_position(P0, rev).unwrap(), position);
        }
    }
    for action in raw.actions {
        live.apply(P0, action).unwrap();
    }
    assert!(live.game().attempt_view(P0).is_none());
    assert!(live.recorded_view_bytes() > bytes);
    if expected == AutoTapStatus::Completed {
        assert_eq!(assisted.snapshot(), live.snapshot());
        assert_eq!(assisted.recorded_view_bytes(), live.recorded_view_bytes());
    }
}

#[test]
fn recorded_menu_puts_the_needed_color_first_without_reordering_other_taps() {
    let mut deal = decks();
    deal[0][6] = Card::GoblinPiker;
    let (mut live, _) = setup(deal);
    let mut manual = live.clone();
    let game = live.game();
    let revision = game.revision();
    let attempt = game.attempt_view(P0).unwrap().attempt_id;
    let taps: Vec<_> = game
        .legal_actions()
        .into_iter()
        .filter_map(|a| match a {
            Action::TapMana { card } => Some(card),
            _ => None,
        })
        .collect();
    // The Mountain is last by ID, but it pays the red symbol.
    assert_eq!(taps, [5, 1, 2, 4]);
    let paid = live
        .auto_pay_mana(P0, revision, attempt, &AutoTapOptions::default())
        .unwrap();
    assert_eq!(paid.status, AutoTapStatus::Completed);
    for action in paid.actions {
        manual.apply(P0, action).unwrap();
    }
    assert_eq!(live.snapshot(), manual.snapshot());
}

#[test]
fn atomic_payment_preserves_both_histories_and_future_draws() {
    let (mut live, [mut ours, theirs]) = setup(decks());
    let revision = live.game().revision();
    let attempt = live.game().observe(P0).attempt.unwrap().attempt_id;
    let options = AutoTapOptions::default();
    let position = live.search_position(P0, revision).unwrap();
    let mut replay =
        SearchReplay::new(&position, Hypothesis::new(decks(), SAMPLE, theirs)).unwrap();
    let mut branch = replay.fork(ROLLOUT).unwrap();
    let mut raw = branch.clone();
    let root = branch.snapshot();

    let plan = branch
        .plan_mana_payment(P0, revision, attempt, &options)
        .unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed);
    assert_eq!(plan.payment, Some([1, 0, 0, 1, 0, 0]));
    let steps = plan.actions.len();
    assert_eq!(steps, 3);
    assert_eq!(branch.snapshot(), root);
    let protected = AutoTapOptions {
        protected_sources: branch
            .game()
            .observe(P0)
            .objects
            .into_iter()
            .filter(|o| o.zone == Zone::Battlefield && o.controller == P0)
            .map(|o| o.reference)
            .collect(),
        ..Default::default()
    };
    let declined = branch
        .auto_pay_mana(P0, revision, attempt, &protected)
        .unwrap();
    assert_eq!(declined.status, AutoTapStatus::InsufficientSupportedMana);
    assert!(declined.actions.is_empty());
    assert_eq!(
        branch.auto_pay_mana(P1, revision, attempt, &options),
        Err(Error::WrongActor)
    );
    assert!(
        branch
            .auto_pay_mana(P0, revision, attempt + 1, &options)
            .is_err()
    );
    assert_eq!(
        branch.auto_pay_mana_with_limit(P0, revision, attempt, &options, steps - 1),
        Err(Error::StepLimitExceeded)
    );
    assert_eq!(branch.snapshot(), root);
    assert_eq!(branch.game().revision(), revision);

    let paid = branch
        .auto_pay_mana_with_limit(P0, revision, attempt, &options, steps)
        .unwrap();
    assert_eq!(paid, plan);
    assert_eq!(raw.snapshot(), root);
    assert_eq!(live.search_position(P0, revision).unwrap(), position);
    for action in &plan.actions {
        raw.apply(P0, action.clone()).unwrap();
    }
    assert_eq!(branch.snapshot(), raw.snapshot());
    let next = revision + steps as u64;
    assert_eq!(branch.game().revision(), next);
    assert_eq!(
        live.auto_pay_mana(P0, revision, attempt, &options).unwrap(),
        plan
    );
    let after = live.search_position(P0, next).unwrap();
    assert_eq!(after.history_len(), position.history_len() + steps);
    let frames = after.frames().skip(position.history_len()).take(steps);
    assert!(frames.map(|f| f.action().unwrap()).eq(&plan.actions));
    replay.advance(&after, vec![]).unwrap();
    assert_eq!(replay.fork(ROLLOUT).unwrap().snapshot(), raw.snapshot());

    // Give the opponent priority. The player-safe history contains views of
    // intermediate tapped lands, but none of the payer's actions or menus.
    for host in [&mut live, &mut raw] {
        host.apply(P0, Action::Pass).unwrap();
    }
    ours.extend(plan.actions);
    ours.push(Action::Pass);
    let opponent = live.search_position(P1, next + 1).unwrap();
    for frame in opponent.frames().skip(position.history_len()).take(steps) {
        assert_eq!(frame.actor(), Some(P0));
        assert!(frame.action().is_none());
        assert!(frame.legal_action_space().is_none());
    }
    let mut resumed =
        SearchGame::from_hypothesis(&opponent, Hypothesis::new(decks(), SAMPLE, ours), ROLLOUT)
            .unwrap();
    assert_eq!(resumed.snapshot(), raw.snapshot());
    // The next natural draw is P1's fourth draw (physical slot 12).
    let drawn = |host: &SearchGame| {
        host.game()
            .observe(P1)
            .objects
            .iter()
            .any(|o| o.id == 12 && o.zone == Zone::Hand)
    };
    assert!(!drawn(&resumed));
    for _ in 0..40 {
        let actor = raw.game().actor().unwrap();
        let action = match raw.game().decision_kind().unwrap() {
            DecisionKind::Priority => Action::Pass,
            DecisionKind::Attackers => Action::FinishAttackers,
            DecisionKind::Blockers => Action::FinishBlockers,
            other => panic!("unexpected {other:?} before draw"),
        };
        for host in [&mut live, &mut raw, &mut resumed] {
            host.apply(actor, action.clone()).unwrap();
        }
        if drawn(&raw) {
            break;
        }
    }
    assert!(drawn(&resumed));
    assert_eq!(resumed.snapshot(), raw.snapshot());
    for viewer in [P0, P1] {
        assert_eq!(
            serde_json::to_vec(&resumed.game().observe(viewer)).unwrap(),
            serde_json::to_vec(&live.game().observe(viewer)).unwrap()
        );
    }

    branch.restore(&root).unwrap();
    assert_eq!(
        branch.auto_pay_mana(P0, revision, attempt, &options),
        Err(Error::StaleRevision)
    );
    assert_eq!(branch.snapshot(), root);
}
