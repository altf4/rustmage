//! Opt-in, player-safe branching. A position contains only one seat's evidence.
//! A world is a fresh playthrough of a proposed history compatible with that
//! evidence. This also reconstructs suspended programs and their rollback states.
//! No live Game, Snapshot, unobserved action or random stream enters a position.

use super::{
    Action, AutoTapOptions, AutoTapResult, Card, CardId, Config, DeckRules, Error, Game,
    OutsideGameConfig, OutsideGameMode, Player, Rng, SharedVec, Snapshot,
};
use std::sync::Arc;

pub const SEARCH_POSITION_VERSION: u32 = 1;
const SEATS: [Player; 2] = [Player::P0, Player::P1];

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ForkError {
    GameOver,
    WrongActor,
    StaleRevision,
    InvalidSetup(Error),
    RegistrationMismatch,
    InvalidOrder,
    InvalidSeedFrame,
    WrongActionCount,
    /// Insufficient evidence to validate this world. Never expose either
    /// player's private observation or a wire-format error to a sampler.
    EvidenceUnavailable,
    IncompatibleHistory {
        frame: usize,
    },
    InferenceLimit {
        frame: usize,
    },
}

impl std::fmt::Display for ForkError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for ForkError {}

/// The serialized player view deliberately excludes internal witnesses carried
/// by typed object and stack views. The revision is normalized across restores.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DecisionEvidence {
    actor: Option<Player>,
    observation: Box<[u8]>,
    space: Option<Box<[u8]>>,
    action: Option<Action>,
    shuffles: [usize; 2],
}

#[cfg(feature = "test-support")]
thread_local! {
    static CAPTURES: std::cell::Cell<usize> = const { std::cell::Cell::new(0) };
}
#[cfg(feature = "test-support")]
impl SearchGame {
    pub fn take_frame_captures() -> usize {
        CAPTURES.replace(0)
    }
}

impl DecisionEvidence {
    fn capture(game: &Game, viewer: Player) -> Result<Self, Error> {
        #[cfg(feature = "test-support")]
        CAPTURES.set(CAPTURES.get() + 1);
        let mut view = game.try_observe(viewer)?;
        view.revision = 0;
        let observation = serde_json::to_vec(&view)
            .map_err(|_| Error::InvalidState("cannot serialize search observation"))?
            .into_boxed_slice();
        let space = if view.actor == Some(viewer) {
            let choices = super::transaction::attempt(|| {
                game.action_space_with_choices(view.actions, view.manual_actions)
            })?;
            Some(
                serde_json::to_vec(&choices)
                    .map_err(|_| Error::InvalidState("cannot serialize search action space"))?
                    .into_boxed_slice(),
            )
        } else {
            None
        };
        Ok(Self {
            actor: view.actor,
            observation,
            space,
            action: None,
            shuffles: SearchChance::evidence(game)?.counts,
        })
    }

    fn for_fork(game: &Game, viewer: Player) -> Result<Self, ForkError> {
        Self::capture(game, viewer).map_err(|_| ForkError::EvidenceUnavailable)
    }

