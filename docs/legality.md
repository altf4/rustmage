# Linear legality checks

A single proposed action must take at most linear time in the size of its
inputs, whether accepted or rejected. The same limit covers an **entire**
automatic payment request. It includes work in borrowed rules queries,
temporary states, validation, history, and rollback. A listing may also
scale with the choices it actually emits. An invalid proposal gets no credit
for choices the caller did not ask to see.

Count objects, actions, effects, source modes, lots, history, declared
choices and other input records. A numeric quantity such as X or a pool
balance is one field. The number of ways of spending that balance, the
number of possible assignments and the number of future game states are
not input sizes.

## Decide what can be offered

- Inspect present facts. Do not search recursively, try orders of moves,
  enumerate subsets of objects, retry plans until one works, or run the
  game forward to discover the consequences of future choices.
- Use a direct check, an index built in a single pass, a fixed-size table
  or a conservative witness. Check the witness. If the simple check cannot
  establish a way to pay, leave the sequence to the player. A legal line
  may require earlier manual actions before its cast appears.
- Count work inside loops. Scanning the battlefield once per source,
  checking every possible amount, or sorting an unbounded collection by
  comparison breaks the bound. Use dense card IDs, fixed-width radix passes
  or a small domain with an explicit upper bound. A bound must be independent
  of the game state. Check it **before** allocating or walking the product.
- Enforce the same rules for casting, activations, additional costs,
  replacements, targets, X, combat and special actions. Keep a single
  traversal for listing and membership. When validating a specific move,
  narrow it to the supplied source, target, amount or pair before doing
  expensive work. Large numeric decisions need a direct membership test.
- Preserve order, privacy, branch independence, and raw/index agreement.
  An unsupported automatic payment must leave no partial payment or history.
  Never use elapsed time to decide what is legal.

## Generate complex mana first

A Forest can tap for green. A Treasure can tap and sacrifice itself.
A printed life cost can be paid if life payment is allowed. A trigger firing
does not by itself make a source complex. The auto-tapper still respects
its caller's preferences and only commits actions it can validate.

Molt Tender must exile a graveyard card. Activate it at priority, choose
the card and color, and finish any actual decisions. Its mana then counts
toward a spell. The same rule applies to tapping or sacrificing another
object, exiling an object, paying for a filter with another activation, or
predicting an ability's other effects. Observe the resulting state before
declaring the next action. Do not use the presence of a unique candidate
as permission to choose it during a preview.

The [source rules](../crates/engine/src/engine_ordinary_mana.rs) admit
costs and outputs explicitly. New variants start outside the automatic
path. The [allocator](../crates/engine/funding/src/units.rs) groups choices
by physical source and uses eight fixed demands for the six mana types,
snow and generic. Switching an assignment moves capacity in chunks. It
does not try permutations of taps. See [automatic mana payment](auto-tap.md)
for the separate policy limits and return statuses.

## Combat

The player supplies attacker and blocker pairs. Check each pair and
declaration restrictions, including minimum numbers of blockers. For
forced blocks, a bounded table tracks proven scores for the blocking
requirements. Reject a declaration when a better legal score is proven.
If the fixed limits prevent proving an optimum, leave the remaining
assignment to the player. In this case the engine can accept a declaration
whose score is below the true maximum. Never reject a declaration because
an incomplete computation omitted an alternative.

## Regression gates

1. Add a small rules scenario and a larger adversarial version. Exercise
   both success and failure. Include the manually played route when an
   action needs preparation. Check unchanged state after a rejection.
2. Count visits to the expensive operation, including failed candidates
   and callbacks. Assert a bound of the form `constant + rate * inputs`
   or a fixed ceiling. Exercise sizes on both sides of any handoff.
   Benchmark optimized builds separately. Wall time is not a test oracle.
3. Run the owning suite and the shared gates through the resource guard.
   For example, from the repository root run

   ```sh
   python3 scripts/resource_guard.py -- cargo test -p rustmage-test-access --test fixture legality::
   python3 scripts/resource_guard.py -- cargo test --profile focus --test payment_scenarios --test affordability_performance --test mkm_scenarios
   ```

The [source audit](../crates/test-access/tests/legality.rs) runs in
`scripts/validate.py` during CI and set acceptance. It parses Rust, flags
comparison sorts in covered code, and checks direct calls and unambiguous
helper calls for cycles. Extend its coverage when adding entry points or
modules. It cannot resolve every dynamically dispatched method, macro or
function pointer, or prove the work performed by a loop. Reviewers must
trace callbacks and require deterministic work-count tests alongside the
source audit.
