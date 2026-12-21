# Forking a player decision

Use a [`SearchGame`](../crates/engine/src/engine_search_game.rs) from setup when
a player needs to simulate alternative moves. Whenever `game().actor()` returns a
seat, that seat can request a position at the current revision. This includes
pregame, forced moves, manual payments, decisions inside resolution, replacement
effects and state-based actions. A terminal game has no position.

| Caller | API | Information available |
| --- | --- | --- |
| Trusted engine or replay harness | `Game::clone()`, `Session::fork()` | Exact rules state, both players' secrets and future randomness |
| Match host | `SearchGame::new`, `new_with_outside`, `new_with_companions`, `new_with_commanders`, `new_with_outside_and_commanders` | Trusted game and both seats' histories |
| Sampler | `SearchPosition` | One decision maker's registration, observations, legal domains and own actions |
| Simulation | `SearchGame::from_hypothesis` or `SearchReplay::fork` | A compatible synthetic game with its own future randomness |

The player API is native Rust. Ordinary `Game` users do not record histories.
Keep the live host, its checkpoints, the other seat's history and the live deal
seed out of search. A position owns all its evidence and can outlive the host.
Access to `game()` on a simulation includes **simulated** secrets. Supply each
simulated policy with just its own observations and history.

For Freeform scenarios involving commander references, pass one optional card
per player to `Game::new_with_commanders` or `SearchGame::new_with_commanders`.
Each designated legendary card must occur exactly once in its owner's main
deck. Both names are public through `SearchPosition::commanders()`. Each proposed
deck supplies its own physical slot. A change of controller or a copy effect
cannot transfer the designation. The identity used to produce mana comes from
the starting card's frozen Oracle facts, including other faces and symbols in
rules text. Ordinary games have no commanders.
To register private outside pools too, use
`new_with_outside_and_commanders(config, outside, commanders, invite_companions)`
on either type. Passing `true` invites companion declarations before shuffling.
Cards outside the game do not count toward the unique main-deck copy.
Python accepts the same pair in seat order, for example
`Game(decks, deck_rules="Freeform", commanders=["Glissa Sunslayer", None])`,
with optional `outside` and `companions` arguments.

This setup tests commander-dependent effects with Freeform's shuffled decks,
ordinary life totals and starting zones. It does not implement the Commander
or Brawl formats, commander tax, command-zone casting or commander damage.

## One decision

This example takes a hypothesis from a sampler. The revision and actor remain
bound to the position while the caller evaluates candidate actions.

```rust
use rustmage::{Action, Hypothesis, SearchGame, SearchPosition};

fn try_move(
    root: &SearchPosition,
    proposal: Hypothesis,
    simulation_seed: u64,
    action: Action,
) -> Result<SearchGame, Box<dyn std::error::Error>> {
    let mut branch = SearchGame::from_hypothesis(root, proposal, simulation_seed)?;
    branch.apply_at(root, action)?;
    Ok(branch)
}
```

1. The host calls `host.search_position(actor, revision)` once. A controlled
   player can have a different decision maker from the owner of the resources.
   Use the external actor. The controller can see a controlled hand while the
   owner's outside pool stays private.
2. Sample a compatible deal and path. Clone each accepted world to compare
   alternatives. The caller chooses its search policy, budget and how to sample
   hidden information. Being forced to take one move still permits a fork.
3. At the next decision, request another position on the branch for its new
   actor. Use `apply` for raw values or `apply_index` for an indexed move. The
   ordered menu can represent only part of a numeric domain. A payment can fit
   an immediate mana cost yet prevent a parent spell from being paid. Always
   validate a proposed raw payment by applying it on the simulated branch.
4. Submit the chosen raw action with `host.apply_at(&root, action)`. It rechecks
   actor, revision and evidence. Restoring a `SearchSnapshot` also restores the
   evidence and advances the revision, invalidating old submissions and indices.
   Rejected actions leave the history unchanged.