    pub fn observation(&self) -> &[u8] {
        &self.observation
    }
    pub fn actor(&self) -> Option<Player> {
        self.actor
    }
    /// Only actions actually taken by this viewer, including raw numeric choices.
    pub fn action(&self) -> Option<&Action> {
        self.action.as_ref()
    }
    /// JSON for the full legal domains and ordered menu on this seat's turns.
    pub fn legal_action_space(&self) -> Option<&[u8]> {
        self.space.as_deref()
    }
    /// Public library shuffles of at least two cards since dealing,
    /// including mulligans. Held cards are excluded from that count.
    pub fn shuffles(&self) -> [usize; 2] {
        self.shuffles
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Registration {
    commanders: [Option<Card>; 2],
    viewer: Player,
    starting: Player,
    rules: DeckRules,
    companions: bool,
    sizes: [usize; 2],
    main: Vec<Card>,
    outside: Vec<Card>,
    mode: OutsideGameMode,
}

impl Registration {
    fn new(
        config: &Config,
        outside: Option<&OutsideGameConfig>,
        commanders: [Option<Card>; 2],
        companions: bool,
        viewer: Player,
    ) -> Self {
        let mut main = config.decks[viewer.index()].clone();
        super::linear::order(&mut main, |c| c.index() as u128);
        Self {
            viewer,
            commanders,
            starting: config.starting_player,
            rules: config.deck_rules,
            companions,
            sizes: config.decks.each_ref().map(Vec::len),
            main,
            outside: outside.map_or_else(Vec::new, |o| o.pools[viewer.index()].clone()),
            // An absent pool and an empty private collection look identical.
            mode: outside.map_or(OutsideGameMode::CasualCollection, |o| o.mode),
        }
    }
}

type Frames = SharedVec<Arc<DecisionEvidence>>;

/// Owned, immutable evidence for a particular external decision maker.
/// Safe to retain after the original host is dropped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchPosition {
    registration: Arc<Registration>,
    revision: u64,
    history: Frames,
    current: Arc<DecisionEvidence>,
}

impl SearchPosition {
    pub fn viewer(&self) -> Player {
        self.registration.viewer
    }
    pub fn revision(&self) -> u64 {
        self.revision
    }
    /// Both designated cards are public. Their physical slots are not.
    pub fn commanders(&self) -> [Option<Card>; 2] {
        self.registration.commanders
    }
    pub fn starting_player(&self) -> Player {
        self.registration.starting
    }
    pub fn deck_rules(&self) -> DeckRules {
        self.registration.rules
    }
    pub fn companions(&self) -> bool {
        self.registration.companions
    }
    pub fn deck_sizes(&self) -> [usize; 2] {
        self.registration.sizes
    }
    /// Own main as a multiset, with no physical slot assignment.
    pub fn main(&self) -> &[Card] {
        &self.registration.main
    }
    pub fn outside(&self) -> &[Card] {
        &self.registration.outside
    }
    pub fn outside_mode(&self) -> OutsideGameMode {
        self.registration.mode
    }
    pub fn current(&self) -> &DecisionEvidence {
        &self.current
    }
    /// Oldest first, including the as-yet unanswered current decision.
    pub fn frames(&self) -> impl DoubleEndedIterator<Item = &DecisionEvidence> {
        self.history
            .iter()
            .map(Arc::as_ref)
            .chain(std::iter::once(self.current()))
    }
    /// Number of completed actions. Restoring a checkpoint changes the revision
    /// without appending a frame, so use this for historical seed offsets.
    pub fn history_len(&self) -> usize {
        self.history.len()
    }
}

/// A sampler's proposed deal and history. All identities, chance and opponent
/// choices are synthetic. Past actions of the viewer come from the evidence.
#[derive(Clone, Debug)]
pub struct Hypothesis {
    decks: [Vec<Card>; 2],
    outside: Option<OutsideGameConfig>,
    history_seed: u64,
    opponent_actions: Vec<Action>,
    inference_limit: Option<usize>,
    reseeds: std::collections::BTreeMap<usize, u64>,
    opening: Option<[Vec<usize>; 2]>,
    shuffles: [Vec<Vec<CardId>>; 2],
}

impl Hypothesis {
    /// Deck slots determine physical IDs. The history seed generates past
    /// randomness only. Use an independently sampled seed, never a live deal seed.
    pub fn new(decks: [Vec<Card>; 2], history_seed: u64, opponent_actions: Vec<Action>) -> Self {
        Self {
            decks,
            outside: None,
            history_seed,
            opponent_actions,
            inference_limit: None,
            reseeds: Default::default(),
            opening: None,
            shuffles: Default::default(),
        }
    }
    pub fn with_outside(mut self, outside: OutsideGameConfig) -> Self {
        self.outside = Some(outside);
        self
    }
    /// Start an independent sampled chance stream just before a historical
    /// action. This can represent a game that itself branched one or more
    /// times, including events other than shuffles (dice, coins, discards).
    pub fn with_history_seed(mut self, frame: usize, seed: u64) -> Self {
        self.reseeds.insert(frame, seed);
        self
    }
    /// Per-seat permutations of zero-based deck slots, bottom to top.
    pub fn with_opening_order(mut self, order: [Vec<usize>; 2]) -> Self {
        self.opening = Some(order);
        self
    }
    /// Per-seat historical nontrivial shuffle results, bottom to top. Each
    /// must be a permutation of exactly the physical card IDs being shuffled.
    /// Unspecified later shuffles use the sampled stream.
    pub fn with_shuffles(mut self, orders: [Vec<Vec<CardId>>; 2]) -> Self {
        self.shuffles = orders;
        self
    }
    /// Infer a compatible path through indexed opponent actions in engine order.
    /// Supply explicit actions for non-indexed numeric actions or to choose a
    /// particular indistinguishable private history.
    pub fn infer_opponent_actions(self) -> Self {
        self.with_inference_limit(100_000)
    }
    pub fn with_inference_limit(mut self, attempts: usize) -> Self {
        self.inference_limit = Some(attempts);
        self
    }
}

// Stored alongside the RNG so nested transaction replays see the same chance
// events. Ordinary games have no allocation. Never projected except for counts.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct SearchChance {
    counts: [usize; 2],
    opening: [Option<super::legality_work::Rows<CardId>>; 2],
    orders: [Arc<[super::legality_work::Rows<CardId>]>; 2],
    invalid: bool,
}

