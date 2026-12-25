//! Reproducible, policy-independent timings for the player-facing fork API.
//! The script is generated once from a synthetic deal, before starting the host.
//! Both import paths receive the same proposals. Rollouts never steer the host.
use rustmage::{
    Action, Card, Config, DecisionKind, DeckRules, Game, Hypothesis, Outcome, Player, SearchGame,
    SearchReplay, policy,
};
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::hint::black_box;
use std::time::{Duration, Instant};

type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
type Script = (Vec<(Player, Action)>, Outcome);
const WORLD_COUNT: usize = 2;
const WIDTH: usize = 2;

struct Scenario {
    name: &'static str,
    sample: Config,
    host_seed: u64,
    expect_outside: bool,
}

fn outside(spell: &'static str, basic: Card, mountain: bool) -> Result<Scenario> {
    // These independent fixture streams give the same opening hand IDs and
    // library order in a twelve-card deck. Slot 2 is in the starting hand.
    let mut main = vec![basic; 12];
    main[1] =
        Card::from_name(spell).ok_or_else(|| format!("missing fork fixture spell {spell}"))?;
    if mountain {
        main[2] = Card::Mountain;
    }
    Ok(Scenario {
        name: spell,
        sample: Config {
            decks: [main, vec![Card::Forest; 12]],
            seed: 231_424,
            starting_player: Player::P0,
            deck_rules: DeckRules::Freeform,
        },
        host_seed: 66_080,
        expect_outside: true,
    })
}

fn script(scenario: &Scenario) -> Result<Script> {
    let mut baseline = Game::new(scenario.sample.clone())?;
    let mut actions = Vec::new();
    while let Some(actor) = baseline.actor() {
        if actions.len() >= 4096 {
            return Err("fixture failed to terminate".into());
        }
        let view = baseline.try_observe(actor)?;
        let menu = &view.actions;
        let index = menu
            .iter()
            .position(|a| matches!(a, Action::PlayLand { card: 2 }) && scenario.expect_outside)
            .unwrap_or_else(|| policy::smoke_index_from_observation(&view, menu));
        let action = menu
            .get(index)
            .ok_or("no legal action for fork fixture")?
            .clone();
        if action == Action::Concede {
            return Err("fork fixture ran out of non-concession actions".into());
        }
        baseline.apply(actor, action.clone())?;
        actions.push((actor, action));
    }
    Ok((
        actions,
        baseline
            .outcome()
            .ok_or("fork fixture ended without an outcome")?,
    ))
}

#[derive(Default)]
struct Times {
    trusted_clone: Vec<Duration>,
    trusted_dispatch: Vec<Duration>,
    projection: Vec<Duration>,
    completion: Vec<Duration>,
    cold: Vec<Duration>,
    update: Vec<Duration>,
    fork: Vec<Duration>,
    dispatch: Vec<Duration>,
    search: Vec<Duration>,
    simulations: usize,
    forced: usize,
    max_state_bytes: usize,
    max_view_bytes: usize,
    by_kind: BTreeMap<DecisionKind, usize>,
    seats: [usize; 2],
    after_outside: usize,
}

fn latency(data: &mut [Duration]) -> Value {
    if data.is_empty() {
        return json!({"p50_us": null, "p95_us": null});
    }
    data.sort_unstable();
    let us =
        |percentile: usize| data[(data.len() * percentile).div_ceil(100) - 1].as_secs_f64() * 1e6;
    json!({"p50_us":us(50),"p95_us":us(95)})
}

