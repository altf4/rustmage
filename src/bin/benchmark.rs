#[path = "support/decision_forks.rs"]
mod decision_forks;
#[path = "support/standard.rs"]
mod standard;

use rustmage::{
    AutoTapOptions, AutoTapStatus, Card, Config, DecisionKind, DeckRules, Game, Player,
};
use std::hint::black_box;
use std::time::Instant;

// Optional second argument loads the exact mainboards and checks every sideboard
// card too. The existing native smoke policy supplies all gameplay decisions.
fn named_decks(path: &str) -> Vec<(String, Vec<Card>)> {
    let data: serde_json::Value =
        serde_json::from_str(&std::fs::read_to_string(path).expect("decklist archive"))
            .expect("decklist JSON");
    data["decks"]
        .as_object()
        .expect("named decks")
        .iter()
        .map(|(name, list)| {
            let mut mainboard = Vec::new();
            for side in ["mainboard", "sideboard"] {
                let mut count = 0usize;
                for row in list[side].as_array().expect("deckboard") {
                    let name = row["name"].as_str().expect("card name");
                    let card = Card::from_name(name)
                        .unwrap_or_else(|| panic!("unknown pool card: {name}"));
                    assert!(card.is_supported(), "gated pool card: {name}");
                    let quantity = usize::try_from(row["quantity"].as_u64().expect("quantity"))
                        .expect("quantity range");
                    count += quantity;
                    if side == "mainboard" {
                        mainboard.extend(std::iter::repeat_n(card, quantity));
                    }
                }
                assert_eq!(count, if side == "mainboard" { 60 } else { 15 });
            }
            (name.clone(), mainboard)
        })
        .collect()
}

#[derive(Default)]
struct AutoTapMetrics {
    latency_ns: Vec<u64>,
    completed: u64,
    paid: u64,
    needs_decision: u64,
    insufficient: u64,
    primitives: u64,
    fallback_steps: u64,
}

impl AutoTapMetrics {
    fn pay(
        &mut self,
        game: &mut Game,
        actor: Player,
        attempt_id: u64,
        verify: bool,
        remaining: usize,
    ) -> u64 {
        let revision = game.revision();
        let options = AutoTapOptions::default();
        let branch = verify.then(|| game.clone());
        let start = Instant::now();
        let result = game
            .auto_pay_mana_with_limit(actor, revision, attempt_id, &options, remaining)
            .unwrap();
        self.latency_ns
            .push(u64::try_from(start.elapsed().as_nanos()).expect("request duration"));
        match result.status {
            AutoTapStatus::Completed => self.completed += 1,
            AutoTapStatus::Paid => self.paid += 1,
            AutoTapStatus::NeedsDecision => self.needs_decision += 1,
            AutoTapStatus::InsufficientSupportedMana => self.insufficient += 1,
        }
        let count = result.actions.len() as u64;
        assert_eq!(
            game.revision() - revision,
            count,
            "auto-tap primitive trace length"
        );
        assert_eq!(
            matches!(
                result.status,
                AutoTapStatus::Completed | AutoTapStatus::Paid
            ),
            count != 0
        );
        if let Some(mut replay) = branch {
            for action in &result.actions {
                replay.apply(actor, action.clone()).unwrap();
            }
            assert!(
                replay.snapshot() == game.snapshot(),
                "assisted payment replay diverged"
            );
        }
        self.primitives += count;
        count
    }

