//! The shared deterministic play, privacy, replay, and deck checks for set workloads.
use rustmage::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Instant;

const MAX_DECISIONS: usize = 4096;

#[derive(Deserialize)]
struct DeckCard {
    name: String,
    oracle_id: String,
    count: usize,
}

#[derive(Deserialize)]
struct Deck {
    id: String,
    name: String,
    cards: Vec<DeckCard>,
    /// Require the exact intended list length, including oversized decks.
    #[serde(default)]
    size: Option<usize>,
    #[serde(default)]
    sideboard: Vec<DeckCard>,
}

#[derive(Deserialize)]
pub(super) struct Run {
    pub(super) seed: u64,
    pub(super) starting_player: usize,
    #[serde(default)]
    pub(super) swap_decks: bool,
}

#[derive(Deserialize)]
pub(super) struct Pairing {
    pub(super) p0: String,
    pub(super) p1: String,
    pub(super) runs: Vec<Run>,
}

#[derive(Deserialize)]
pub(super) struct Workload {
    decks: Vec<Deck>,
    pub(super) pairings: Vec<Pairing>,
    #[serde(default)]
    companions: bool,
}

pub(super) fn members(manifest: &str, expected: usize) -> BTreeMap<String, String> {
    let manifest: Value = serde_json::from_str(manifest).unwrap();
    let members: BTreeMap<_, _> = manifest["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["name"].as_str().unwrap().to_owned(),
                row["oracle_id"].as_str().unwrap().to_owned(),
            )
        })
        .collect();
    assert_eq!(members.len(), expected);
    members
}

struct LoadedDeck<'a> {
    name: &'a str,
    cards: Vec<Card>,
    sideboard: Vec<Card>,
}

fn load_decks<'a>(
    set: &str,
    workload: &'a Workload,
    members: &BTreeMap<String, String>,
) -> BTreeMap<&'a str, LoadedDeck<'a>> {
    let mut colors = 0;
    let load_cards = |rows: &[DeckCard]| {
        let mut seen = BTreeSet::new();
        let mut cards = Vec::new();
        for row in rows {
            let name = row.name.as_str();
            assert_eq!(
                members.get(name),
                Some(&row.oracle_id),
                "outside {set}: {name}"
            );
            let card = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
            assert!(card.is_supported(), "gated {name}");
            assert_eq!(card.info().oracle_id, Some(row.oracle_id.as_str()));
            assert!(
                seen.insert(row.oracle_id.as_str()),
                "duplicate row for {name}"
            );
            assert!(row.count > 0, "zero copies of {name}");
            assert!(
                card.info()
                    .deck_limit
                    .is_none_or(|limit| row.count <= usize::from(limit)),
                "too many copies of {name}"
            );
            cards.extend(std::iter::repeat_n(card, row.count));
        }
        cards
    };
    let decks: BTreeMap<_, _> = workload
        .decks
        .iter()
        .map(|deck| {
            let cards = load_cards(&deck.cards);
            let expected = deck.size.unwrap_or(60);
            assert!(expected >= 60, "undersized deck {}", deck.name);
            assert_eq!(cards.len(), expected, "{}", deck.name);
            colors |= cards.iter().fold(0, |mask, card| mask | card.colors());
            (
                deck.id.as_str(),
                LoadedDeck {
                    name: &deck.name,
                    cards,
                    sideboard: load_cards(&deck.sideboard),
                },
            )
        })
        .collect();
    assert_eq!(colors, 31, "deck list spell colors");
    assert_eq!(decks.len(), workload.decks.len(), "duplicate deck ID");
    decks
}

fn normalized_views(game: &Game) -> Value {
    let views = [Player::P0, Player::P1].map(|viewer| {
        let mut observation = game.observe(viewer);
        observation.revision = 0;
        observation
    });
    serde_json::to_value(views).unwrap()
}

fn private_cast_price(view: &Observation, actor_view: &Observation) -> bool {
    view.resolution_free_casts.as_ref().is_some_and(|offer| {
        offer.alternative_cost.is_some()
            && !(offer.origin == Zone::Library
                && view.last_library_reveal.as_ref().is_some_and(|reveal| {
                    offer.remaining.as_slice() == [reveal.revealed.object]
                        || (reveal.revealed.object == RevealedLibraryCard::FACE_ONLY
                            && offer.player == reveal.player
                            && actor_view
                                .last_library_reveal
                                .as_ref()
                                .is_some_and(|exact| {
                                    exact.player == reveal.player
                                        && exact.source == reveal.source
                                        && exact.sequence == reveal.sequence
                                        && offer.remaining.as_slice() == [exact.revealed.object]
                                })
                            && view
                                .resolving
                                .as_ref()
                                .and_then(SpellView::source_identity)
                                .is_some_and(|(source, _)| source == reveal.source))
                }))
    })
}