impl Times {
    fn report(&mut self, name: &str, runs: usize, outcome: Outcome) {
        let elapsed: Duration = self.search.iter().sum();
        println!(
            "{}",
            json!({
                "scenario":name,"runs":runs,"outcome":outcome,"decisions":self.projection.len(),
                "actors":self.seats,"forced":self.forced,"kinds":self.by_kind,
                "decisions_after_outside":self.after_outside,
                "max_state_bytes":self.max_state_bytes,"max_recorded_view_bytes":self.max_view_bytes,
                "trusted_clone":latency(&mut self.trusted_clone),
                "trusted_dispatch":latency(&mut self.trusted_dispatch),
                "projection":latency(&mut self.projection),"fixture_completion":latency(&mut self.completion),
                "cold_import":latency(&mut self.cold),"replay_update":latency(&mut self.update),
                "fork":latency(&mut self.fork),"dispatch":latency(&mut self.dispatch),
                "search":latency(&mut self.search),"search_seconds":elapsed.as_secs_f64(),
                "simulations":self.simulations,"simulations_per_second":self.simulations as f64/elapsed.as_secs_f64(),
            })
        );
    }
}

// One candidate and one natural reply. Read only the deciding seat's view
// when selecting moves, then return a score from the root seat's perspective.
fn rollout(world: &SearchGame, actor: Player, action: &Action) -> Result<i128> {
    let mut branch = world.clone().into_game();
    branch.apply(actor, action.clone())?;
    if let Some(reply) = branch.actor() {
        let view = branch.try_observe(reply)?;
        let i = policy::smoke_index_from_observation(&view, &view.actions);
        let action = view.actions.get(i).ok_or("no legal rollout reply")?;
        branch.apply(reply, action.clone())?;
    }
    let players = branch.try_observe(actor)?.players;
    Ok(players[actor.index()].life - players[actor.other().index()].life)
}