    fn report(mut self, decisions: u64) -> serde_json::Value {
        self.latency_ns.sort_unstable();
        let requests = self.latency_ns.len();
        let percentile = |p: usize| {
            let rank = ((requests as u128 * p as u128).div_ceil(100)) as usize;
            rank.checked_sub(1).map(|index| self.latency_ns[index])
        };
        let manual = decisions - self.primitives;
        serde_json::json!({
            "protocol": "exact_payment_v1",
            "requests": requests,
            "completed": self.completed,
            "paid": self.paid,
            "declined": self.needs_decision + self.insufficient,
            "needs_decision": self.needs_decision,
            "insufficient_supported_mana": self.insufficient,
            "assisted_primitive_actions": self.primitives,
            "manual_primitive_actions": manual,
            "unassisted_pay_costs_steps": self.fallback_steps,
            "caller_decisions": manual + requests as u64,
            "auto_pay_p50_ns": percentile(50),
            "auto_pay_p99_ns": percentile(99),
        })
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut args: Vec<_> = std::env::args().skip(1).collect();
    let auto_tap = args.iter().any(|a| a == "--auto-tap");
    args.retain(|a| a != "--auto-tap");
    let mut args = args.into_iter();
    let first = args.next();
    if auto_tap
        && matches!(
            first.as_deref(),
            Some("--decision-forks" | "--standard-smoke")
        )
    {
        return Err("--auto-tap is available for ordinary fixed-deal games only".into());
    }
    if first.as_deref() == Some("--decision-forks") {
        let runs = args.next().as_deref().unwrap_or("1").parse()?;
        let details = match args.next().as_deref() {
            None => false,
            Some("--details") if args.next().is_none() => true,
            _ => return Err("expected --decision-forks [runs [--details]]".into()),
        };
        return decision_forks::run(runs, details);
    }
    if first.as_deref() == Some("--standard-smoke") {
        let games = args.next().as_deref().unwrap_or("1").parse()?;
        return standard::run(games);
    }
    let games: usize = first
        .unwrap_or_else(|| "1000".into())
        .parse()
        .expect("game count");
    assert!(games > 0);
    let deck: Vec<_> = [
        vec![Card::Mountain; 24],
        vec![Card::LightningBolt; 20],
        vec![Card::GoblinPiker; 12],
        vec![Card::HillGiant; 4],
    ]
    .concat();
    let mut rest: Vec<_> = args.collect();
    let verify = rest.last().is_some_and(|arg| arg == "verify");
    if verify {
        rest.pop();
    }
    let archive = rest.pop();
    if !rest.is_empty() {
        return Err("expected [games [archive]] [verify] [--auto-tap]".into());
    }
    let named = archive
        .as_deref()
        .map(named_decks)
        .unwrap_or_else(|| vec![("native-smoke".into(), deck)]);
    assert!(!named.is_empty());
    let deck_rules = if archive.is_some() {
        DeckRules::Standard
    } else {
        DeckRules::Freeform
    };
    let start_game = |index: usize, seed| {
        let (left, first) = &named[index % named.len()];
        let (right, second) = &named[(index + 1) % named.len()];
        Game::new(Config {
            decks: [first.clone(), second.clone()],
            seed,
            starting_player: Player::P0,
            deck_rules,
        })
        .map_err(|error| format!("Cannot start {left} vs {right} at seed {seed}. {error}"))
    };
    let root = start_game(0, 42)?;
    let saved = root.snapshot();
    let clone_iterations = 100_000;
    let start = Instant::now();
    for _ in 0..clone_iterations {
        black_box(black_box(&root).clone());
    }
    let clone_ns = start.elapsed().as_nanos() as f64 / clone_iterations as f64;
    let mut branch = root.clone();
    let start = Instant::now();
    for _ in 0..clone_iterations {
        branch.restore(black_box(&saved)).unwrap();
        black_box(&branch);
    }
    let restore_ns = start.elapsed().as_nanos() as f64 / clone_iterations as f64;
    let mut actions = Vec::new();
    let mut decisions = 0u64;
    let mut max_game = 0;
    let mut metrics = AutoTapMetrics::default();
    let start = Instant::now();
    for seed in 0..games {
        let mut game = start_game(seed, seed as u64)?;
        let mut count = 0;
        while game.outcome().is_none() {
            let actor = game.actor().unwrap();
            if auto_tap
                && game.decision_kind() == Some(DecisionKind::PayCosts)
                && let Some(attempt) = game.attempt_view(actor)
                && attempt.locked_cost.is_some()
            {
                let steps = metrics.pay(
                    &mut game,
                    actor,
                    attempt.attempt_id,
                    verify,
                    (99_999 - count) as usize,
                );
                if steps > 0 {
                    count += steps;
                    continue;
                }
                metrics.fallback_steps += 1;
            }
            game.legal_actions_into(&mut actions);
            let index = rustmage::policy::smoke_index(&game, &actions);
            let revision = game.revision();
            let action = actions[index].clone();
            let owned = verify.then(|| {
                let snapshot = game.snapshot();
                let branch = {
                    let parent = game.clone();
                    parent.clone()
                };
                (snapshot, branch)
            });
            game.apply(actor, action.clone()).unwrap_or_else(|error| {
                panic!("seed {seed}, decision {count}, {action:?}: {error:?}")
            });
            if let Some((snapshot, mut branch)) = owned {
                branch.apply_index(actor, revision, index).unwrap();
                assert!(
                    branch.snapshot() == game.snapshot(),
                    "indexed branch diverged at seed {seed}, decision {count}"
                );
                branch.restore(&snapshot).unwrap();
                branch.apply(actor, action).unwrap();
                assert!(
                    branch.snapshot() == game.snapshot(),
                    "restored branch diverged at seed {seed}, decision {count}"
                );
            }
            count += 1;
            assert!(count < 100_000, "benchmark did not terminate naturally");
        }
        max_game = max_game.max(count);
        decisions += count;
        black_box(game.outcome());
    }
    let elapsed = start.elapsed().as_secs_f64();
    let mut report = serde_json::json!({
            "games": games, "decisions": decisions, "seconds": elapsed,
            "decklist_archive": archive.as_deref(),
            "owned_raw_index_restore_checks": verify,
            "deck_names": named.iter().map(|(name, _)| name).collect::<Vec<_>>(),
            "deck_rules": if archive.is_some() { "Standard" } else { "Freeform" },
            "games_per_second": games as f64 / elapsed,
            "decisions_per_second": decisions as f64 / elapsed,
            "max_decisions_per_game": max_game,
            "initial_state_bytes_excluding_capacity_and_allocator": root.state_bytes(),
            "clone_ns": clone_ns, "restore_ns": restore_ns,
        "note": "native smoke policy and observation construction included; optional named decks rotate adjacent matchups through both seats; setup and gameplay timed, archive loading excluded; no model, tensor encoding, or per-decision JSON; verify mode also times owned raw/index branch and restore checks; sampled gameplay is not complete card-interaction coverage or XMage parity"
    });
    if auto_tap {
        report["auto_tap"] = metrics.report(decisions);
    }
    println!("{report}");
    Ok(())
}