// Both zones in this choice are public. The opponent's entire hand
// was revealed before choosing a nonland from it or from the graveyard.
fn revealed_hand_and_graveyard(choice: &HandChoiceView) -> bool {
    matches!(
        choice.kind,
        HandChoiceKind::ExileNonlandFromHandOrGraveyard
            | HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard
    )
}

fn check_hand_choice(view: &Observation, actor: &Observation) -> bool {
    let Some(choice) = actor
        .hand_choice
        .as_ref()
        .filter(|c| revealed_hand_and_graveyard(c))
    else {
        return view.hand_choice.is_none();
    };
    assert_eq!(choice.actor, actor.viewer);
    assert_eq!(choice.victim, Some(view.viewer));
    assert_eq!(choice.required, 1);
    assert!(!choice.optional && choice.selected.is_empty() && choice.inspected_cards.is_none());
    assert_eq!(json!(view.hand_choice), json!(actor.hand_choice));
    for observer in [view, actor] {
        let owned = observer.objects.iter().filter(|o| o.owner == view.viewer);
        let hand = owned.clone().filter(|o| o.zone == Zone::Hand);
        assert_eq!(
            hand.clone().count(),
            observer.players[view.viewer.index()].hand_count
        );
        assert!(
            hand.clone()
                .all(|o| observer.known_hand.contains(&o.reference))
        );
        let eligible = owned.filter(|o| match o.zone {
            Zone::Hand => !o.card.is_land(),
            Zone::Graveyard => {
                !o.card.is_land()
                    || choice.kind == HandChoiceKind::ExileRevealedNonlandOrAnyGraveyardCard
            }
            _ => false,
        });
        assert_eq!(eligible.clone().count(), choice.candidates.len());
        assert!(
            eligible
                .clone()
                .all(|o| choice.candidates.contains(&o.reference))
        );
    }
    true
}

fn has_private_choice(view: &Observation) -> bool {
    view.library_choice.is_some()
        || view
            .library_piles
            .as_ref()
            .is_some_and(|piles| piles.face_down.is_some() || piles.concealed_piles.is_some())
        || view
            .library_cast_look
            .as_ref()
            .is_some_and(|look| !look.public)
        || view.decision == "learn"
        || view.decision == "companion"
        || view.search_choice.is_some()
        || view
            .hand_choice
            .as_ref()
            .is_some_and(|c| !revealed_hand_and_graveyard(c))
        || view.mana_payment.is_some()
        || view
            .effect_choice
            .as_ref()
            .is_some_and(|choice| choice.inspected_cards.is_some())
        || view
            .library_selection
            .as_ref()
            .is_some_and(|choice| !choice.public)
        || private_cast_price(view, view)
}

fn check_privacy(view: &Observation, actor_view: &Observation) {
    assert!(view.actions.is_empty(), "nonactor received legal actions");
    assert!(
        view.library_choice.is_none()
            && view
                .library_cast_look
                .as_ref()
                .is_none_or(|look| look.public)
            && view.search_choice.is_none()
            && check_hand_choice(view, actor_view)
            && view.mana_payment.is_none()
            && view
                .effect_choice
                .as_ref()
                .is_none_or(|choice| choice.inspected_cards.is_none())
            && !private_cast_price(view, actor_view),
        "nonactor saw a private choice during {}",
        view.decision
    );
    if let Some(piles) = &actor_view.library_piles
        && piles.revealed_piles.is_none()
        && piles.concealed_pile_sizes.is_none()
    {
        if piles.choosing {
            // The chooser knows only the face-up cards and the other pile's
            // size. The player who made the partition still knows both piles.
            assert!(piles.remaining.is_empty() && piles.face_down.is_none());
            let split = view.library_piles.as_ref().expect("splitter lost access");
            assert_eq!(
                split.face_down.as_ref().map(Vec::len),
                Some(piles.face_down_count)
            );
            assert_eq!(split.face_up, piles.face_up);
        } else {
            assert!(piles.face_down.is_some());
            assert!(
                view.library_piles.is_none(),
                "incomplete partition was public"
            );
        }
    }
    if let Some(choice) = &view.library_selection
        && !choice.public
    {
        if choice.simultaneous_look {
            assert!(
                choice.other_private_look.is_empty(),
                "nonactor saw both private library looks"
            );
            assert!(
                choice
                    .remaining
                    .iter()
                    .chain(&choice.bottom)
                    .chain(&choice.selected)
                    .all(|object| object.owner == view.viewer && object.zone == Zone::Library)
            );
            assert!(choice.candidates.iter().all(|candidate| {
                choice
                    .remaining
                    .iter()
                    .any(|card| card.reference == *candidate)
            }));
        } else {
            assert!(
                choice.remaining.is_empty()
                    && choice.candidates.is_empty()
                    && choice.bottom.is_empty()
            );
        }
    }
    if let Some(pools) = &view.owned_outside {
        assert!(pools[view.viewer.other().index()].is_none());
    }
    if let Some(choice) = &view.outside_choice
        && choice.owner != view.viewer
    {
        assert!(choice.pool.is_none() && choice.first.is_none());
    }
    assert!(
        view.objects.iter().all(|object| {
            object.zone != Zone::Hand
                || object.owner == view.viewer
                || view.known_hand.contains(&object.reference)
        }),
        "nonactor saw an unknown opposing hand card"
    );
}

