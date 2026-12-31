# Rustmage

Rustmage is a Magic: The Gathering rules engine written in Rust. 
It aims to be an extremely efficient rules enforcement engine that runs in the 
same process as your application. Rustmage is not a server, but you could make
one using it!

A program creates a game, reads a player's observation, and chooses an action.
Rustmage enforces the rules, resolves the consequences, and advances to the next
decision. Each player's observation contains the information available to that
player. A fixed random seed and the same sequence of decisions reproduce the
same game.

Search algorithms can save a position, create independent branches, explore
possible continuations, and restore an earlier state. Branches share memory
where possible while keeping their changes isolated. This makes branching and
rollback central parts of the engine, supporting workloads such as Monte Carlo
tree search.

For simulations from a player's knowledge, start with [`SearchGame`](docs/decision-forks.md).
It records each seat's evidence and checks hypothetical games at any player
decision. Exact copies of a live `Game` contain both players' secrets.

The [legal menu](docs/legality.md) counts ordinary sources even with an
empty mana pool. A player with an untapped Island can choose Opt directly.
After the player chooses modes, targets and X, both `Game` and `SearchGame`
can [tap sources and pay](docs/auto-tap.md) in one call. If an ability
needs a separate decision to produce the mana, use it before declaring
the spell or activation.

For a source such as Unclaimed Territory, call
[`entry.deck_mana_types(main.iter().copied())`](crates/engine/src/engine_entry_choices.rs)
on the observation's `entry_value` with the acting player's main deck.
It returns matching printed creature types in prompt order. The full legal
menu stays available, including when the query returns no matches.

The engine is available through a native Rust API and in-process Python bindings.
Your application supplies the bot, learning algorithm, and reward function;
Rustmage supplies the game rules and state transitions.

Card behavior is authored in Rust and organized by set. Each definition
combines shared abilities, effects, targets and costs. Use a custom effect
when the printed rules require one. The
[card implementation guide](docs/card-implementation-patterns.md) compares
cards across sets and shows where to preserve differences in timing, targets
and player choices.

The Cargo workspace compiles gameplay, actions, the mana planner, card types,
set definitions and catalogue tables separately. Applications use one `rustmage` dependency.
See the repository's [authoring and validation instructions](AGENTS.md).