impl SearchChance {
    // During mana reversal the board is replayed from the pre-cast state.
    // Irreversible library events have already happened, and the state that
    // owns them will be restored when the reversal choices finish.
    fn evidence(game: &Game) -> Result<&Self, Error> {
        let state = &game.state;
        let committed = state
            .cast_rollback
            .as_ref()
            .and_then(|cast| cast.replay.as_ref())
            .map_or(state, |replay| &replay.current);
        committed
            .search_chance
            .as_deref()
            .ok_or(Error::InvalidState("missing search chance history"))
    }

    pub(super) fn bytes(&self) -> usize {
        std::mem::size_of::<Self>()
            + self
                .opening
                .iter()
                .flatten()
                .map(|v| std::mem::size_of_val(v.as_slice()))
                .sum::<usize>()
            + self
                .orders
                .iter()
                .map(|a| {
                    std::mem::size_of_val(a.as_ref())
                        + a.iter()
                            .map(|v| std::mem::size_of_val(v.as_slice()))
                            .sum::<usize>()
                })
                .sum::<usize>()
    }

    fn permute(&mut self, cards: &mut [CardId], order: &[CardId]) {
        let mut expected = cards.to_vec();
        let mut supplied = order.to_vec();
        super::linear::order(&mut expected, |&id| u128::from(id));
        super::linear::order(&mut supplied, |&id| u128::from(id));
        if expected == supplied {
            cards.copy_from_slice(order);
        } else {
            self.invalid = true;
        }
    }

    pub(super) fn opening(&mut self, seat: usize, cards: &mut [CardId]) {
        if let Some(order) = self.opening[seat].take() {
            self.permute(cards, &order);
        }
    }