// Offline conformance check. Everything here, including both decks and the
// complete action script, is predetermined test data. Never send the journal
// or the host's random stream to a player policy. A separate replay for each
// seat must match independent play after *every* action, even forced moves.
fn verify_recorded_forks(
    setup: &Config,
    outside: Option<&OutsideGameConfig>,
    companions: bool,
    journal: &[(Player, Action)],
    outcome: Option<Outcome>,
) -> [usize; 2] {
    use rustmage_core::engine::search_game::StreamChange;
    let mut host = match outside {
        Some(pool) if companions => SearchGame::new_with_companions(setup.clone(), pool.clone()),
        Some(pool) => SearchGame::new_with_outside(setup.clone(), pool.clone()),
        None => SearchGame::new(setup.clone()),
    }
    .unwrap();
    let mut replays: [Option<SearchReplay>; 2] = [None, None];
    let mut suffixes: [Vec<Action>; 2] = Default::default();
    let mut counts = [0; 2];
    for (i, (actor, action)) in journal.iter().enumerate() {
        let seat = actor.index();
        let root = host
            .search_position(*actor, host.game().revision())
            .unwrap();
        assert_eq!(root.history_len(), i);
        let moves = std::mem::take(&mut suffixes[seat]);
        let replay = match &mut replays[seat] {
            Some(replay) => {
                replay.advance(&root, moves).unwrap();
                replay
            }
            slot @ None => {
                let mut proposal = Hypothesis::new(setup.decks.clone(), setup.seed, moves);
                if let Some(pool) = outside {
                    proposal = proposal.with_outside(pool.clone());
                }
                slot.insert(SearchReplay::new(&root, proposal).unwrap())
            }
        };
        // Match explicit *simulation* chance on two independent continuations.
        let seed = (i as u64).wrapping_add(0xdec1_5100);
        let mut branch = replay.fork(seed).unwrap();
        let mut reference = host.clone().into_game();
        reference.state.change_stream(StreamChange {
            seed,
            final_root: true,
        });
        assert!(
            branch.game().snapshot() == reference.snapshot(),
            "fork before {i} {actor:?}"
        );
        reference.apply(*actor, action.clone()).unwrap();
        branch.apply_at(&root, action.clone()).unwrap();
        assert!(
            branch.game().snapshot() == reference.snapshot(),
            "fork after {i} {actor:?}"
        );
        counts[seat] += 1;
        suffixes[actor.other().index()].push(action.clone());
        host.apply(*actor, action.clone()).unwrap();
    }
    assert_eq!(host.game().outcome(), outcome);
    assert_eq!(counts.iter().sum::<usize>(), journal.len());
    counts
}