For a bug fix or feature, follow the [focused development workflow](AGENTS.md#everyday-bug-fixes-and-features).
Card and rules scenarios keep their source paths under `tests/`. Declare each
new scenario module in its set or rules suite so Cargo links it with the other
scenarios. The native test runner accepts individual scenario names via
`--test-target`. For example, to run the Bloomburrow food-layer tests directly
with Cargo, use `python3 scripts/resource_guard.py -- cargo test --test blb_scenarios blb_food_layers_engine::`.

### Short engine regressions

Use the `focus` profile for short edit/test cycles. For example, run a single
mana payment regression with

```sh
python3 scripts/resource_guard.py -- cargo test --profile focus --test thb_rules_scenarios devotion_mana::filters_cannot_use_one_land_for_two_missing_symbols -- --exact
```

The profile disables optimization for the engine, actions, card types and planner. Its initial build
uses a separate target subdirectory. Keep the same profile for both sides of a
fix. Use the normal test profile for complete games and the release profile for
speed measurements.

### What rebuilds after an edit

The runtime and each set depend independently on
[`rustmage-card-types`](crates/engine/card-types/src/lib.rs). It owns the
shared vocabulary in [cards.rs](crates/engine/src/cards.rs), including
`Card`, `Instruction` and typed costs. [`rustmage-actions`](crates/engine/actions/src/lib.rs)
owns the action enum, payload types and JSON decoder. The engine generates and
validates legal actions. [`rustmage-catalogue`](crates/catalogue/src/lib.rs)
compiles the generated tables from the set crates. The top-level library
links the immutable catalogue and the planner separately.

| Changed source | Expected rebuild with a warm target |
| --- | --- |
| Gameplay in `rustmage-core` | Core, planner and downstream targets. Actions, catalogue and all sets stay fresh. |
| Action definitions or decoder | Actions, core, planner and downstream targets. Catalogue and all sets stay fresh. |
| Mana planner only | Planner and downstream targets. Core and all sets stay fresh. |
| One authored card | Its set, catalogue and downstream targets, assuming the shared vocabulary is unchanged. |
| Generated catalogue tables only | Catalogue and downstream targets. Core and all sets stay fresh. |
| Shared card types | Actions, core, planner, all sets, catalogue and downstream targets. |

The [mana planner](crates/engine/funding/src/lib.rs) owns allocation,
payment options and numeric bounds. The engine owns projected state, move
generation and the checks that accept a payment. The top-level library links
the planner through the [borrowed interface](crates/engine/src/engine_funding_planner.rs).
Follow the [linear legality contract](docs/legality.md) for every new decision.
Add `--timings` to the Cargo test command to inspect which packages were rebuilt.

## Examples and bindings

- [Rust examples](examples/) show how to drive games and branch game state.
- [Python bindings](python/rustmage.py) expose the engine to Python applications.

To offer companion declarations before opening hands, use
`Game::new_with_companions(config, outside)` in Rust or pass both
`outside=...` and `companions=True` to the Python `Game` constructor.
Each player can decline or reveal an eligible companion. The existing outside
pool constructors skip declarations. The [Ikoria game tests](tests/iko_complete_games.rs)
exercise all ten companions with [set-only decks](data/decks/iko-set-only.json).

The [Theros Beyond Death games](tests/thb_complete_games.rs) use
[16 constructed decks](data/decks/thb-set-only.json) to exercise escape,
devotion, constellation and Saga chapters. Run all 32 games and their
deterministic replays with

```sh
python scripts/resource_guard.py -- cargo test --test thb_complete_games
```

[Throne of Eldraine](data/sets/eld.json) supports all **285 cards** across
397 printings, including the Planeswalker and Brawl deck cards. The
[card scenarios](tests/eld_card_scenarios/) cover 258 new cards, 27 reprints
and the 30 Adventure spells. Each Adventure and its permanent count as a
single card in a deck.

The [64 complete games](tests/eld_complete_games.rs) use
[32 constructed decks](data/decks/eld-set-only.json). Every Eldraine card
appears in a main deck. The games exercise Adventures, Food, adamant,
Knights, hybrid costs and the Castle lands. To run the games and their
deterministic replays, use

```sh
python3 scripts/resource_guard.py -- cargo test --test eld_complete_games
```

In Freeform, use `Game::new_with_commanders(config, [Some(card), None])`
or pass `commanders=["Syr Gwyn, Hero of Ashvale", None]` to Python’s `Game`
to designate a commander for one player. Each designated legendary card
must occur exactly once in its owner’s main deck. Its name is public and its
location follows the usual visibility rules. Command Tower, Arcane Signet
and Tome of Legends use the designation. Freeform keeps its usual starting
life totals and zones, with no Brawl deck restrictions.

## Build and run

Install Rust through rustup (the repository pins 1.98.0) and Python 3.10 or
newer. From the checkout root, with a Python virtual environment active, run

```sh
python -m pip install -r scripts/requirements-build.txt
python scripts/link_catalogue.py
```

**Panicking extraction methods.** The guarded build uses the pinned
Clippy driver for workspace crates during ordinary builds and checks. Calls to
`Option` or `Result` methods `unwrap`, `expect`, `unwrap_err` and `expect_err`
are compile errors, including in constant initializers. The rule covers all
production calls tracked in [#817](https://github.com/altf4/rustmage/issues/817).
Test harnesses, the test fixture macro and third-party dependencies are exempt.

When a required rules record is missing during an action, the engine returns
`Error::InvalidState` and restores the game and its revision. Call
`Game::try_legal_actions`, `Game::try_legal_action_space` or `Game::try_observe`
when a caller needs to distinguish a failed query from an empty menu or
unavailable detail. Search and protocol responses use these checked reads.

To see file and line diagnostics across independent crates, run

```sh
python scripts/resource_guard.py -- cargo check --workspace --keep-going --message-format=short
```

Cargo can check a dependent crate only after its dependencies compile.
Fix generated accessors in `scripts/workspace_catalogue.py` and regenerate
with `python scripts/link_catalogue.py`.

**Native library for Rust, C or Python.** Build the library and print the
absolute path to the shared library for this platform.

```sh
python scripts/resource_guard.py -- cargo build --release --lib
python -c "from pathlib import Path; from scripts.build_platform import cargo_environment, library_name; print(Path(cargo_environment()['CARGO_TARGET_DIR']).resolve() / 'release' / library_name())"
```

For Python, put the checkout's `python` directory on `PYTHONPATH` and pass the
printed path to `Game(..., library=...)` or set `RUSTMAGE_LIBRARY` to it.
The filename is `librustmage.so` on Linux, `librustmage.dylib` on macOS and
`rustmage.dll` on Windows.

**Standard gameplay.** To play one game and print its terminal outcome, run

```sh
python scripts/resource_guard.py -- cargo run --release --bin benchmark -- --standard-smoke 1
```

**Diagnostic CLI.** To build the optional JSON-lines client, which reads its
configuration from stdin, run

```sh
python scripts/resource_guard.py -- cargo build --release --bin rustmage
```

The guard uses a per-checkout target directory under
`~/.cache/rustmage-targets` by default and honors `CARGO_TARGET_DIR`. Reports
are stored under `~/.cache/rustmage-build-reports`. Setting `XDG_CACHE_HOME`
changes the cache root.

Reuse the default target for everyday builds. Disposable targets can live in
`/tmp`, where leftover files can keep using RAM or swap. The guard leaves
custom targets in place, so [arrange cleanup](AGENTS.md#build-storage-and-cleanup)
when creating them. Remove disposable files once the last consumer exits,
even if the build fails or is cancelled. For an intentional clean validation,
add `--fresh` to the command below. The validator removes its disposable
target and keeps the reports and library snapshots.

For local release validation, set `RUSTMAGE_XMAGE_SOURCE` to a checkout with
the pinned XMage Git objects and run

```sh
python scripts/validate.py --release --python smoke
```

GitHub CI runs `python scripts/validate.py --test-artifacts --python smoke`.
It reuses the native test build for simulation, Standard gameplay and Python.

## Standard

**100% complete · 21 sets · 5,459 unique cards**

Frozen tabletop/MTGO snapshot as of **2026-11-14**.
[Standard inventory](data/standard/xmage-inventory.json).

## Pioneer tracker

**52 / 68 sets complete · 76%**

`███████████████░░░░░`

**12,058 / 15,079 unique Pioneer-legal cards implemented · 80%**

`████████████████░░░░`

Tabletop snapshot through **2026-10-15**.

## Modern tracker

**52 / 113 sets complete · 46%**

`█████████░░░░░░░░░░░`

**12,080 / 22,711 unique Modern-legal cards implemented · 53%**

`███████████░░░░░░░░░`

Tabletop snapshot through **2026-10-15**.

## Pauper tracker

**8,974 / 10,986 unique Pauper-legal cards implemented · 81.7%**

`████████████████░░░░`

All 112 distinct cards in the eight [Spellbench Pauper decks](tests/pauper_scenarios/spellbench.txt)
are supported. The [game tests](tests/pauper_scenarios/games.rs) play each deck
from both starting positions and replay the same decisions.

Of the 4,854 candidates in the XMage dependency review, 4,834 have
implementations and [scenario tests](tests/pauper_scenarios/main.rs).
The [remaining 20 candidates](docs/pauper-remaining.csv) need additional
engine support.

Two interactions still need engine work.

- When three or more attackers share a blocker, the engine counts only one
  later attacker toward lethal damage. It can require a trampling attacker
  to assign too much damage to that blocker.
- When a player splits a prevention shield across simultaneous hits and a
  second effect prevents a later hit, the first shield may retain too much
  prevention.

For cards with draft abilities, [`Draft`](crates/engine/src/draft.rs) takes
prearranged booster packs and exposes each seat's picks and private views
before deck construction.
