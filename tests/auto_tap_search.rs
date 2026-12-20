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

fn setup() -> (SearchGame, [Vec<Action>; 2]) {
    let mut live = SearchGame::new(Config {
        decks: decks(),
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
        let action = match game.decision_kind().unwrap() {
            DecisionKind::Mulligan => Action::Keep,
            DecisionKind::Attackers => Action::FinishAttackers,
            DecisionKind::Blockers => Action::FinishBlockers,
            DecisionKind::OpeningHand => Action::FinishOpeningHand,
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
        };
        history[actor.index()].push(action.clone());
        if matches!(action, Action::AnnounceCast { .. }) {
            // Restore changes the host revision, independent of evidence length.
            // A reconstructed payer must still observe the same attempt ID.
            live.restore(&live.snapshot()).unwrap();
        }
        live.apply(actor, action).unwrap();
        if live.game().decision_kind() == Some(DecisionKind::PayCosts) {
            return (live, history);
        }
    }
    panic!("did not reach the payment")
}

#[test]
fn atomic_payment_preserves_both_histories_and_future_draws() {
    let (mut live, [mut ours, theirs]) = setup();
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