fn prove_owned_branch(
    game: &Game,
    before: &Observation,
    index: usize,
    private: bool,
    coverage: &mut Coverage,
) -> Snapshot {
    let action = &before.actions[index];
    let alternative = before
        .actions
        .iter()
        .find(|candidate| *candidate != action && !matches!(candidate, Action::Concede));
    let parent = game.clone();
    let snapshot = parent.snapshot();
    let mut raw = parent.clone();
    let mut sibling = parent.clone();
    drop(parent);
    let actor = before.viewer;
    assert_eq!(
        raw.apply(actor.other(), action.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(raw.snapshot(), snapshot);
    assert_eq!(raw.revision(), before.revision);
    raw.apply(actor, action.clone()).unwrap();
    let successor = raw.snapshot();
    assert_eq!(sibling.snapshot(), snapshot);
    assert_eq!(sibling.revision(), before.revision);

    // A forced choice still has two independent continuations. Repeating it
    // must agree exactly, but cannot establish coverage of divergent siblings.
    sibling
        .apply(actor, alternative.unwrap_or(action).clone())
        .unwrap();
    let distinct = sibling.snapshot() != successor;
    if alternative.is_none() {
        assert!(!distinct, "forced action diverged across siblings");
        coverage.singleton_branches += 1;
    }
    let abandoned = sibling.revision();
    sibling.restore(&snapshot).unwrap();
    let restored = sibling.revision();
    assert!(restored > abandoned);
    assert_eq!(sibling.snapshot(), snapshot);
    for stale in [before.revision, abandoned] {
        assert_eq!(
            sibling.apply_index(actor, stale, index),
            Err(Error::StaleRevision)
        );
        assert_eq!(sibling.revision(), restored);
        assert_eq!(sibling.snapshot(), snapshot);
    }
    sibling.apply_index(actor, restored, index).unwrap();
    assert_eq!(sibling.snapshot(), successor);
    assert_eq!(raw.snapshot(), successor, "sibling changed the raw branch");
    assert_eq!(game.snapshot(), snapshot, "child changed the live game");
    assert_eq!(game.revision(), before.revision);

    // Check exact state at every revision. Also compare serialized views on
    // the first occurrence of each kind and until distinct branches are proven.
    let kind = game.decision_kind().expect("nonterminal decision");
    let visits = coverage.forked_decisions.entry(kind).or_default();
    if *visits == 0 || !coverage.owned_branch || (private && !coverage.private_branch) {
        assert_eq!(normalized_views(&sibling), normalized_views(&raw));
    }
    *visits += 1;
    if distinct && !matches!(action, Action::Pass | Action::Keep) {
        coverage.owned_branch = true;
        coverage.private_branch |= private;
    }
    successor
}

#[derive(Default)]
pub(super) struct Coverage {
    casts: BTreeSet<u64>,
    cast_names: BTreeSet<&'static str>,
    cast_colors: u8,
    private_choices: usize,
    forked_decisions: BTreeMap<DecisionKind, usize>,
    singleton_branches: usize,
    owned_branch: bool,
    private_branch: bool,
    pub(super) events: BTreeMap<&'static str, usize>,
}

impl Coverage {
    fn record_casts(&mut self, after: &Observation) {
        for item in &after.stack {
            if item.kind != StackKind::Spell || item.is_copy || !self.casts.insert(item.id) {
                continue;
            }
            if let Some((_, card)) = item.source_identity() {
                self.cast_names.insert(card.name());
                self.cast_colors |= card.colors();
            }
        }
    }

    pub(super) fn note(&mut self, event: &'static str) {
        *self.events.entry(event).or_default() += 1;
    }
}

pub(super) trait Mechanics: Default {
    fn preferred_action(&self, _before: &Observation, _actions: &[Action]) -> Option<usize> {
        None
    }

    fn record(
        &mut self,
        coverage: &mut Coverage,
        before: &Observation,
        after: &Observation,
        action: &Action,
    );

    fn receipts(&self) -> Option<&[Value]> {
        None
    }
}

fn evidence_directory(set: &str) -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("RUSTMAGE_TDM_EVIDENCE_DIR")?).join(set);
    std::fs::create_dir_all(&path).unwrap();
    Some(path)
}

#[derive(Default)]
pub(super) struct WorkloadCoverage {
    pub(super) games: usize,
    pub(super) cast_colors: u8,
    pub(super) private_branches: usize,
    pub(super) events: BTreeMap<&'static str, usize>,
}

