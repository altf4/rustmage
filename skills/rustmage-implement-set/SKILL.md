---
name: rustmage-implement-set
description: Implement complete Magic card batches in rustmage using directly authored typed Rust definitions, shared engine mechanics, source provenance and rules tests. Use for adding a set or expanding Standard coverage.
---

Implement whole cards for rustmage's deterministic in-process RL/MCTS library.
Read the checkout's `AGENTS.md` for current interfaces and validation commands.
Resolve repository paths from the active checkout. Locate XMage through
`RUSTMAGE_XMAGE_SOURCE`, or use a sibling `mage`
checkout; the shared source resolver also handles linked Git worktrees.

## Audit and finish the engine before authoring cards

Use the workspace boundary deliberately: `crates/engine/` contains shared rules
and state; `src/card_definitions/<set>/` compiles through a separate generated set
crate; integration tests link those libraries. Users still depend only on
`rustmage`. Follow the active checkout's Cargo targets and validation runner.
Cache reuse across these packages requires the workspace split. Keep card
behavior and catalogue/name tables in their own packages.

When a mechanic adds legal choices, extend the shared traversal behind
`Game::visit_actions`. Keep the large `visit_unfiltered_actions` visitor
non-generic (`&mut dyn FnMut(Action) -> bool`) so listing, raw legality checks
and indexed lookup compile one generator. Keep funding filters in the wrapper.
Preserve action order and stop as soon as the visitor returns `true`. An owned
branch must resolve the same choice by index as by raw action.

Before starting a set, pull the latest `main` from the remote and base the set
branch on that revision. Inspect active branches, issues and open PRs. Read the
whole selected set's Oracle/XMage evidence before beginning card implementation.
Map every printed obligation to existing engine support or a concrete engine
change: typed instructions, costs, targets, modes, keywords, triggers, replacements,
faces/tokens, legality/privacy, queued state, rollback and necessary performance
improvements. Include interactions between the set's mechanics in this audit.
Record the complete dependency list in the set's tracking issue; prioritize shared
work that unlocks multiple cards. A missing engine feature is a blocker, not a
reason to begin a partial card definition.

Implement **all identified engine fixes and improvements first**. Finish their
focused rules/contract tests and required reviews on the set branch before
starting the card-authoring phase. Keep unrelated prepared cards parked. Include
these engine commits in the single completed-set PR. A core rule is finished when
its meaningful interaction tests pass and it is reviewed, not when a happy path
compiles. Catalogue registration alone does not complete a card.

Then prepare the set's metadata/linkage, regenerate it with
`python3 scripts/link_catalogue.py`, and warm the engine with the same profile,
feature set and guarded Cargo target that card tests will use. Freeze that engine
baseline while implementing the set's typed card files and tests. Ordinary card,
provenance, admission and name-metadata changes should rebuild the relevant set,
assembly and test target while reusing the engine. Never add generated per-card
IDs, admission arrays or new card-specific branches to the engine merely to wire
up a definition. Check Cargo freshness records when this reuse is uncertain.

If card authoring reveals a missed engine dependency, record it and return to the
engine phase. Finish, validate and review the shared fix, then rewarm the cache
before resuming dependent cards. Continue independent batches in isolated
worktrees. Keep speculative engine changes separate from card batches and keep
the all-Standard goal open.

## Keep every legality check and auto-tap request linear

During the engine audit, trace each new rule from raw validation, the indexed
menu and the auto-tapper through all callbacks it can reach. Require worst-case
linear time in the input for each check and for the entire auto-tap request,
including failure, preview, recorded evidence and rollback. A menu may also
scale with the choices it emits. No recursive search, permutations, subset
enumeration, simulation of possible futures, or unbounded retry loops. Count
indirect scans such as one walk over every permanent per candidate. Index once,
use a fixed-size domain, or leave the sequence to the player.

Offer ordinary spells and activated abilities with an empty pool when simple
sources suffice. Classify the cost by what it does. Tapping the source,
paying life and sacrificing the source itself are simple. A trigger can fire.
Check timing, prohibitions and the availability of legal targets. Let the
player choose the targets, then allow auto-tap to pay the locked cost.
A targeted effect does not itself complicate the activation cost.

