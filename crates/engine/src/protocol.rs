//! Optional JSON control plane shared by ctypes and the diagnostic CLI. There is
//! no networking. Native Rust rollouts call Game directly, bypassing serialization.
use crate::engine::{AutoTapOptions, AutoTapResult};
use crate::{Action, Config, Game, Observation, Player, Snapshot};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Observe {
        viewer: Player,
    },
    Step {
        actor: Player,
        revision: u64,
        index: usize,
        viewer: Player,
    },
    Act {
        actor: Player,
        revision: u64,
        action: Action,
        viewer: Player,
    },
    PlanManaPayment(AutoTapRequest),
    AutoPayMana(AutoTapRequest),
    Snapshot,
    Restore {
        snapshot: u64,
    },
    DropSnapshot {
        snapshot: u64,
    },
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AutoTapRequest {
    pub actor: Player,
    pub revision: u64,
    pub attempt_id: u64,
    #[serde(default)]
    pub options: AutoTapOptions,
}

#[derive(Serialize)]
pub struct Response {
    pub schema: u32,
    pub revision: u64,
    pub observation: Option<Observation>,
    pub snapshot: Option<u64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub auto_tap: Option<AutoTapResult>,
    pub error: Option<String>,
    pub capacity: Option<crate::CapacityExceeded>,
}

impl Response {
    fn engine_error(&mut self, error: crate::Error) -> String {
        if let crate::Error::CapacityExceeded(capacity) = &error {
            self.capacity = Some(*capacity);
        }
        error.to_string()
    }
}

#[derive(Clone)]
pub struct Session {
    game: Game,
    snapshots: BTreeMap<u64, Snapshot>,
    next_snapshot: u64,
}

// Prepare only the state affected by a request. A failed observation or
// response encoding must leave the caller's revision and checkpoints valid.
enum Change {
    None,
    Game(Box<Game>),
    Save { id: u64, next: u64 },
    Drop(u64),
}

impl Session {
    pub fn new(config: Config) -> Result<Self, crate::Error> {
        Ok(Self::from_game(Game::new(config)?))
    }
    pub fn new_with_outside(
        config: Config,
        outside: crate::OutsideGameConfig,
    ) -> Result<Self, crate::Error> {
        Ok(Self::from_game(Game::new_with_outside(config, outside)?))
    }
    pub fn new_with_companions(
        config: Config,
        outside: crate::OutsideGameConfig,
    ) -> Result<Self, crate::Error> {
        Ok(Self::from_game(Game::new_with_companions(config, outside)?))
    }
    /// Wrap an existing owned native game in the optional control interface.
    pub fn from_game(game: Game) -> Self {
        Self {
            game,
            snapshots: BTreeMap::new(),
            next_snapshot: 1,
        }
    }

    /// Fork current game only; stored checkpoints are deliberately not duplicated.
    pub fn fork(&self) -> Self {
        Self {
            game: self.game.clone(),
            snapshots: BTreeMap::new(),
            next_snapshot: 1,
        }
    }

    pub fn request(&mut self, request: Request) -> Response {
        let (response, change) = self.prepare(request);
        self.commit(change);
        response
    }

    fn stage(
        &self,
        update: impl FnOnce(&mut Game) -> Result<(), crate::Error>,
    ) -> Result<Change, crate::Error> {
        let mut game = Box::new(self.game.clone());
        update(&mut game)?;
        Ok(Change::Game(game))
    }

    fn prepare(&self, request: Request) -> (Response, Change) {
        let mut response = Response {
            schema: 2,
            revision: self.game.revision(),
            observation: None,
            snapshot: None,
            auto_tap: None,
            error: None,
            capacity: None,
        };
        let result: Result<Change, String> = match request {
            Request::Observe { viewer } => self
                .game
                .try_observe(viewer)
                .map(|view| {
                    response.observation = Some(view);
                    Change::None
                })
                .map_err(|e| response.engine_error(e)),
            Request::Step {
                actor,
                revision,
                index,
                viewer,
            } => self
                .stage(|game| {
                    game.apply_index(actor, revision, index)?;
                    response.observation = Some(game.try_observe(viewer)?);
                    Ok(())
                })
                .map_err(|e| response.engine_error(e)),
            Request::Act {
                actor,
                revision,
                action,
                viewer,
            } => self
                .stage(|game| {
                    if revision != game.revision() {
                        return Err(crate::Error::StaleRevision);
                    }
                    game.apply(actor, action)?;
                    response.observation = Some(game.try_observe(viewer)?);
                    Ok(())
                })
                .map_err(|e| response.engine_error(e)),
            Request::PlanManaPayment(request) => self
                .game
                .plan_mana_payment(
                    request.actor,
                    request.revision,
                    request.attempt_id,
                    &request.options,
                )
                .map(|plan| {
                    response.auto_tap = Some(plan);
                    Change::None
                })
                .map_err(|e| response.engine_error(e)),
            Request::AutoPayMana(request) => self
                .stage(|game| {
                    let plan = game.auto_pay_mana(
                        request.actor,
                        request.revision,
                        request.attempt_id,
                        &request.options,
                    )?;
                    // A handoff leaves the caller's existing view valid.
                    // Do not inadvertently start a new, unrestricted menu search.
                    if !plan.actions.is_empty() {
                        response.observation = game.auto_payment_observation(request.actor)?;
                    }
                    response.auto_tap = Some(plan);
                    Ok(())
                })
                .map_err(|e| response.engine_error(e)),
            Request::Snapshot => {
                let id = self.next_snapshot;
                match id.checked_add(1) {
                    Some(next) => {
                        response.snapshot = Some(id);
                        Ok(Change::Save { id, next })
                    }
                    None => {
                        response.capacity = Some(crate::CapacityExceeded {
                            resource: "snapshot identity exhausted",
                        });
                        Err("CapacityExceeded: snapshot identity exhausted".into())
                    }
                }
            }
            Request::Restore { snapshot } => match self.snapshots.get(&snapshot) {
                Some(saved) => self
                    .stage(|game| game.restore(saved))
                    .map_err(|e| response.engine_error(e)),
                None => Err("unknown snapshot".into()),
            },
            Request::DropSnapshot { snapshot } => match self.snapshots.get(&snapshot) {
                Some(_) => Ok(Change::Drop(snapshot)),
                None => Err("unknown snapshot".into()),
            },
        };
        let change = result.unwrap_or_else(|error| {
            response.error = Some(error);
            Change::None
        });
        if let Change::Game(game) = &change {
            response.revision = game.revision();
        }
        (response, change)
    }

    fn commit(&mut self, change: Change) {
        match change {
            Change::None => {}
            Change::Game(game) => self.game = *game,
            Change::Save { id, next } => {
                self.snapshots.insert(id, self.game.snapshot());
                self.next_snapshot = next;
            }
            Change::Drop(id) => {
                self.snapshots.remove(&id);
            }
        }
    }

    pub fn json(&mut self, input: &str) -> String {
        let request = match serde_json::from_str(input) {
            Ok(request) => request,
            Err(error) => return serde_json::json!({ "schema": 2, "revision": self.game.revision(), "error": error.to_string() }).to_string(),
        };
        let (response, change) = self.prepare(request);
        match serde_json::to_string(&response) {
            Ok(output) => {
                self.commit(change);
                output
            }
            Err(_) => serde_json::json!({ "schema": 2, "revision": self.game.revision(), "error": "response serialization failed" }).to_string(),
        }
    }
}