    pub(super) fn shuffled(&mut self, player: Player, cards: &mut [CardId]) {
        // As in shuffle_library_cards, a singleton has no hidden permutation.
        // The held-card path may supply zero or one remaining physical card.
        if cards.len() < 2 {
            return;
        }
        let seat = player.index();
        let n = self.counts[seat];
        self.counts[seat] += 1;
        if n < self.orders[seat].len() {
            let orders = self.orders[seat].clone();
            self.permute(cards, &orders[n]);
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Evidence {
    registrations: [Arc<Registration>; 2],
    histories: [Frames; 2],
}

/// Trusted checkpoint. Keep this with the match host, never the sampler.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SearchSnapshot {
    snapshot: Snapshot,
    evidence: Evidence,
}

/// Match host with immutable access to the underlying game. Mutations go
/// through the recorder so a successful action cannot create a history gap.
#[derive(Clone)]
pub struct SearchGame {
    game: Game,
    evidence: Evidence,
}

/// A validated synthetic history for one seat. Retain this between decisions
/// to replay just the proposed suffix. Rollouts receive their own random stream
/// and never change this history or determine its subsequent chance events.
///
/// A proposal that no longer explains the seat's evidence must be replaced.
/// It is always safe to discard this optimization and reconstruct from setup.
#[derive(Clone)]
pub struct SearchReplay {
    world: SearchGame,
    position: SearchPosition,
}

impl SearchReplay {
    pub fn new(position: &SearchPosition, proposal: Hypothesis) -> Result<Self, ForkError> {
        Ok(Self {
            world: SearchGame::reconstruct(position, proposal)?,
            position: position.clone(),
        })
    }

    pub fn position(&self) -> &SearchPosition {
        &self.position
    }

    /// Continue this deal with synthetic moves for the other seat since the
    /// previous position. The viewer's own moves come from the new evidence.
    /// A changed prefix, rewind or failed continuation leaves this cache intact.
    pub fn advance(
        &mut self,
        position: &SearchPosition,
        opponent_actions: Vec<Action>,
    ) -> Result<(), ForkError> {
        if position.viewer() != self.position.viewer() {
            return Err(ForkError::WrongActor);
        }
        if position.registration != self.position.registration {
            return Err(ForkError::RegistrationMismatch);
        }
        // A revision and a matching board alone do not prove that this seat
        // saw the same private choices before a restore. Shared frames compare
        // by identity in the common case, with full equality for other hosts.
        for (frame, expected) in self.position.history.iter().enumerate() {
            if !position
                .history
                .get(frame)
                .is_some_and(|actual| Arc::ptr_eq(actual, expected) || actual == expected)
            {
                return Err(ForkError::IncompatibleHistory { frame });
            }
        }
        let mut next = self.world.clone();
        next.replay(position, opponent_actions, None, &Default::default())?;
        self.world = next;
        self.position = position.clone();
        Ok(())
    }

    /// Start a rollout, leaving the history stream untouched for future updates.
    pub fn fork(&self, simulation_seed: u64) -> Result<SearchGame, ForkError> {
        self.world
            .clone()
            .start_simulation(&self.position, simulation_seed)
    }
}

impl SearchGame {
    pub fn new(config: Config) -> Result<Self, Error> {
        Self::start(config, None, false, [None; 2], SearchChance::default())
    }
    /// See [Game::new_with_commanders]. Reconstruction locates the same
    /// public card in each proposed deck without accessing the live slot.
    pub fn new_with_commanders(
        config: Config,
        commanders: [Option<Card>; 2],
    ) -> Result<Self, Error> {
        Self::start(config, None, false, commanders, SearchChance::default())
    }
    /// See [Game::new_with_outside_and_commanders].
    pub fn new_with_outside_and_commanders(
        config: Config,
        outside: OutsideGameConfig,
        commanders: [Option<Card>; 2],
        invite_companions: bool,
    ) -> Result<Self, Error> {
        Self::start(
            config,
            Some(outside),
            invite_companions,
            commanders,
            SearchChance::default(),
        )
    }
    pub fn new_with_outside(config: Config, outside: OutsideGameConfig) -> Result<Self, Error> {
        Self::start(
            config,
            Some(outside),
            false,
            [None; 2],
            SearchChance::default(),
        )
    }
    pub fn new_with_companions(config: Config, outside: OutsideGameConfig) -> Result<Self, Error> {
        Self::start(
            config,
            Some(outside),
            true,
            [None; 2],
            SearchChance::default(),
        )
    }

    fn start(
        config: Config,
        outside: Option<OutsideGameConfig>,
        companions: bool,
        commanders: [Option<Card>; 2],
        chance: SearchChance,
    ) -> Result<Self, Error> {
        let registrations = SEATS.map(|viewer| {
            Arc::new(Registration::new(
                &config,
                outside.as_ref(),
                commanders,
                companions,
                viewer,
            ))
        });
        let chance = Some(Box::new(chance));
        let rules = config.deck_rules;
        if outside.is_none() && companions {
            return Err(Error::InvalidDeck("missing companion setup".into()));
        }
        let mut game = Game::new_inner(config, outside, companions, chance)?;
        game.register_commanders(rules, commanders)?;
        Ok(Self {
            game,
            evidence: Evidence {
                registrations,
                histories: Default::default(),
            },
        })
    }
    pub fn game(&self) -> &Game {
        &self.game
    }
    /// Logical bytes in the recorded observations and action spaces of both
    /// seats. Histories share these buffers across snapshots and worlds. This
    /// excludes registrations, typed actions, allocation overhead and the
    /// rules state measured separately by `Game::state_bytes`.
    pub fn recorded_view_bytes(&self) -> usize {
        self.evidence
            .histories
            .iter()
            .flat_map(|frames| frames.iter())
            .map(|frame| frame.observation.len() + frame.space.as_ref().map_or(0, |s| s.len()))
            .sum()
    }

    pub fn into_game(self) -> Game {
        self.game
    }
    pub fn snapshot(&self) -> SearchSnapshot {
        SearchSnapshot {
            snapshot: self.game.snapshot(),
            evidence: self.evidence.clone(),
        }
    }
    pub fn restore(&mut self, snapshot: &SearchSnapshot) -> Result<(), Error> {
        self.game.restore(&snapshot.snapshot)?;
        self.evidence.clone_from(&snapshot.evidence);
        Ok(())
    }

    /// Verify that both seats' evidence can be captured within the same
    /// work limit as a commit. Never append the preview to either history.
    pub fn plan_mana_payment(
        &self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
    ) -> Result<AutoTapResult, Error> {
        let mut captured = Ok(());
        let (result, _) =
            self.game
                .auto_tap_branch(actor, revision, attempt_id, options, &mut |game, _| {
                    if captured.is_ok() {
                        captured = Self::payment_frames(game).map(drop);
                    }
                })?;
        captured?;
        Ok(result)
    }

    fn payment_frames(game: &Game) -> Result<[DecisionEvidence; 2], Error> {
        if !game.bounded_payment_view() {
            super::auto_tap::limits::hand_off();
        }
        Self::capture_frames(game)
    }

    /// Commit one payment together with the evidence for every underlying action.
    pub fn auto_pay_mana(
        &mut self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
    ) -> Result<AutoTapResult, Error> {
        self.auto_pay_mana_with_limit(actor, revision, attempt_id, options, usize::MAX)
    }

    /// Declines, errors and payments longer than `max_steps` leave both histories
    /// and the game unchanged. A successful payment consumes `result.actions.len()` steps.
    pub fn auto_pay_mana_with_limit(
        &mut self,
        actor: Player,
        revision: u64,
        attempt_id: u64,
        options: &AutoTapOptions,
        max_steps: usize,
    ) -> Result<AutoTapResult, Error> {
        // Only buffer the suffix. Each frame must see the position *before* its
        // own primitive, including any intermediate mana-lot spending choices.
        let mut suffix = Ok(Vec::new());
        let (result, branch) =
            self.game
                .auto_tap_branch(actor, revision, attempt_id, options, &mut |game, _| {
                    if let Ok(frames) = &mut suffix {
                        match Self::payment_frames(game) {
                            Ok(pair) => frames.push(pair),
                            Err(error) => suffix = Err(error),
                        }
                    }
                })?;
        let suffix = suffix?;
        if let Some(game) = branch {
            if result.actions.len() > max_steps {
                return Err(Error::StepLimitExceeded);
            }
            if suffix.len() != result.actions.len() {
                return Err(Error::InvalidState(
                    "payment trace and search evidence disagree",
                ));
            }
            for (frames, action) in suffix.into_iter().zip(&result.actions) {
                self.record_action(actor, action.clone(), frames);
            }
            self.game = game;
        }
        Ok(result)
    }

    fn capture_frames(game: &Game) -> Result<[DecisionEvidence; 2], Error> {
        Ok([
            DecisionEvidence::capture(game, Player::P0)?,
            DecisionEvidence::capture(game, Player::P1)?,
        ])
    }

    pub fn apply(&mut self, actor: Player, action: Action) -> Result<(), Error> {
        // The callback runs only after validation. Keep the primitive private
        // until both pre-action observations are ready to journal.
        let mut branch = self.game.clone();
        let mut frames = Err(Error::InvalidState("missing pre-action search evidence"));
        branch.apply_primitive(actor, action.clone(), None, &mut |game, _| {
            frames = Self::capture_frames(game);
        })?;
        self.record_action(actor, action, frames?);
        self.game = branch;
        Ok(())
    }

    fn apply_recorded(
        &mut self,
        actor: Player,
        action: Action,
        frames: [DecisionEvidence; 2],
    ) -> Result<(), Error> {
        self.game.apply(actor, action.clone())?;
        self.record_action(actor, action, frames);
        Ok(())
    }

    fn record_action(&mut self, actor: Player, action: Action, mut frames: [DecisionEvidence; 2]) {
        frames[actor.index()].action = Some(action);
        for (history, frame) in self.evidence.histories.iter_mut().zip(frames) {
            history.push(Arc::new(frame));
        }
    }

    pub fn apply_index(&mut self, actor: Player, revision: u64, index: usize) -> Result<(), Error> {
        let action = self.game.indexed_action(actor, revision, index)?;
        self.apply(actor, action)
    }

    /// Validate a search result against the exact seat, revision and evidence
    /// before submitting its raw action to the authoritative game.
    pub fn apply_at(&mut self, position: &SearchPosition, action: Action) -> Result<(), Error> {
        let now = self
            .search_position(position.viewer(), position.revision())
            .map_err(|error| match error {
                ForkError::EvidenceUnavailable => {
                    Error::InvalidState("search evidence unavailable")
                }
                _ => Error::StaleRevision,
            })?;
        if now != *position {
            return Err(Error::StaleRevision);
        }
        // The revision check just generated this seat's complete evidence.
        // Keep it for the journal instead of serializing the same menu again.
        let actor = position.viewer();
        let current = Arc::unwrap_or_clone(now.current);
        let other = DecisionEvidence::capture(&self.game, actor.other())?;
        let frames = match actor {
            Player::P0 => [current, other],
            Player::P1 => [other, current],
        };
        self.apply_recorded(actor, action, frames)
    }

    pub fn search_position(
        &self,
        viewer: Player,
        revision: u64,
    ) -> Result<SearchPosition, ForkError> {
        if self.game.revision() != revision {
            return Err(ForkError::StaleRevision);
        }
        if self.game.actor().ok_or(ForkError::GameOver)? != viewer {
            return Err(ForkError::WrongActor);
        }
        Ok(SearchPosition {
            registration: self.evidence.registrations[viewer.index()].clone(),
            revision,
            history: self.evidence.histories[viewer.index()].clone(),
            current: Arc::new(DecisionEvidence::for_fork(&self.game, viewer)?),
        })
    }

    /// Construct from one seat's immutable constraints and a proposed *synthetic*
    /// history. In particular this function has no access to the match host.
    pub fn from_hypothesis(
        position: &SearchPosition,
        proposal: Hypothesis,
        simulation_seed: u64,
    ) -> Result<Self, ForkError> {
        Self::reconstruct(position, proposal)?.start_simulation(position, simulation_seed)
    }

    fn reconstruct(position: &SearchPosition, proposal: Hypothesis) -> Result<Self, ForkError> {
        let Hypothesis {
            decks,
            outside,
            history_seed,
            opponent_actions,
            inference_limit,
            reseeds,
            opening,
            shuffles,
        } = proposal;
        let sizes = position.deck_sizes();
        if decks.each_ref().map(Vec::len) != sizes {
            return Err(ForkError::RegistrationMismatch);
        }
        let mut chance = SearchChance {
            orders: shuffles.map(|per_seat| per_seat.into_iter().map(Into::into).collect()),
            ..Default::default()
        };
        if let Some(orders) = opening {
            for (seat, order) in orders.into_iter().enumerate() {
                if order.len() != sizes[seat] || order.iter().any(|&id| id >= sizes[seat]) {
                    return Err(ForkError::InvalidOrder);
                }
                let base = if seat == 0 { 0 } else { sizes[0] };
                chance.opening[seat] =
                    Some(order.into_iter().map(|id| (base + id) as CardId).collect());
            }
        }
        let config = Config {
            decks,
            seed: history_seed,
            starting_player: position.starting_player(),
            deck_rules: position.deck_rules(),
        };
        let viewer = position.viewer();
        let mut world = Self::start(
            config,
            outside,
            position.companions(),
            position.commanders(),
            chance,
        )
        .map_err(ForkError::InvalidSetup)?;
        if world.evidence.registrations[viewer.index()] != position.registration {
            return Err(ForkError::RegistrationMismatch);
        }
        if reseeds.keys().any(|&frame| frame >= position.history.len()) {
            return Err(ForkError::InvalidSeedFrame);
        }
        world.replay(position, opponent_actions, inference_limit, &reseeds)?;
        let chance =
            SearchChance::evidence(&world.game).map_err(|_| ForkError::EvidenceUnavailable)?;
        if chance.invalid
            || chance.opening.iter().any(Option::is_some)
            || (0..2).any(|i| chance.counts[i] < chance.orders[i].len())
        {
            return Err(ForkError::InvalidOrder);
        }
        Ok(world)
    }

    fn start_simulation(
        mut self,
        position: &SearchPosition,
        simulation_seed: u64,
    ) -> Result<Self, ForkError> {
        // A past permutation may still be needed by a suspended transaction's
        // checkpoint. No sampler-specified future permutations survive at the root.
        self.game.revision = position.revision;
        self.game.settled_handoff = None;
        self.game.state.change_stream(StreamChange {
            seed: simulation_seed,
            final_root: true,
        });
        // A new stream must not change the legal funding paths at this node.
        if DecisionEvidence::for_fork(&self.game, position.viewer())? != *position.current {
            return Err(ForkError::IncompatibleHistory {
                frame: position.history.len(),
            });
        }
        Ok(self)
    }

    // Iterative so long games cannot consume one Rust stack frame per decision.
    // Only inferred forks with untried alternatives require a saved game.
    fn replay(
        &mut self,
        position: &SearchPosition,
        opponent: Vec<Action>,
        mut limit: Option<usize>,
        reseeds: &std::collections::BTreeMap<usize, u64>,
    ) -> Result<(), ForkError> {
        struct Alternative {
            frame: usize,
            before: Box<Game>,
            remaining: std::vec::IntoIter<Action>,
        }
        let viewer = position.viewer();
        let mut i = self.evidence.histories[viewer.index()].len();
        let moves_needed = if limit.is_some() {
            0
        } else {
            position.history[i..]
                .iter()
                .filter(|frame| frame.actor == Some(viewer.other()))
                .count()
        };
        if opponent.len() != moves_needed {
            return Err(ForkError::WrongActionCount);
        }
        let mut opponent = opponent.into_iter();
        let mut alternatives = Vec::<Alternative>::new();
        let mut deepest = i;
        let mut capacity_limited = false;
        loop {
            deepest = deepest.max(i);
            let expected = position
                .history
                .get(i)
                .map_or_else(|| position.current(), Arc::as_ref);
            if let Some(&seed) = reseeds.get(&i) {
                self.game.settled_handoff = None;
                self.game.state.change_stream(StreamChange {
                    seed,
                    final_root: false,
                });
            }
            let mut actual = DecisionEvidence::for_fork(&self.game, viewer)?;
            actual.action.clone_from(&expected.action);
            let valid = !SearchChance::evidence(&self.game)
                .map_err(|_| ForkError::EvidenceUnavailable)?
                .invalid;
            let mut next = None;
            if valid && &actual == expected {
                if i == position.history.len() {
                    return Ok(());
                }
                if let Some(action) = &expected.action {
                    next = Some(action.clone());
                } else if limit.is_none() {
                    next = opponent.next();
                } else {
                    let mut choices = self
                        .game
                        .try_legal_actions()
                        .map_err(|_| ForkError::EvidenceUnavailable)?
                        .into_iter()
                        .filter(|a| *a != Action::Concede)
                        .collect::<Vec<_>>()
                        .into_iter();
                    next = choices.next();
                    if !choices.as_slice().is_empty() {
                        alternatives.push(Alternative {
                            frame: i,
                            before: Box::new(self.game.clone()),
                            remaining: choices,
                        });
                    }
                }
            } else if !valid && alternatives.is_empty() {
                return Err(ForkError::InvalidOrder);
            }

            loop {
                if let Some(action) = next {
                    let actor = self
                        .game
                        .actor()
                        .ok_or(ForkError::IncompatibleHistory { frame: i })?;
                    if actor != viewer
                        && let Some(left) = &mut limit
                    {
                        *left = left
                            .checked_sub(1)
                            .ok_or(ForkError::InferenceLimit { frame: i })?;
                    }
                    let mut other = DecisionEvidence::for_fork(&self.game, viewer.other())?;
                    match self.game.apply(actor, action.clone()) {
                        Ok(()) => {
                            if actor != viewer {
                                other.action = Some(action);
                            }
                            self.evidence.histories[viewer.other().index()].push(Arc::new(other));
                            self.evidence.histories[viewer.index()]
                                .push(position.history[i].clone());
                            i += 1;
                            break;
                        }
                        // A guessed opponent action can exceed capacity even
                        // when a later alternative explains the entire history.
                        // Apply restored the checkpoint, so try that alternative.
                        Err(Error::CapacityExceeded(_)) => capacity_limited = true,
                        Err(Error::InvalidState(_)) => return Err(ForkError::EvidenceUnavailable),
                        Err(_) => {}
                    }
                }
                let Some(choice) = alternatives.last_mut() else {
                    return Err(if capacity_limited {
                        ForkError::EvidenceUnavailable
                    } else {
                        ForkError::IncompatibleHistory { frame: deepest }
                    });
                };
                i = choice.frame;
                self.game.clone_from(&choice.before);
                for history in &mut self.evidence.histories {
                    history.truncate(i);
                }
                next = choice.remaining.next();
                if choice.remaining.as_slice().is_empty() {
                    alternatives.pop();
                }
            }
        }
    }
}

/// A historical checkpoint must retain all chance results *before* the fork.
/// Replaying a transaction switches streams only when it reaches that choice.
#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct StreamChange {
    seed: u64,
    final_root: bool,
}

#[cfg_attr(feature = "test-support", rustmage_test_access::fixture)]
impl super::State {
    pub(super) fn change_stream(&mut self, change: StreamChange) {
        self.rng = Rng(change.seed);
        if change.final_root
            && let Some(chance) = &mut self.search_chance
        {
            chance.orders = Default::default();
        }
        if let Some(cast) = &mut self.cast_rollback {
            cast.before.change_stream(change);
            if let Some(capture) = &mut cast.capture {
                capture.before.change_stream(change);
            }
            if let Some(replay) = &mut cast.replay {
                replay.current.change_stream(change);
            }
        }
        change_entry_stream(self.entry_batch.as_deref_mut(), change);
        if let Some(batch) = &mut self.transform_choices {
            use super::faces::TransformResume;
            match &mut batch.resume {
                TransformResume::Entry {
                    enclosing_entry,
                    enclosing_replacement: _,
                    completes_manifest: _,
                } => {
                    change_entry_stream(enclosing_entry.as_deref_mut(), change);
                }
                TransformResume::Caller
                | TransformResume::Program
                | TransformResume::UntapDesignation(_)
                | TransformResume::UntapPermanents => {}
            }
        }
        if let Some(zones) = &mut self.zone_rules {
            zones.change_stream_at_choice(change);
        }
    }
}

// A devour sacrifice can stage another entry. While a transformation is
// pending, the enclosing batch is held by the transform continuation instead.
fn change_entry_stream(mut batch: Option<&mut super::entries::EntryBatch>, change: StreamChange) {
    while let Some(entry) = batch {
        if let Some(cost) = &mut entry.atomic_cost {
            cost.before.change_stream(change);
        }
        batch = entry.resume_entry.as_deref_mut();
    }
}