Only count independent mana sources. If producing mana requires another
object to be tapped or sacrificed, a card to be exiled or an intervening
choice, the player must activate that source before declaring the play.
Keep these activations available at priority. Require explicit review of
new cost and output variants before including them in automatic payment.
Check that combining sources preserves their outputs. If one leaving would
change another, require manual preparation for that interaction. Reserve
all life costs together. Resolve life gain or damage from a mana ability
at priority before relying on the resulting life total.

Document the bound, test an adversarial success and failure with deterministic
work counts, and test the manual route through play. Include combat, targeting,
activated abilities, additional costs and other decisions in this review.
At a fixed limit, check both the last supported case and the next one.
Keep the player's complete declaration separate from the bounded alternatives
used to check it. Preserve mandatory choices and proven requirements.
Register new card-specific priority actions in `Game::priority_card`.
Narrow permission visitors before the card loop too. Test a direct action on
an unrelated object while scaling both granting sources and eligible cards.
Exercise the same proposed object through a raw move, indexed play and replay.

Keep new public queries within `Game::check_work`. Use `legality_work::Rows`
or `SharedVec` for variable-length tables in state and selections, including
nested fields in structs and enum variants, mana projections and temporary
ability or dependency tables. Separate checks for the presence of an ability
from listing every instance. Index inactive links as well as live grants. Charge
borrowed lists in public records explicitly with `legality_work::rows`.
Index repeated lookups once per visit by exact object or ability.
For simultaneous entries, retain a mandatory offer with its pending batch.
Do not recompute a projection per entrant for menus, raw checks or hints.
Test the deciding player's view, the other view and restoration.
Build candidate lists in the player view from the menu rows already checked.
Do not rerun funding for each label or expose choices past a work limit.
Check public and private views, including a player under another's control.
Preserve menu order. Include temporary vectors
and borrowed slices when counting work. Charge scans and products before
doing the work. Use `legality_work::table` to reserve the cost of initializing
scratch space. A point read must stay constant time.
The source audit cannot establish that an unmetered callback is linear.
Test the raw action when indexed suggestions run out and replay every
recommended tap as an ordinary action on an independent branch.
Follow [the legality contract](../../docs/legality.md) and the scaling tests in
the testing reference before declaring a shared mechanic complete.

## Check the cost of global static abilities

Trace a whole board query before copying an existing card. A filter called
for each recipient that scans all attackers turns a simple haste grant into
quadratic work. Repeating that evaluation for each combatant compounds it.

- Use the narrowest fragment that expresses the rule. For creatures you
  control, use `KeywordGrant::matching` or `CreatureGroupBonus` with
  `CreatureFilter::YOURS`. Preserve “other”, controller, mode, timing and
  ability group. For an artifact **and** creature grant, add
  `required_kinds: ARTIFACT_KIND` to that creature filter, as on
  [Command Subadjunct](../../src/card_definitions/trk/command_subadjunct.rs).
  `KeywordGrant::controlled` accepts any of the listed permanent types.
- Resolve attack status and subtypes only when the filter needs them. Share
  one recipient's facts across subtype alternatives. Check a self-only
  effect on its source. Evaluate a provider's threshold once per unchanged
  query. Keep recipient-dependent counts separate and scope reuse to the
  exact source incarnation, layer and board or payment projection.