pub(super) fn run_pair<M: Mechanics>(
    set: &str,
    workload: &Workload,
    members: &BTreeMap<String, String>,
    pair_index: usize,
    overall: &mut WorkloadCoverage,
) {
    let decks = load_decks(set, workload, members);
    let pairing = &workload.pairings[pair_index];
    assert_eq!(pairing.runs.len(), 4);
    for seats in pairing.runs.as_chunks::<2>().0 {
        assert_eq!(seats[0].seed, seats[1].seed);
        assert_eq!((seats[0].starting_player, seats[1].starting_player), (0, 1));
    }
    let evidence = evidence_directory(set);
    // Exhaustive branch verification deliberately plays several additional
    // continuations at every decision. Keep timed gameplay workloads comparable.
    let audit_all = std::env::var("RUSTMAGE_VERIFY_ALL_FORKS").is_ok_and(|v| v == "1");
    let tag = set.to_ascii_uppercase();
    for run in &pairing.runs {
        let [left, right] = if run.swap_decks {
            [&pairing.p1, &pairing.p0]
        } else {
            [&pairing.p0, &pairing.p1]
        };
        let left = &decks[left.as_str()];
        let right = &decks[right.as_str()];
        let config = Config {
            decks: [left.cards.clone(), right.cards.clone()],
            seed: run.seed,
            starting_player: [Player::P0, Player::P1][run.starting_player],
            deck_rules: DeckRules::Constructed,
        };
        let outside = (!left.sideboard.is_empty() || !right.sideboard.is_empty()).then(|| {
            OutsideGameConfig {
                mode: OutsideGameMode::ConstructedSideboard,
                pools: [left.sideboard.clone(), right.sideboard.clone()],
            }
        });
        let new_game = || {
            match &outside {
                Some(pool) if workload.companions => {
                    Game::new_with_companions(config.clone(), pool.clone())
                }
                Some(pool) => Game::new_with_outside(config.clone(), pool.clone()),
                None => Game::new(config.clone()),
            }
            .unwrap()
        };
        let evidence_inputs = |journal: &[(Player, Action)]| {
            let mut record = json!({ "config": config, "actions": journal });
            if let Some(pool) = &outside {
                record["outside_game"] = json!(pool);
                if workload.companions {
                    record["companions"] = json!(true);
                }
            }
            record
        };
        let suffix = if run.swap_decks { "-swapped" } else { "" };
        let label = format!("{pair_index}-{}-{}{suffix}", run.seed, run.starting_player);
        let mut game = new_game();
        for viewer in [Player::P0, Player::P1] {
            assert!(
                game.observe(viewer)
                    .objects
                    .iter()
                    .all(|object| { object.owner == viewer || object.zone != Zone::Hand }),
                "{label} opening hand leaked to {viewer:?}"
            );
        }

        let mut coverage = Coverage::default();
        let mut mechanics = M::default();
        let mut journal = Vec::new();
        let mut rejected_attackers = BTreeSet::new();
        let mut last_attacker = None;
        let started = Instant::now();
        let played = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            while game.outcome().is_none() && journal.len() < MAX_DECISIONS {
                let actor = game.actor().unwrap();
                let before = game.observe(actor);
                check_privacy(&game.observe(actor.other()), &before);
                let private = has_private_choice(&before);
                coverage.private_choices += usize::from(private);
                let eligible: Vec<_> = before
                    .actions
                    .iter()
                    .enumerate()
                    .filter(|(_, action)| match action {
                        Action::Attack { card }
                        | Action::AttackPlaneswalker { card, .. }
                        | Action::AttackBattle { card, .. } => !rejected_attackers.contains(card),
                        _ => !matches!(action, Action::Concede),
                    })
                    .collect();
                assert!(!eligible.is_empty(), "{label} has no natural continuation");
                let actions: Vec<_> = eligible
                    .iter()
                    .map(|(_, action)| (*action).clone())
                    .collect();
                let selected = mechanics
                    .preferred_action(&before, &actions)
                    .unwrap_or_else(|| policy::smoke_index_from_observation(&before, &actions));
                let (index, action) = eligible[selected];

                // An attack tax can leave a declaration fundable only after
                // omitting a previously proposed attacker. Avoid retrying it.
                match action {
                    Action::Attack { card }
                    | Action::AttackPlaneswalker { card, .. }
                    | Action::AttackBattle { card, .. } => last_attacker = Some(*card),
                    Action::CancelAttackDeclaration => {
                        rejected_attackers.extend(last_attacker.take())
                    }
                    Action::FinishAttackers => {
                        rejected_attackers.clear();
                        last_attacker = None;
                    }
                    _ => {}
                }
                let first_forced = coverage.singleton_branches == 0
                    && before
                        .actions
                        .iter()
                        .all(|a| a == action || *a == Action::Concede);
                let need_distinct = (!coverage.owned_branch
                    || (private && !coverage.private_branch))
                    && !matches!(action, Action::Pass | Action::Keep);
                let successor = (audit_all || first_forced || need_distinct)
                    .then(|| prove_owned_branch(&game, &before, index, private, &mut coverage));
                if private || journal.len().is_multiple_of(64) {
                    let saved = game.snapshot();
                    assert_eq!(
                        game.apply(actor, Action::ChooseMode { mode: u16::MAX }),
                        Err(Error::IllegalAction)
                    );
                    assert_eq!(game.snapshot(), saved);
                    assert_eq!(game.revision(), before.revision);
                }
                journal.push((actor, action.clone()));
                game.apply_index(actor, before.revision, index).unwrap();
                if let Some(expected) = successor {
                    assert_eq!(game.snapshot(), expected, "live indexed play diverged");
                }
                let after = game.observe(game.actor().unwrap_or(actor));
                coverage.record_casts(&after);
                mechanics.record(&mut coverage, &before, &after, action);
            }
            assert!(
                game.outcome().is_some(),
                "{label} exceeded {MAX_DECISIONS} decisions"
            );
            assert!(
                coverage.owned_branch,
                "{label} never exercised distinct owned branches"
            );
            if audit_all {
                assert_eq!(
                    coverage.forked_decisions.values().sum::<usize>(),
                    journal.len()
                );
            }
            assert!(!coverage.casts.is_empty(), "{label} cast no spells");
        }));
        let gameplay_seconds = started.elapsed().as_secs_f64();
        if let Err(payload) = played {
            if let Some(dir) = &evidence {
                let path = dir.join(format!("{label}-failure.json"));
                let mut record = evidence_inputs(&journal);
                record["observation"] = json!(game.observe(game.actor().unwrap_or(Player::P0)));
                std::fs::write(&path, serde_json::to_vec_pretty(&record).unwrap()).unwrap();
                eprintln!("{tag} {label} trace {}", path.display());
            }
            std::panic::resume_unwind(payload);
        }

        let started = Instant::now();
        let mut replay = new_game();
        for (actor, action) in &journal {
            replay.apply(*actor, action.clone()).unwrap();
        }
        assert_eq!(
            replay.snapshot(),
            game.snapshot(),
            "{label} deterministic snapshot"
        );
        assert_eq!(
            replay.outcome(),
            game.outcome(),
            "{label} deterministic outcome"
        );
        assert_eq!(
            normalized_views(&replay),
            normalized_views(&game),
            "{label} deterministic observations"
        );
        let replay_seconds = started.elapsed().as_secs_f64();
        let recorded_forks = audit_all.then(|| {
            verify_recorded_forks(
                &config,
                outside.as_ref(),
                workload.companions,
                &journal,
                game.outcome(),
            )
        });
        overall.games += 1;
        overall.cast_colors |= coverage.cast_colors;
        overall.private_branches += usize::from(coverage.private_branch);
        for (&event, &count) in &coverage.events {
            *overall.events.entry(event).or_default() += count;
        }
        let mut summary = json!({
            "catalogue": CATALOGUE_VERSION,
            "pairing": [left.name, right.name],
            "seed": run.seed,
            "starting_player": run.starting_player,
            "outcome": game.outcome().unwrap(),
            "turns": game.observe(Player::P0).turn,
            "decisions": journal.len(),
            "casts": coverage.casts.len(),
            "cast_names": coverage.cast_names,
            "cast_colors": coverage.cast_colors,
            "private_choices": coverage.private_choices,
            "forked_decisions": coverage.forked_decisions,
            "singleton_branches": coverage.singleton_branches,
            "owned_branch": coverage.owned_branch,
            "private_branch": coverage.private_branch,
            "mechanics": coverage.events,
            "gameplay_seconds": gameplay_seconds,
            "instrumented_decisions_per_second": journal.len() as f64 / gameplay_seconds,
            "replay_seconds": replay_seconds,
        });
        if let Some(counts) = recorded_forks {
            summary["recorded_forks_by_seat"] = json!(counts);
        }
        if let Some(receipts) = mechanics.receipts() {
            summary["mechanic_receipts"] = json!(receipts);
        }
        println!("{tag}_COMPLETE_GAME {summary}");
        if let Some(dir) = &evidence {
            let mut record = evidence_inputs(&journal);
            record["summary"] = summary;
            std::fs::write(
                dir.join(format!("{label}.json")),
                serde_json::to_vec_pretty(&record).unwrap(),
            )
            .unwrap();
        }
    }
}
