# Rustmage implementation

The goal is complete Standard gameplay in a fast deterministic in-process library,
with legal actions, hidden information and efficient owned branching/rollback.
Catalogue entries or partial card implementations do not satisfy it.

## Everyday bug fixes and features

- Search the existing tests for the behavior and the nearest shared fixture.
  If a case already exposes the bug, use it. If existing assertions miss it,
  extend a related assertion or table row, or add a small deterministic
  case that fails for the reported reason. For a feature, cover its new observable
  behavior. Add branch, privacy or rollback cases when those contracts change.
- Put ordinary Rust regressions in the owning rules or set suite. Use
  `bug_regressions` for cross-set bugs without a closer home. A new `#[test]`
  in an existing module shares its executable. If a new scenario file is needed,
  declare it once with `mod <file_stem>;` in the suite entry point. Reserve new
  Cargo test targets for distinct suites or independently run workloads.
- During a fix, select **both** the suite and case. Confirm the reproducer fails
  on the original code and passes with the fix. An existing failure report for
  the same case and inputs can supply the first result. Confirm the named test ran.
  This example selects one draw-replacement regression.

  ```sh
  python3 scripts/resource_guard.py -- cargo test --test bug_regressions bug_hunt_archaic_draw::archaic_discards_after_its_draw_replacement_choice -- --exact
  ```

  A case filter alone can still build every integration target. Keep the same
  worktree, Cargo target directory, test profile and features for both runs.
  For short engine regressions, use `cargo test --profile focus` through the
  same guard on both runs. Use the ordinary test profile for complete games
  and longer simulations. The focus profile trades runtime speed for build time.
  Let the focused test command build what it needs. A separate preliminary
  `cargo build` or `cargo check` adds another pass. After the fix, drop the case
  filter to run the rest of the already linked suite. For shared-engine changes,
  run the affected suites together. Batch related edits before broad validation
  and let CI cover the full test profile on the PR.
  Use release locally when the change needs production behavior or speed
  measurements. For script-only or documentation changes, start with the
  corresponding script tests or documentation checks.

## Build storage and cleanup

- Reuse the guard's warm Cargo target for routine work. Reserve
  `python3 scripts/validate.py --fresh` for intentional clean builds. The validator
  cleans its own fresh target. The guard leaves custom targets in place.
- You can use `/tmp` for disposable targets and scratch files, including on
  `tmpfs`, where leftovers consume RAM or swap. When a build, test or review
  needs scratch space, create a private directory for that run and register
  cleanup immediately with a `finally` block or shell exit trap.
- Keep inputs fixed until all consumers exit, including tests and benchmarks.
  Poll the same job after an observation timeout. Never delete active outputs.
  On success, failure or cancellation, remove the run's disposable targets,
  temporary source copies and scratch files as soon as the last consumer exits.
  Verify cleanup before finishing. If blocked, report what remains and why.
- Remove only your own disposable files. Never sweep `/tmp` or use `cargo clean`
  for routine cleanup. Preserve warm caches, logs, reports, useful uncommitted
  work and required shared libraries at their exact paths and hashes.

## Card implementation and repository checks

- Author new card behavior directly in `src/card_definitions/<set>/<slug>.rs`, with its
  paired provenance JSON. Read the complete XMage implementation and Oracle body.
  Reuse typed effects/targets/costs; add generic or bespoke Rust effects as useful.
  Do not require new English-parser productions or a translation framework.
- The English compiler is removed. Preserve working typed behavior. Mark a definition complete only after every
  printed obligation works. No LLM participates during gameplay.
- Use disjoint card files and isolated worktrees for parallel authors. Regenerate
  catalogue/module-link artifacts at integration. Avoid manual generated edits.
- Keep the Cargo boundaries: shared rules/state in `crates/engine/`, authored
  card files in `src/card_definitions/<set>/` compiled by generated per-set crates,
  and scenario modules grouped by set or rules family. Register each new scenario
  file once in its suite and keep Cargo test autodiscovery disabled. Consumers declare only
  `rustmage`; ship one native library. Never add card definitions or mutable
  catalogue/name/admission data to the engine's compilation.
- Set crates depend on `rustmage-card-types` for typed rules and shared values.
  Its [crate root](crates/engine/card-types/src/lib.rs) owns the existing
  `crates/engine/src/cards.rs` source. Keep gameplay, state-dependent methods
  and the planner interface in `rustmage-core` so runtime edits leave sets fresh.
