//! Frozen TMT-only natural games. Inclusion, committed casts and executed rules are separate evidence.
//! The optimized workload uses the same policy/decks/seeds without privacy, branch or replay checks.
use rustmage::{
    Action, Card, Config, DeckRules, Error, Game, Outcome, OutsideGameConfig, OutsideGameMode,
    Player, Zone,
};
use std::collections::BTreeSet;
#[path = "../tests/support/tmt_evidence.rs"]
mod tmt_evidence;
use std::time::Instant;
use tmt_evidence::{Evidence, check_privacy, private_choice};

const POOL_SEEDS: &[u64] = &[0, 7];
const THEME_SEEDS: &[u64] = &[0, 7, 19, 31];
#[path = "support/acceptance.rs"]
mod acceptance;
#[path = "support/theme_decks.rs"]
mod theme_decks;
use acceptance::Result;

fn members() -> Result<BTreeSet<Card>> {
    acceptance::members(include_str!("../data/sets/tmt.json"), 195)
}

type Workload = (&'static str, Vec<Vec<Card>>, &'static [u64]);
fn workloads(members: &BTreeSet<Card>) -> Result<Vec<Workload>> {
    let pool = theme_decks::pool_decks(members)?;
    let themes = theme_decks::theme_decks(members, include_str!("../tests/data/tmt_themes.json"))?;
    for deck in pool.iter().chain(&themes) {
        assert_eq!(deck.len(), 60);
        assert!(deck.iter().all(|card| members.contains(card)));
    }
    Ok(vec![
        ("entire pool", pool, POOL_SEEDS),
        ("mechanic themes", themes, THEME_SEEDS),
    ])
}
fn sideboards(members: &BTreeSet<Card>, deck: &[Card]) -> Vec<Card> {
    // Real private tournament pools; no fifth copy of any main-deck card.
    members
        .iter()
        .copied()
        .filter(|c| c.is_creature() && c.info().legendary && !deck.contains(c))
        .take(15)
        .collect()
}
fn semantic_observation(game: &Game, viewer: Player) -> serde_json::Result<Vec<u8>> {
    let mut view = game.observe(viewer);
    view.revision = 0;
    serde_json::to_vec(&view)
}
fn run_workloads(verify: bool) -> Result<Evidence> {
    let members = members()?;
    let workloads = workloads(&members)?;
    let trace_steps = verify && std::env::var_os("RUSTMAGE_TMT_TRACE").is_some();
    let start = Instant::now();
    let mut evidence = Evidence::default();
    for (scope, decks, seeds) in &workloads {
        for pair in 0..decks.len() {
            for &seed in *seeds {
                for starting_player in [Player::P0, Player::P1] {
                    let config = || Config {
                        decks: [decks[pair].clone(), decks[(pair + 1) % decks.len()].clone()],
                        seed,
                        starting_player,
                        deck_rules: DeckRules::Standard,
                    };
                    if verify {
                        eprintln!(
                            "TMT_GAME start scope={scope} pair={pair} seed={seed} starter={starting_player:?}"
                        );
                    }
                    let game_start = Instant::now();
                    let outside = || OutsideGameConfig {
                        mode: OutsideGameMode::ConstructedSideboard,
                        pools: [
                            sideboards(&members, &decks[pair]),
                            sideboards(&members, &decks[(pair + 1) % decks.len()]),
                        ],
                    };
                    let mut game = Game::new_with_outside(config(), outside())?;
                    let mut journal = Vec::new();
                    let mut decisions = 0usize;
                    let mut last_counts = (0usize, 0usize, 0usize);
                    while game.outcome().is_none() {
                        assert!(
                            decisions < 25000,
                            "TMT stalled scope={scope} pair={pair} seed={seed} starter={starting_player:?}"
                        );
                        if verify && decisions.is_multiple_of(128) {
                            eprintln!(
                                "TMT_PROGRESS scope={scope} pair={pair} seed={seed} starter={starting_player:?} decision={decisions} seconds={:.3} visible_objects={} battlefield={} stack={}",
                                game_start.elapsed().as_secs_f64(),
                                last_counts.0,
                                last_counts.1,
                                last_counts.2
                            );
                        }
                        let trace = |stage: &str| {
                            if trace_steps {
                                eprintln!(
                                    "TMT_TRACE scope={scope} pair={pair} seed={seed} starter={starting_player:?} decision={decisions} stage={stage}"
                                );
                            }
                        };
                        let decision_start = verify.then(Instant::now);
                        let actor = game.actor().ok_or("missing actor in ongoing game")?;
                        trace("observe_before");
                        let before_view = game.observe(actor);
                        // Actor observations already enumerate the exact legal
                        // actions. Repeating that same immutable query adds no
                        // independent legality oracle.
                        let actions = &before_view.actions;
                        trace("policy");
                        let index =
                            rustmage::policy::smoke_index_from_observation(&before_view, actions);
                        let action = actions
                            .get(index)
                            .ok_or("no legal action for smoke policy")?
                            .clone();
                        assert!(
                            !matches!(action, Action::Concede),
                            "policy dead end scope={scope} pair={pair} seed={seed} starter={starting_player:?} decision={decisions} view={:?}",
                            game.observe(actor)
                        );
                        if trace_steps {
                            eprintln!(
                                "TMT_ACTION decision={decisions} actor={actor:?} action={action:?}"
                            );
                        }
                        if verify {
                            let private = private_choice(&before_view);
                            let other_view = game.observe(actor.other());
                            check_privacy(&before_view, actor);
                            check_privacy(&other_view, actor);
                            if private {
                                evidence.private += 1;
                            }
                            if decisions.is_multiple_of(64) || private {
                                trace("branch_snapshot");
                                let snapshot = game.snapshot();
                                let revision = game.revision();
                                assert_eq!(
                                    game.apply(actor.other(), action.clone()),
                                    Err(Error::WrongActor)
                                );
                                assert_eq!(game.snapshot(), snapshot);
                                let invalid = Action::ChooseMode { mode: u16::MAX };
                                assert!(!actions.contains(&invalid));
                                assert_eq!(game.apply(actor, invalid), Err(Error::IllegalAction));
                                assert_eq!(game.snapshot(), snapshot);
                                assert_eq!(game.revision(), revision);
                                let mut child = {
                                    let parent = game.clone();
                                    parent.clone()
                                };
                                trace("branch_apply_index");
                                child.apply_index(actor, revision, index)?;
                                trace("branch_apply_raw");
                                game.apply(actor, action.clone())?;
                                assert_eq!(child.snapshot(), game.snapshot());
                                for viewer in [Player::P0, Player::P1] {
                                    assert_eq!(
                                        serde_json::to_vec(&child.observe(viewer))?,
                                        serde_json::to_vec(&game.observe(viewer))?
                                    );
                                }
                                let after = game.snapshot();
                                trace("restore");
                                game.restore(&snapshot)?;
                                assert_eq!(
                                    game.apply_index(actor, revision, index),
                                    Err(Error::StaleRevision)
                                );
                                game.apply(actor, action.clone())?;
                                assert_eq!(game.snapshot(), after);
                                evidence.branches += 1;
                            } else {
                                trace("apply_raw");
                                game.apply(actor, action.clone())?;
                            }
                            trace("observe_transition");
                            let after_view = game.observe(actor);
                            last_counts = (
                                after_view.objects.len(),
                                after_view
                                    .objects
                                    .iter()
                                    .filter(|o| o.zone == Zone::Battlefield)
                                    .count(),
                                after_view.stack.len(),
                            );
                            evidence.transition(&before_view, &after_view, &action);
                            if let Some(decision_start) = decision_start
                                && decision_start.elapsed().as_secs() >= 1
                            {
                                eprintln!(
                                    "TMT_SLOW scope={scope} pair={pair} seed={seed} starter={starting_player:?} decision={decisions} seconds={:.3} action={action:?}",
                                    decision_start.elapsed().as_secs_f64()
                                );
                            }
                            journal.push((actor, action));
                        } else {
                            game.apply(actor, action)?;
                        }
                        decisions += 1;
                    }
                    if verify {
                        eprintln!(
                            "TMT_REPLAY start scope={scope} pair={pair} seed={seed} starter={starting_player:?} decisions={decisions}"
                        );
                        let mut replay = Game::new_with_outside(config(), outside())?;
                        for (replayed, (actor, action)) in journal.into_iter().enumerate() {
                            if trace_steps {
                                eprintln!(
                                    "TMT_REPLAY_ACTION decision={replayed} actor={actor:?} action={action:?}"
                                );
                            }
                            replay.apply(actor, action)?;
                            evidence.replayed += 1;
                        }
                        assert_eq!(replay.snapshot(), game.snapshot());
                        for viewer in [Player::P0, Player::P1] {
                            assert_eq!(
                                semantic_observation(&replay, viewer)?,
                                semantic_observation(&game, viewer)?
                            );
                        }
                    }
                    match game.outcome().ok_or("missing game outcome")? {
                        Outcome::Winner(Player::P0) => evidence.wins[0] += 1,
                        Outcome::Winner(Player::P1) => evidence.wins[1] += 1,
                        Outcome::Draw => evidence.draws += 1,
                    }
                    evidence.drawn_to_empty += usize::from(
                        game.observe(Player::P0)
                            .players
                            .iter()
                            .any(|p| p.library_count == 0),
                    );
                    if verify {
                        eprintln!(
                            "TMT_GAME end scope={scope} pair={pair} seed={seed} starter={starting_player:?} decisions={decisions} seconds={:.3}",
                            game_start.elapsed().as_secs_f64()
                        );
                    }
                    evidence.games += 1;
                    evidence.decisions += decisions;
                }
            }
        }
    }
    let elapsed = start.elapsed().as_secs_f64();
    let result = serde_json::json!({
        "mode": if verify { "verified natural games" } else { "optimized policy simulation" },
        "physical_members": members.len(),
        "supported_members": members.iter().filter(|c| c.is_supported()).count(),
        "workloads": workloads.iter().map(|(scope, decks, seeds)| serde_json::json!({
            "scope": scope, "decks": decks.len(), "seeds": seeds, "starters": ["P0", "P1"]
        })).collect::<Vec<_>>(),
        "games": evidence.games,
        "decisions": evidence.decisions,
        "owned_branches": evidence.branches,
        "private_decisions": evidence.private,
        "replayed_actions": evidence.replayed,
        "combat_observations": evidence.combat,
        "wins": evidence.wins,
        "draws": evidence.draws,
        "end_states_with_empty_library": evidence.drawn_to_empty,
        "seconds": elapsed,
        "decisions_per_second": evidence.decisions as f64 / elapsed,
        "games_per_second": evidence.games as f64 / elapsed,
        "decision_definition": "one accepted policy-selected action",
        "timing_scope": if verify {
            "game initialization, legal actions, smoke policy, apply, rules evidence, privacy, owned branches, restore and complete journal replay; excludes compilation and workload construction"
        } else {
            "game initialization, legal actions, smoke policy, apply and terminal checks; excludes compilation, workload construction, rules evidence, privacy/branch/restore checks and replay"
        },
        "cast_card_names": evidence.casts,
        "triggered_card_names": evidence.triggers,
        "executed": evidence.executed
    });
    println!("TMT_ACCEPTANCE {result}");
    Ok(evidence)
}
fn tmt_entire_pool_and_theme_acceptance() -> Result<()> {
    let e = run_workloads(true)?;
    assert!(
        e.games > 100 && e.decisions > 10000 && e.branches > 100 && e.private > 0 && e.combat > 0
    );
    assert_eq!(e.replayed, e.decisions);
    assert_eq!(
        e.games, 172,
        "declared pool/theme decks, seeds and both starters must all run"
    );
    for mechanic in [
        "sneak casts committed",
        "class levels gained",
        "disappear counter abilities resolved",
        "alliance damage abilities resolved",
        "tokens entered",
        "plus counters placed",
        "triggered ability packets consumed",
        "activated ability packets consumed",
    ] {
        assert!(
            e.executed.get(mechanic).is_some_and(|&n| n > 0),
            "mechanic not executed: {mechanic}"
        );
    }
    Ok(())
}
#[allow(
    clippy::assertions_on_constants,
    reason = "reject debug measurement at runtime"
)]
fn tmt_optimized_throughput() -> Result<()> {
    assert!(!cfg!(debug_assertions), "use an optimized profile");
    let e = run_workloads(false)?;
    assert!(e.games > 100 && e.decisions > 10000);
    Ok(())
}

fn main() -> Result<()> {
    match std::env::args().nth(1).as_deref() {
        Some("verify") => tmt_entire_pool_and_theme_acceptance(),
        Some("benchmark") => tmt_optimized_throughput(),
        _ => Err("use verify or benchmark".into()),
    }
}