- For a new or changed shared path, follow the
  [large-board checks](references/testing-strategy.md#test-global-static-abilities).
  Reuse that proof for other cards taking the same path.

## Select complete-card work

Complete one full set at a time. Foundations (FDN) is the first milestone; finish
it before selecting the next set. Freeze full set membership by Oracle identity,
including reprints and starter products, and count cosmetic printings once. Source
file ownership by set is separate from membership: a reprint shares one behavior.
Use `data/sets/<code>.json` and `python3 -m scripts.set_status <CODE>` to track the
full denominator and gated cards. Do not choose a draft subset or a small bonus
product to make a full set appear complete. Within the selected set, rank batches
by whole cards unlocked per shared mechanic. Keep merged, candidate, gated and
independently verified counts separate. Existing admission flags also require
rules evidence before declaring set acceptance.
Read each card's full Oracle body, faces and authoritative rulings where needed,
plus the complete XMage class and referenced reusable abilities/effects/costs.
Treat XMage as executable evidence; resolve discrepancies using authoritative
rules and Oracle rather than copying a Java bug. Record exact source revisions,
paths/hashes and Oracle facts through the repository's provenance tooling.

Before implementation, enumerate every obligation: modes and additional costs,
optional choices, targets and restrictions, triggers, static effects, replacement
rules, alternate faces and tokens. A card with any unimplemented obligation stays
gated. For a whole set, maintain an issue listing complete cards and concrete
remaining engine blockers; do not equate catalogue metadata with support.

## Find a rules match before writing each card

**Correctness comes first.** During the set audit, search across sets for
cards with the same effect or decision. Try a distinctive Oracle phrase,
then search `src/card_definitions/` and `tests/` for the mechanic or typed
effect. Look for matches at the ability level even if the rest of the cards
differ.

Read the closest implementations and their tests. Compare both cards' full
rules, including costs, timing, who chooses, legal targets, zones, duration
and wording such as “another” or “one or more”. Copy and adapt the verified
parts of the closest Rust implementation. Keep the new card's own provenance.
If an existing pattern misses a rule, fix the shared behavior or implement
the difference explicitly.

Test the shared behavior and a case that distinguishes the cards. For
example, New Horizons and Grafted Growth grant the same mana ability to a
land. Only Grafted Growth can put its counter on a noncreature Vehicle.
The [cross-set examples](../../docs/card-implementation-patterns.md) show
how to find related cards and preserve differences in their rules.

## Author ordinary typed Rust

Author independently editable definitions in `src/card_definitions/<set_code>/` with
their provenance records, following current checked examples. Reuse typed
instructions, targets, costs and shared rules machinery. Add a generic mechanic
when it serves a real shared rule; a small bespoke typed effect is appropriate
for a unique card. No English parser, deterministic translator, new behavior DSL
or LLM participates in gameplay. Do not reintroduce the removed compiler.

Keep immutable card definitions shared and game state owned. Preserve legality,
hidden-information boundaries, deterministic random state, transactional errors,
queued/LKI behavior and complete snapshots/branch/restore. Check affected layer,
controller, zone and object-incarnation semantics rather than assuming a copied
instruction handles them.

## Parallel ownership and integration

Use a GitHub tracking issue and isolated worktrees during implementation. Create
exactly one PR for the selected set, only after the entire set passes full-set
acceptance. Do not open draft, partial-batch, or intermediate shared-mechanic PRs
for that set work. The completed-set PR must include an update to the card
progress tracker in `README.md`, reflecting the final verified supported-card
counts and set completion status.

Assign one validation owner and one owner per shared mechanic. Give agents
disjoint card and scenario files within the set's existing suites. The integrator
registers each new scenario module once in its suite. Keep `autotests = false`
and add a Cargo test target only for a new suite or a separately run workload
such as complete games. While a guarded build runs on
the frozen integration checkout, agents prepare scenarios and review code in
isolated worktrees. After the engine checkpoint, they also author independent
batches. Queue commits and integrate them once the running job terminates.
State each batch's base revision, source pins, dependencies and ownership. The
integrator regenerates module links and catalogue artifacts. Keep the linker
metadata-only. Use current centralized schema expectations and change a wire
schema only for an actual wire change.

## Plan tests and separate authoring from acceptance

Before writing tests or selecting validation commands, read
[references/testing-strategy.md](references/testing-strategy.md). Map each printed
obligation to an independent outcome assertion or an applicable existing shared
proof. Use small deterministic scenarios, table cases for genuinely shared rules,
and representative engine-contract roots. Every changed card still needs evidence
that its own definition wires the printed behavior correctly. Exercise legality,
privacy, transactional failure and owned raw/index branching/restore where affected;
do not repeat every shared contract at every action of every card.

Run Rust builds only when needed for a focused investigation, rules validation
or a required acceptance check. Reuse warm compiler outputs through full
acceptance. The validator uses `CARGO_TARGET_DIR` or a stable worktree cache by
default. Pass `--target-dir` to share the focused authoring target. Every run
still gets separate reports and immutable library copies. On older checkouts,
inspect target and cleanup behavior and fix forced fresh targets before routine
set work. Do not run `cargo clean` between card batches. Build cold only when the
required work cannot reuse a compatible cache. Reserve `--fresh` for checks
that require a clean target.

Choose validation by changed behavior and integration state.

- **Author loop.** Run focused rules tests and affected regressions for each
  coherent card family or mechanic. Use the test profile and select the scenario
  by module name or case filter. Batch related suites under the same guard.
- **Shared-rule checkpoint.** Test the mechanic and its affected consumers/contracts
  before expanding dependent card work. Broaden to native assurance when impact is
  wide or uncertain. Finish the core implementation's acceptance and reviews on
  the set branch before expanding dependent work, as required above.
- **Completed-set PR acceptance.** Start nonauthor rules review during focused
  runs. Assemble the set and README tracker, regenerate links, and refresh and
  check affected execution-input manifests, including Tarkir's via
  `scripts/tdm_execution_inputs.py`. Run focused regressions for affected sets.
  If a change touches test-only features or production-only code paths, an early
  check can catch errors before full acceptance. Use the same Cargo target for
  `python3 scripts/resource_guard.py -- cargo check --release -p rustmage --lib --bin benchmark`.
  For ordinary card changes, let acceptance build the production targets once.
  Freeze the candidate and run `python3 scripts/validate.py --release --python smoke`
  with the verified reusable target and checkout-specific checks before opening
  the PR. Batch related fixes, verify them with focused tests, and repeat full
  acceptance for changed executable inputs. Reuse passing reports for matching
  frozen inputs.
- **Set acceptance.** Retain the complete-set game and interaction requirements
  below. Focused author checks never establish full-set acceptance.
- **GitHub CI.** Use `python3 scripts/validate.py --test-artifacts --python smoke`.
  CI checks core and funding without test support in a separate step.
  To reproduce that phase after changing a shared type, use
  `python3 scripts/resource_guard.py -- cargo check --locked -p rustmage-funding --lib`.
  Run native simulation, Standard gameplay and Python smoke using the artifacts
  from native assurance. Reserve release builds and ThinLTO for local production
  checks such as completed-set acceptance. Keep the existing Cargo profiles.

Run Cargo through `python3 scripts/resource_guard.py -- cargo ...`. The
validation runners enter it automatically. Preserve its single build/test
concurrency and 6 GiB limit. Keep logs and reports under `~/.cache`. Separate
build-slot wait, compilation, test execution and benchmark time. Diagnose slow
focused runs from their own logs.
After an ordinary assertion failure, collect remaining failures from the same
compiled binaries where practical. Keep the failing result and enforce the
guard and existing timeouts. When proposing a build optimization, use the
before/after comparison in the testing reference.

Keep execution inputs fixed until their consuming job terminates. Poll the same
running process after observation timeouts. Follow the checkout's `AGENTS.md`
build storage and cleanup rules. Remove disposable targets and scratch files
in `/tmp` or elsewhere as soon as the last consumer exits, even if the run
fails or is cancelled. Reuse the worktree's development cache
through authoring, review fixes and acceptance, then reclaim its private cache
when retiring the worktree. Keep newly published libraries in immutable per-run
paths, separate from mutable compiler outputs. Never delete active outputs or
overwrite/delete required shared libraries at their exact paths/hashes. Preserve
useful work and reuse provenance/validation reports.

Obtain two independent nonauthor subagent reviews of the final published PR
head, covering complete translations and affected shared rules. A reviewer must
not count its own authored changes as independently reviewed. Address findings,
refresh reviews when substantive changes invalidate them, then integrate.

Report merged complete supported cards, shared mechanics unlocked, remaining
blockers, and measured card implementation throughput with elapsed interval and
scope. Include focused/full validation counts and measured wait/build/test time
so repeated acceptance builds are visible. Label simulation benchmarks by workload;
do not extrapolate a small Freeform smoke benchmark into all-Standard performance.
For set acceptance, require every printed obligation of every member card to be
implemented and tested, plus complete games with set-only legal decks. Exercise
all colors and the set's mechanics, interactions, legal choices and terminal
outcomes; retain deterministic replay and owned search checks. A smoke deck or
coverage manifest alone cannot certify a set. Record remaining obligations and
game coverage in its tracking issue. Only after full-set acceptance, use this
skill again to select the next full set by existing coverage and reusable
mechanics. Keep the all-Standard goal active throughout those milestones.