- Keep the action vocabulary and its JSON decoder in `crates/engine/actions/`.
  Keep action generation, validation and state-dependent helpers in core.
  `rustmage-catalogue` compiles the generated tables in `src/generated/catalogue.rs`
  independently of core. Regenerate the catalogue crate's dependencies and
  assembly links with `python3 scripts/link_catalogue.py`.
- Keep mana allocation and payment algorithms in `crates/engine/funding/`.
  The planner depends on core's borrowed queries. Only the top-level library
  links the implementation, so edits to the planner leave core and sets fresh.
- Keep each legality check and the entire auto-tap request worst-case linear,
  including raw validation, failed proposals, projections and helper callbacks.
  Menu generation can additionally scale with emitted choices. Never search
  recursively or enumerate alternative sequences. Offer ordinary spells and
  activations from an empty pool when simple sources suffice. Tapping the
  source, paying life and sacrificing the source itself are simple costs.
  Triggers may fire. Let the player choose targets, then allow automatic
  payment. Require complex mana in the pool before declaration.
  Read [the legality contract](docs/legality.md) and add deterministic scaling
  checks for new paths, including combat and non-mana decisions.
  Enter `Game::check_work` at new public query boundaries. Charge growing
  inner scans and products **before** doing the work. Use `legality_work::Rows`
  or `SharedVec` in nested state and selection records too. Index repeated
  lookups once per visit. Use `legality_work::table` to charge temporary
  tables before initializing them. Include histories and borrowed slices
  in the review, even when the result is empty. Extend the source
  audit in `crates/test-access/tests/legality.rs` for new query paths.
  The allowance is a backstop. Document the bound for loops it cannot see.
- Extend the shared legal-action generator in `Game::visit_unfiltered_actions`.
  Keep its callback non-generic so listing, legality checks and indexed lookup
  share one compiled traversal. Preserve emission order and early exit.
- For a new player decision or a new form of an existing decision, extend the
  [fork audit](tests/decision_fork_audit/main.rs). Reach the choice through
  play, including forced steps, and continue it in a reconstructed world.
  Register new `Pending` variants in `engine_decision_kind.rs` and the audit.
  Classify new state and checkpoint fields in the audit's `layout.rs`.
  If a mechanic changes visibility, randomness or rollback, test the relevant
  [player evidence and checkpoints](docs/decision-forks.md) too. Cards that
  reuse unchanged decisions can rely on the shared fork coverage.
- Before implementing a set, audit all its cards and identify every engine fix,
  shared mechanic and necessary engine improvement. Implement, test and review
  those changes first; then regenerate linkage, warm a stable guarded test cache,
  and implement cards against that engine. Return to the engine phase when a
  missed dependency appears, then revalidate and rewarm before dependent cards.
- Use GitHub issues and PRs. Require two independent nonauthor reviews of the final
  published batch, excluding reviewers' authored ancestors.
- Test actual rules interactions, legality/privacy, transactional failures and
  owned raw/index branch/restore. Prefer existing scenario helpers over new bots;
  do not require parser mutation suites for authored Rust cards.
- For local set acceptance, run `python3 scripts/link_catalogue.py` and
  `python3 scripts/validate.py --release --python smoke`. GitHub CI uses
  `python3 scripts/validate.py --test-artifacts --python smoke` so simulation,
  Standard gameplay and Python reuse the native test build.
- Report complete supported cards, shared mechanics, remaining blockers and
  measured implementation/simulation throughput. Keep the full goal open until
  entire-pool behavior, interactions and performance are verified.

- Resource safety: run Cargo through `python3 scripts/resource_guard.py -- cargo ...`.
  Routine validation enters this runner automatically. It enforces one build
  across worktrees and one Cargo job/test thread. Linux with a user systemd manager
  uses a shared hard 6 GiB memory cgroup (including orphaned units). macOS, Windows,
  and Linux without systemd use a supervised 6 GiB aggregate RSS threshold;
  this sampled budget can overshoot and is not a kernel allocation cap. Install
  `scripts/requirements-build.txt` for that backend. Reports identify the backend
  and limit semantics. Raw Cargo compilation from a checkout fails closed. Cargo invoked from an
  unrelated cwd with --manifest-path must still use the runner.
  Do not bypass the wrapper, raise the memory cap or launch unmanaged builds.
  Keep logs/reports under ~/.cache so reboot does not erase failure evidence.

- Do not deliberately trigger the OOM killer in routine tests. Even a tiny contained
  cgroup kill can cause disruptive desktop memory warnings. Verify configured
  limits and fail-closed enforcement without killing an allocation probe.
