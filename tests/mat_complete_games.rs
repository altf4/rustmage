//! Natural Constructed games with MAT cards, the five basic lands, and the shared policy.
use rustmage::*;
use serde::Deserialize;
use serde_json::{Value, json};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::time::Instant;

const MAX_DECISIONS: usize = 4096;
const BASICS: [&str; 5] = ["Plains", "Island", "Swamp", "Mountain", "Forest"];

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
}

#[derive(Deserialize)]
struct Run {
    seed: u64,
    starting_player: usize,
}

#[derive(Deserialize)]
struct Pairing {
    p0: String,
    p1: String,
    runs: Vec<Run>,
}

#[derive(Deserialize)]
struct Workload {
    decks: Vec<Deck>,
    pairings: Vec<Pairing>,
}

fn load_decks(workload: &Workload) -> BTreeMap<&str, (&str, Vec<Card>)> {
    let manifest: Value = serde_json::from_str(include_str!("../data/sets/mat.json")).unwrap();
    let members: BTreeMap<_, _> = manifest["cards"]
        .as_array()
        .unwrap()
        .iter()
        .map(|row| {
            (
                row["name"].as_str().unwrap(),
                row["oracle_id"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(members.len(), 50);
    let mut covered = BTreeSet::new();
    let mut colors = 0;
    let decks: BTreeMap<_, _> = workload
        .decks
        .iter()
        .map(|deck| {
            let mut seen = BTreeSet::new();
            let mut cards = Vec::new();
            for row in &deck.cards {
                let name = row.name.as_str();
                let card = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
                assert!(card.is_supported(), "gated {name}");
                assert_eq!(card.info().oracle_id, Some(row.oracle_id.as_str()));
                assert!(
                    seen.insert(row.oracle_id.as_str()),
                    "duplicate row for {name}"
                );
                assert!(row.count > 0, "zero copies of {name}");
                if BASICS.contains(&name) {
                    assert!(card.is_basic_land(), "{name} is not basic");
                } else {
                    assert_eq!(
                        members.get(name),
                        Some(&row.oracle_id.as_str()),
                        "outside MAT: {name}"
                    );
                    assert!(row.count <= 4, "too many copies of {name}");
                    covered.insert(name);
                    colors |= card.colors();
                }
                cards.extend(std::iter::repeat_n(card, row.count));
            }
            assert_eq!(cards.len(), 60, "{}", deck.name);
            (deck.id.as_str(), (deck.name.as_str(), cards))
        })
        .collect();
    assert_eq!(covered, members.keys().copied().collect::<BTreeSet<_>>());
    assert_eq!(colors, 31, "deck list spell colors");
    assert_eq!(decks.len(), workload.decks.len(), "duplicate deck IDs");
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

fn has_private_choice(view: &Observation) -> bool {
    view.library_choice.is_some()
        || view.library_cast_look.is_some()
        || view.search_choice.is_some()
        || view.hand_choice.is_some()
        || view.mana_payment.is_some()
        || view
            .effect_choice
            .as_ref()
            .is_some_and(|choice| choice.inspected_cards.is_some())
        || view
            .library_selection
            .as_ref()
            .is_some_and(|choice| !choice.public)
        || view
            .resolution_free_casts
            .as_ref()
            .is_some_and(|offer| offer.alternative_cost.is_some())
}

fn check_privacy(view: &Observation) {
    assert!(view.actions.is_empty(), "nonactor received legal actions");
    assert!(
        view.library_choice.is_none()
            && view.library_cast_look.is_none()
            && view.search_choice.is_none()
            && view.hand_choice.is_none()
            && view.mana_payment.is_none()
            && view
                .effect_choice
                .as_ref()
                .is_none_or(|choice| choice.inspected_cards.is_none())
            && view
                .resolution_free_casts
                .as_ref()
                .is_none_or(|offer| offer.alternative_cost.is_none()),
        "nonactor saw a private choice during {}",
        view.decision
    );
    if let Some(choice) = &view.library_selection
        && !choice.public
    {
        assert!(
            choice.remaining.is_empty() && choice.candidates.is_empty() && choice.bottom.is_empty()
        );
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

fn prove_owned_branch(game: &Game, before: &Observation, index: usize) -> bool {
    let action = &before.actions[index];
    let Some(alternative) = before
        .actions
        .iter()
        .find(|candidate| *candidate != action && !matches!(candidate, Action::Concede))
    else {
        return false;
    };
    let parent = game.clone();
    let snapshot = parent.snapshot();
    let revision = parent.revision();
    let mut raw = parent.clone();
    let mut indexed = parent.clone();
    let mut sibling = parent.clone();
    drop(parent);
    let actor = before.viewer;
    assert_eq!(
        raw.apply(actor.other(), action.clone()),
        Err(Error::WrongActor)
    );
    assert_eq!(raw.snapshot(), snapshot);
    raw.apply(actor, action.clone()).unwrap();
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(indexed.snapshot(), raw.snapshot());
    assert_eq!(normalized_views(&indexed), normalized_views(&raw));
    assert_eq!(sibling.snapshot(), snapshot);
    sibling.apply(actor, alternative.clone()).unwrap();
    assert_eq!(game.snapshot(), snapshot, "child changed the live game");
    if sibling.snapshot() == raw.snapshot() {
        return false;
    }
    sibling.restore(&snapshot).unwrap();
    assert_eq!(sibling.snapshot(), snapshot);
    assert_eq!(
        sibling.apply_index(actor, revision, index),
        Err(Error::StaleRevision)
    );
    sibling
        .apply_index(actor, sibling.revision(), index)
        .unwrap();
    assert_eq!(sibling.snapshot(), raw.snapshot());
    true
}

#[derive(Default)]
struct Coverage {
    casts: BTreeSet<u64>,
    cast_names: BTreeSet<&'static str>,
    cast_colors: u8,
    private_choices: usize,
    owned_branch: bool,
    private_branch: bool,
    events: BTreeMap<&'static str, usize>,
}

impl Coverage {
    fn record(&mut self, before: &Observation, after: &Observation, action: &Action) {
        let selected = match action {
            Action::ChooseConvoker { .. } => Some("convoke contribution selected"),
            Action::ChooseEntryValue { .. } => Some("as-entry choice"),
            Action::ChooseMode { .. } => Some("mode selected"),
            Action::PayResolutionMana { .. } => Some("mana paid during resolution"),
            Action::AnnounceJumpStart { .. } => Some("jump-start announced"),
            _ => None,
        };
        if let Some(name) = selected {
            *self.events.entry(name).or_default() += 1;
        }
        for item in &after.stack {
            let Some(cast) = item
                .cast
                .filter(|_| item.kind == StackKind::Spell && !item.is_copy)
            else {
                continue;
            };
            if !self.casts.insert(item.id) {
                continue;
            }
            if let Some((_, card)) = item.source_identity() {
                self.cast_names.insert(card.name());
                self.cast_colors |= card.colors();
                if card.name() == "Open the Way" && item.x.is_some_and(|x| x > 0) {
                    *self
                        .events
                        .entry("Open the Way cast with positive X")
                        .or_default() += 1;
                }
            }
            let origin = match cast.origin {
                Zone::Exile => Some("spell cast from exile"),
                Zone::Graveyard => Some("spell cast from graveyard"),
                _ => None,
            };
            if let Some(name) = origin {
                *self.events.entry(name).or_default() += 1;
            }
            if cast.method == CastMethod::Madness {
                *self.events.entry("madness cast committed").or_default() += 1;
            }
        }
        for object in after
            .objects
            .iter()
            .filter(|object| object.zone == Zone::Battlefield)
        {
            let old = before
                .objects
                .iter()
                .find(|prior| prior.reference == object.reference);
            if old.is_none() && object.is_token() {
                *self.events.entry("token entered").or_default() += 1;
            }
            if let Some(old) = old {
                if object.kinds & 3 == 3 && old.kinds & 3 == 2 {
                    *self.events.entry("land became a creature").or_default() += 1;
                }
                if object.temporary_copy.is_some() && old.temporary_copy.is_none() {
                    *self.events.entry("in-place copy applied").or_default() += 1;
                }
                if object.counters.get(CounterKind::PlusOne)
                    > old.counters.get(CounterKind::PlusOne)
                {
                    *self.events.entry("plus-one counters placed").or_default() += 1;
                }
                if object.counters.get(CounterKind::Rejection)
                    > old.counters.get(CounterKind::Rejection)
                {
                    *self.events.entry("rejection counters placed").or_default() += 1;
                }
            }
        }
    }
}

fn evidence_directory() -> Option<PathBuf> {
    let path = PathBuf::from(std::env::var_os("RUSTMAGE_TDM_EVIDENCE_DIR")?).join("mat");
    std::fs::create_dir_all(&path).unwrap();
    Some(path)
}

fn run_pair(pair_index: usize) {
    let workload: Workload =
        serde_json::from_str(include_str!("../data/decks/mat-set-only.json")).unwrap();
    let decks = load_decks(&workload);
    let pairing = &workload.pairings[pair_index];
    let (left_name, left_cards) = &decks[pairing.p0.as_str()];
    let (right_name, right_cards) = &decks[pairing.p1.as_str()];
    assert!((1..=2).contains(&pairing.runs.len()));
    let evidence = evidence_directory();
    for (start, run) in pairing.runs.iter().enumerate() {
        assert_eq!(run.seed, pairing.runs[0].seed);
        assert_eq!(run.starting_player, start);
        let config = Config {
            decks: [left_cards.clone(), right_cards.clone()],
            seed: run.seed,
            starting_player: [Player::P0, Player::P1][run.starting_player],
            deck_rules: DeckRules::Constructed,
        };
        let label = format!("{pair_index}-{}-{}", run.seed, run.starting_player);
        let mut game = Game::new(config.clone()).unwrap();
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
        let mut journal = Vec::new();
        let mut rejected_attackers = BTreeSet::new();
        let mut last_attacker = None;
        let started = Instant::now();
        let played = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            while game.outcome().is_none() && journal.len() < MAX_DECISIONS {
                let actor = game.actor().unwrap();
                let before = game.observe(actor);
                check_privacy(&game.observe(actor.other()));
                let private = has_private_choice(&before);
                coverage.private_choices += usize::from(private);
                let eligible: Vec<_> = before
                    .actions
                    .iter()
                    .enumerate()
                    .filter(|(_, action)| match action {
                        Action::Attack { card } | Action::AttackPlaneswalker { card, .. } => {
                            !rejected_attackers.contains(card)
                        }
                        _ => !matches!(action, Action::Concede),
                    })
                    .collect();
                assert!(!eligible.is_empty(), "{label} has no natural continuation");
                let actions: Vec<_> = eligible
                    .iter()
                    .map(|(_, action)| (*action).clone())
                    .collect();
                let selected = policy::smoke_index_from_observation(&before, &actions);
                let (index, action) = eligible[selected];

                // An attack tax can leave a declaration fundable only after
                // omitting a previously proposed attacker. Avoid retrying it.
                match action {
                    Action::Attack { card } | Action::AttackPlaneswalker { card, .. } => {
                        last_attacker = Some(*card)
                    }
                    Action::CancelAttackDeclaration => {
                        rejected_attackers.extend(last_attacker.take())
                    }
                    Action::FinishAttackers => {
                        rejected_attackers.clear();
                        last_attacker = None;
                    }
                    _ => {}
                }
                if (!coverage.owned_branch || (private && !coverage.private_branch))
                    && !matches!(action, Action::Pass | Action::Keep)
                    && prove_owned_branch(&game, &before, index)
                {
                    coverage.owned_branch = true;
                    coverage.private_branch |= private;
                }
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
                let after = game.observe(game.actor().unwrap_or(actor));
                coverage.record(&before, &after, action);
            }
            assert!(
                game.outcome().is_some(),
                "{label} exceeded {MAX_DECISIONS} decisions"
            );
            assert!(
                coverage.owned_branch,
                "{label} never exercised an owned branch"
            );
            assert!(!coverage.casts.is_empty(), "{label} cast no spells");
        }));
        let gameplay_seconds = started.elapsed().as_secs_f64();
        if let Err(payload) = played {
            if let Some(dir) = &evidence {
                let path = dir.join(format!("{label}-failure.json"));
                std::fs::write(
                    &path,
                    serde_json::to_vec_pretty(&json!({
                        "config": config,
                        "actions": journal,
                        "observation": game.observe(game.actor().unwrap_or(Player::P0)),
                    }))
                    .unwrap(),
                )
                .unwrap();
                eprintln!("MAT {label} trace {}", path.display());
            }
            std::panic::resume_unwind(payload);
        }

        let started = Instant::now();
        let mut replay = Game::new(config.clone()).unwrap();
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
        let summary = json!({
            "catalogue": CATALOGUE_VERSION,
            "pairing": [left_name, right_name],
            "seed": run.seed,
            "starting_player": run.starting_player,
            "outcome": game.outcome().unwrap(),
            "turns": game.observe(Player::P0).turn,
            "decisions": journal.len(),
            "casts": coverage.casts.len(),
            "cast_names": coverage.cast_names,
            "cast_colors": coverage.cast_colors,
            "private_choices": coverage.private_choices,
            "owned_branch": coverage.owned_branch,
            "private_branch": coverage.private_branch,
            "mechanics": coverage.events,
            "gameplay_seconds": gameplay_seconds,
            "instrumented_decisions_per_second": journal.len() as f64 / gameplay_seconds,
            "replay_seconds": replay_seconds,
        });
        println!("MAT_COMPLETE_GAME {summary}");
        if let Some(dir) = &evidence {
            std::fs::write(
                dir.join(format!("{label}.json")),
                serde_json::to_vec_pretty(&json!({
                    "summary": summary,
                    "config": config,
                    "actions": journal,
                }))
                .unwrap(),
            )
            .unwrap();
        }
    }
}

#[test]
fn mat_complete_games_attrition_and_enchantments() {
    run_pair(0);
}

#[test]
fn mat_complete_games_exile_and_discard() {
    run_pair(1);
}

#[test]
fn mat_complete_games_lands_and_exile() {
    run_pair(2);
}

#[test]
fn mat_complete_games_discard_and_spells() {
    run_pair(3);
}

#[test]
fn mat_complete_games_enchantments_and_five_color() {
    run_pair(4);
}

#[test]
fn mat_complete_games_spells_and_lands() {
    run_pair(5);
}

#[test]
fn mat_complete_games_five_color_and_discard() {
    run_pair(6);
}

#[test]
fn mat_complete_games_graveyard_recasts_and_enchantments() {
    run_pair(7);
}

#[test]
fn mat_complete_games_discard_mirror() {
    run_pair(8);
}