fn measure(scenario: &Scenario, runs: usize, details: bool) -> Result<()> {
    let (steps, outcome) = script(scenario)?;
    let mut times = Times::default();
    for run in 0..runs {
        let config = Config {
            seed: scenario.host_seed,
            ..scenario.sample.clone()
        };
        let mut exact = Game::new(config.clone())?;
        let mut host = SearchGame::new(config)?;
        let mut history: [Vec<Action>; 2] = Default::default();
        let mut cursors: [Option<(SearchReplay, usize)>; 2] = Default::default();
        let mut outside = false;
        for (actor, action) in &steps {
            let actor = *actor;
            let seat = actor.index();
            let rev = host.game().revision();
            let kind = host
                .game()
                .decision_kind()
                .ok_or_else(|| format!("missing host decision at revision {rev}"))?;
            // Baseline for a trusted caller with both hands and future chance.
            // This game and its copies never enter the hypothesis or rollouts.
            assert_eq!(exact.revision(), rev);
            assert_eq!(exact.decision_kind(), Some(kind));
            if kind == DecisionKind::OutsideGameChoice {
                assert_eq!(*action, Action::DeclineOutsideCards);
            }
            let trusted = Instant::now();
            let mut next = exact.clone();
            let cloned = trusted.elapsed();
            next.apply(actor, action.clone())?;
            let played = trusted.elapsed() - cloned;
            exact = next;

            let start = Instant::now();
            let root = host.search_position(actor, rev)?;
            let projected = start.elapsed();
            let moves = &history[actor.other().index()];
            let proposal = Hypothesis::new(
                scenario.sample.decks.clone(),
                scenario.sample.seed,
                moves.clone(),
            );
            let prepared = start.elapsed();

            let seed = 1_000_000 * run as u64 + rev * WORLD_COUNT as u64;
            let cold = SearchGame::from_hypothesis(&root, proposal, seed)?;
            let imported = start.elapsed();

            let slot = &mut cursors[seat];
            let replay = if let Some((cursor, used)) = slot {
                cursor.advance(&root, moves[*used..].to_vec())?;
                *used = moves.len();
                cursor
            } else {
                let first = Hypothesis::new(
                    scenario.sample.decks.clone(),
                    scenario.sample.seed,
                    moves.clone(),
                );
                &mut slot
                    .insert((SearchReplay::new(&root, first)?, moves.len()))
                    .0
            };
            let updated = start.elapsed();
            let warm = replay.fork(seed)?;
            let forked = start.elapsed();

            // Verification and the comparison import are outside the search clock.
            assert!(
                warm.snapshot() == cold.snapshot(),
                "different imports at {kind:?} {rev}"
            );
            assert_eq!(warm.search_position(actor, rev)?, root);
            times.max_state_bytes = times.max_state_bytes.max(warm.game().state_bytes());
            times.max_view_bytes = times.max_view_bytes.max(warm.recorded_view_bytes());
            let scoring = Instant::now();
            let view = warm.game().try_observe(actor)?;
            let candidates: Vec<_> = view
                .actions
                .iter()
                .filter(|a| **a != Action::Concede)
                .take(WIDTH)
                .collect();
            let mut scores = [0i128; WIDTH];
            for j in 0..WORLD_COUNT {
                let next;
                let simulation = if j == 0 {
                    &warm
                } else {
                    next = replay.fork(seed + j as u64)?;
                    &next
                };
                for (i, a) in candidates.iter().enumerate() {
                    scores[i] += rollout(simulation, actor, a)?;
                }
            }
            let best = candidates
                .iter()
                .zip(scores)
                .max_by_key(|(_, score)| *score)
                .ok_or_else(|| format!("no fork candidate for {kind:?} at revision {rev}"))?;
            black_box(*best.0);
            // The cached path prepares only its suffix. Charge the full
            // proposal above to the separate cold comparison.
            let search = projected + (forked - imported) + scoring.elapsed();
            let dispatch = Instant::now();
            host.apply_at(&root, action.clone())?;
            let dispatched = dispatch.elapsed();

            history[seat].push(action.clone());
            times.seats[seat] += 1;
            times.simulations += WORLD_COUNT * candidates.len();
            times.forced += usize::from(candidates.len() == 1);
            *times.by_kind.entry(kind).or_default() += 1;
            times.after_outside += usize::from(outside);
            outside |= kind == DecisionKind::OutsideGameChoice;
            times.trusted_clone.push(cloned);
            times.trusted_dispatch.push(played);
            times.projection.push(projected);
            times.completion.push(prepared - projected);
            times.cold.push(imported - prepared);
            times.update.push(updated - imported);
            times.fork.push(forked - updated);
            times.dispatch.push(dispatched);
            times.search.push(search);
            if details {
                println!(
                    "{}",
                    json!({
                        "scenario":scenario.name,"run":run,"revision":rev,"kind":kind,"actor":actor,
                        "trusted_clone_ns":cloned.as_nanos(),"trusted_dispatch_ns":played.as_nanos(),
                        "projection_ns":projected.as_nanos(),"completion_ns":(prepared-projected).as_nanos(),
                        "cold_ns":(imported-prepared).as_nanos(),"advance_ns":(updated-imported).as_nanos(),
                        "fork_ns":(forked-updated).as_nanos(),"dispatch_ns":dispatched.as_nanos(),
                        "search_ns":search.as_nanos(),"simulations":WORLD_COUNT*candidates.len(),
                    })
                );
            }
        }
        assert_eq!(exact.outcome(), Some(outcome));
        assert_eq!(host.game().outcome(), exact.outcome());
        assert_eq!(outside, scenario.expect_outside);
    }
    assert_eq!(times.search.len(), steps.len() * runs);
    assert!(times.seats.into_iter().all(|n| n > 0));
    if scenario.expect_outside {
        assert!(times.after_outside >= runs);
    }
    times.report(scenario.name, runs, outcome);
    Ok(())
}

pub fn run(runs: usize, details: bool) -> Result<()> {
    if runs == 0 {
        return Err("expected at least one repetition".into());
    }
    // Use the existing full Standard smoke deal as a known synthetic history
    // for the long comparison, and separate matched deals for the two spells.
    let standard = Scenario {
        name: "Standard smoke",
        sample: Config {
            decks: super::standard::decks()?,
            seed: 0,
            starting_player: Player::P0,
            deck_rules: DeckRules::Standard,
        },
        host_seed: 0,
        expect_outside: false,
    };
    for scenario in [
        outside("Extrapolate the Impossible", Card::Swamp, false)?,
        outside("North Wind Avatar", Card::Island, true)?,
        standard,
    ] {
        measure(&scenario, runs, details)?;
    }
    Ok(())
}