## Completing a world

`SEARCH_POSITION_VERSION` identifies this in-process contract. Each frame exposes
the engine's serialized observation, with revision normalized to zero. On that
seat's turns it also contains the full serialized legal action space, including
numeric domains. Past frames include only the viewer's own actions. The last
frame is unanswered. `history_len()` counts completed actions independently of
the revision. A private choice can be visible to its owner alone even if the
other player observes that a decision occurred.

- `Hypothesis::new(decks, history_seed, opponent_actions)` takes synthetic
  physical slots, independent historical randomness and proposed actions for
  the other decision maker, in chronological order. Slot IDs start at zero for
  P0, followed by P1's slots. The viewer's registered main is a sorted multiset.
  Respect observed identities and references across all frames, including
  cards seen earlier that are hidden again.
- `with_outside` supplies the proposed registered pools before any admissions.
  Use the viewer's actual authorized pool and the correct registration mode.
  An active or previously declined outside choice is replayed normally. An
  allocated but idle outside record has no special rejection rule.
- `with_opening_order` specifies each seat's local slot permutation, bottom
  to top. Omit it while companion declarations still precede the opening deal.
  `with_shuffles` uses absolute physical IDs for historical shuffles,
  excluding held cards. Each order must match the exact cards at that event.
  Only shuffles of at least two cards count. The simulation seed governs future
  draws from newly shuffled libraries, dice and other chance events. Use
  `with_history_seed(frame, seed)` for previous simulation boundaries.
- `infer_opponent_actions()` explores indexed moves in engine order, with a
  default limit of 100,000 attempts. `with_inference_limit` sets an explicit
  bound. Pass moves directly to select a particular history or represent a raw
  value absent from the menu. Inference can be expensive and can fail.

Replay starts from a fresh setup and checks the seat's evidence at **every**
step. The engine rebuilds interrupted programs, cost receipts, links, tokens,
copied faces, observer knowledge and checkpoints by actually playing the moves.
The current evidence is checked again after switching streams. A suspended
replacement replays chance before the choice on the historical stream and
switches at the choice. A retained mana ability reuses the recorded shuffle
order, even between two reversal decisions. A spell cast from the library
returns above the shuffled cards and keeps any earlier top-card witnesses.

An impossible action or a mismatch with the viewer's evidence returns
`ForkError::IncompatibleHistory` with a frame number. Registration, invalid
orders and inference exhaustion have separate errors. A rejected proposal
does not disable later search. Supply a new proposal if the old one stops
matching. The API guarantees construction given a compatible completion. It
cannot guarantee that a particular model will find one.

## Reusing a sampled history

Keep one `SearchReplay` per viewer and sampled history. Build it with
`SearchReplay::new(&root, proposal)` and call `fork(seed)` for independent
simulations. At the same seat's next decision, call
`advance(&next_root, proposed_opponent_moves)` with only the intervening
opponent moves, including forced moves. Own actions come from the position.

The cache checks registration and the entire shared prefix before replaying
the suffix. Its history stream is independent of all rollout seeds. A changed
earlier choice, rewind or failed advance leaves the old cache usable. Start
again from a fresh hypothesis for another history or different chance inputs.
A cold import replays all actions. A warm advance compares the prefix and
replays only new actions. Comparing the prefix and appending to a shared
history still take linear time in the number of frames. Snapshot and fork
clones share recorded frames.

## Maintaining coverage

[`DecisionKind`](../crates/engine/src/engine_decision_kind.rs) is a trusted
diagnostic. Its exhaustive match names every field of each nonterminal
`Pending` variant. Keep the kind out of player-facing features because it can
identify a concealed choice. The [audit registry](../tests/decision_fork_audit/main.rs)
assigns each kind to a test family. [Record checks](../tests/decision_fork_audit/layout.rs)
require review of fields in `State` and the listed continuation records.

- For a new choice, drive a small deterministic deal to it and answer it in
  the owning audit family. A new form of an existing choice can use the same
  family. Include forced steps and changes of actor. The tests use real deals
  with printed cards and scoped typed rules for mechanics that need a specific
  interaction.
- For a new private fact, test two different underlying matches with equal
  evidence for the viewer. For a new undo point or chance source, exercise it
  across a fork and restore. Update stream switching wherever an earlier state
  can be restored. Ordinary fields are rebuilt by playing the proposed history.
- Cards that reuse existing mechanics need their usual gameplay regressions.
  The common audit already covers the underlying decision.

## Checking a change

Run the registry and all its scenario families together. A missing kind fails
the registry. A family fails if it never actually continues a required kind.
Each indexed step checks a fresh import and a cached one, answers the choice,
compares the result with independent play, tests sibling isolation and restore,
and forks the successor if the game continues. Separate raw probes check both
legal values outside the menu and nearby rejected actions.

```sh
python3 scripts/resource_guard.py -- cargo test --profile focus --test decision_fork_audit -- --nocapture
python3 scripts/resource_guard.py -- cargo test --profile focus --test bug_regressions --test afr_card_scenarios --test tdm_rules_scenarios --test tla_scenarios
RUSTMAGE_VERIFY_ALL_FORKS=1 RUSTMAGE_TDM_EVIDENCE_DIR="$HOME/.cache/rustmage-forks" \
  python3 scripts/resource_guard.py -- cargo test --test iko_complete_games
```

The optional [complete-game check](../tests/support/complete_games.rs) covers
every action, even passes. It first checks exact branches in the original game.
It then uses the fixed test deal and script as an offline proposal for each
seat, independently replays the game, and compares continuations with matching
simulation randomness. Check each journal's length against both the sum of
`forked_decisions` and the sum of `recorded_forks_by_seat`. Never supply a
live deal seed or private journal to a search policy.

To run all 368 scheduled games that use this helper in one guarded invocation,
select the 15 corresponding suites together.

```sh
set --
for set_code in afr bro dmu iko khm m21 mid mom neo one snc stx thb vow znr
do
  set -- "$@" --test "${set_code}_complete_games"
done
RUSTMAGE_VERIFY_ALL_FORKS=1 RUSTMAGE_TDM_EVIDENCE_DIR="$HOME/.cache/rustmage-forks" \
  python3 scripts/resource_guard.py -- cargo test --no-fail-fast "$@"
```

## Measuring cost

```sh
python3 scripts/resource_guard.py -- cargo run --release --bin benchmark -- --decision-forks 3 --details
RUSTMAGE_FORK_TIMINGS=1 python3 scripts/resource_guard.py -- cargo test --release --test decision_fork_audit -- --nocapture
```

The [benchmark](../src/bin/support/decision_forks.rs) runs fixed scripts for
both outside spells with empty pools and the Standard smoke decks. Each
decision must have identical cold and cached worlds. Both import paths use a
known synthetic proposal. The benchmark reports cold proposal preparation as
`fixture_completion`. The cached path includes its own suffix preparation in
`replay_update`. In search it scores up to two non-concession candidates on two
future streams with one smoke-policy reply where possible. The host always
plays the scripted move. Search time includes projection, preparation, updating
the cached history, forking and scoring. It excludes the comparison import,
assertions and host dispatch. The throughput counts candidate rollouts.
A second unrecorded game times plain `Game::clone()` and raw dispatch on a
trusted copy at each revision. Those copies never enter the simulations.

Omit `--details` for one JSON summary per game type. With details, per-decision
records include the kind, actor, revision and timings in nanoseconds. For the
wider audit, extract the JSON after `fork-timing ` from test output. It covers
all decision kinds with scripted dispatch in place of candidate scoring.
`Game::state_bytes()` estimates the logical rules state. Recorded view bytes
measure serialized histories for both seats and exclude allocator overhead,
typed actions and registrations. Clones share existing frames. Their marginal
memory cost depends on which shared buffers change.
