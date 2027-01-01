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

## When the menu counts untapped sources

Offer a spell or activation when the current pool and simple sources can
pay for it. An empty pool is fine. The player chooses the play, modes,
targets and X. Once the cost is known, one call to `auto_pay_mana` can
activate the sources and pay. It respects the caller's preferences.

Tapping the source, paying life and sacrificing the source itself are
simple costs. Ordinary triggers may fire. For example, Guerrilla Gorilla
can sacrifice itself at sorcery speed to destroy a target noncreature
artifact or noncreature enchantment. Check timing, the ability to sacrifice
and the existence of a legal target. Let the player choose the target.
The Gorilla leaves as a cost. Its effect resolves later. No mana is due.
Haywire Mite also costs one green, which auto-tap can get from a Forest.

Reserve all life costs on the proposed route together. For example,
casting Tenacious Underdog with Noctis and Blitz requires both three life
and two life. A Starting Town paying for a Phyrexian plot must leave
enough life to finish it. The Great Henge gains life as a separate effect.
Activate it before the proposal and check the actual life total, including
any replacement or prevention. The same applies to damage from a pain land.

## When to generate mana first

Molt Tender must exile a graveyard card. Activate it at priority, choose
the card and color, and finish any actual decisions. Its mana then counts
toward a spell. The same rule applies to tapping or sacrificing another
object, exiling an object, paying for a filter with another activation, or
predicting an ability's other effects. Observe the resulting state before
declaring the next action. Do not use the presence of a unique candidate
as permission to choose it during a preview.

During an open payment, a fixed-output mana ability with a subtype-specific
sacrifice can use the manual mana menu. `AnnounceManaWithSacrifice` names
the exact producer and sacrifice. The raw action checks that cost and the
remaining parent payment before opening the owned mana payment frame.

The [source rules](../crates/engine/src/engine_ordinary_mana.rs) admit
costs and outputs explicitly. New variants start outside the automatic
path. The [allocator](../crates/engine/funding/src/units.rs) groups choices
by physical source and uses eight fixed demands for the six mana types,
snow and generic. Switching an assignment moves capacity in chunks. It
does not try permutations of taps. See [automatic mana payment](auto-tap.md)
for the separate policy limits and return statuses.

At priority, ordinary battlefield activations can share one check for
the absence of mana producers. With an empty pool, reject an ability
early only when every printed price still needs a mana symbol. Preserve
alternative payment routes, symbol reductions and contributions. Count
possible grants, and restrict hand and graveyard candidates to the payer's
cards with abilities usable in that zone. A hidden card in the opponent's
hand must not change the work needed to list the payer's activations.

For proposal funding, equivalent sources share a proof while retaining
individual identities. The bounded inventory considers up to 64 source
classes and up to 16 entries in each grant or template list. Unmodified
basic lands of the same type can share one class. A source with a
state-dependent guard can require its own check. Activate excess sources
at priority to add their mana before declaring the spell.

Count a physical source once per proposed payment. If an ability can
be used repeatedly by paying life, activate any extra uses in advance.
When a source also supplies a static effect, the proposal can sacrifice
at most one such provider, after the other producers. If two departing
providers could affect one another, activate one first. The menu then
checks the actual new board.

## Partial menus and the work limit

Use `Game::legal_action_space` to read `manual_actions`. The deciding
player's observation carries the same flag. When true, concrete suggestions
can be incomplete. Existing indices still address the returned rows.
A player may submit a raw action naming the object or pair directly.
An omitted suggestion alone does not make a move illegal. Raw validation
checks the actual proposal and can decline it if that check is too costly.
A complex mana source still needs its own activation before declaration.

For storage mana, use `AnnounceMana` to choose the counter payment before
the colors. The `source_counter_choice` domain bounds the payment. If the
ability allows several colors, `mana_combination` gives the exact total and
the remaining capacity in each of the six mana columns. Send `ChooseMana`
with an allocation whose sum matches the total. Each column must fit its
capacity. A guided choice also has to leave the enclosing payment fundable.
`Game::mana_combination_production_legal` checks both requirements.
For more than five units the indexed menu offers representative splits.
The decision maker may submit any legal split directly.

[The shared allowance](../crates/engine/src/engine_legality_work.rs)
covers a top-level query and all its nested checks. It starts with 262,144
units plus 8,192 per object, stack entry and mana lot. Mana payment windows
get a single fixed allowance of 2,097,152 extra units for the source table
and its color choices. No nested check refreshes these limits. Units measure
operations such as shared table reads and rows examined. Before a query
builds a dependency matrix, it reserves the product of the input counts.
If the next operation would exceed the allowance, a menu keeps its prefix,
a raw check declines the proposal and automatic payment hands control back
to the player without committing any steps. There is no retry with a
higher allowance.

Cost, mode, mana and object choices in a player view come from the accepted
rows of the same menu. The view must not recheck funding for every candidate
after the menu stops. A controlled player can still see their own choices.
Public options such as Equipment attachments are visible to both players.
Only the decision maker gets actions and the manual flag. Independent choice
hints, such as whether a crew can finish, use the same bound. At the limit
those hints or candidate lists may be absent.

For a choice query that depends on live characteristics, abilities or
funding, use `Game::choice_hint` at the query boundary. It calls
`Game::check_work` and shares ability evaluations for one immutable visit.
Nested queries reuse the caller's allowance and any active visit for the
same world. This keeps independent reads during observation, validation
and execution consistent with the menu. A query that only reads stored
values and performs arithmetic can call `check_work` directly.

Enter `Game::check_work` for new public queries. Reserve work with
`legality_work::charge` or `product` before growing inner loops or
allocations. Use `legality_work::table(value, len)` for variable-length
scratch space. It charges for every slot before allocating, even for a
menu that turns out to be empty. Each slot needs a constant-cost initial
value. For a sparse index, `legality_work::grow_with` charges the slots
added since the previous lookup. The shared allowance cannot count
arbitrary code in a helper.
Use direct bounds and tests for each new path. Keep actual rules resolution
separate from checking a proposal.

For a mandatory choice during a simultaneous event, retain the exact
eligible entrants or replacement order when resolution pauses. Read
that offer from the pending batch for the menu, raw proposal and player
view. Reapply visibility rules for each viewer. Clear the offer when
resolution continues. Rebuilding a projected world for each entrant can
otherwise exhaust the allowance before the first choice appears.

When a shield counter can prevent several simultaneous hits, check
once whether a competing replacement could make their order matter.
Leave the order to the affected player if the bounded check cannot tell.
Store the decision with the damage batch. Listing the hits then needs
one pass and validating a proposed index needs only that event and the
current recipient.

Store the chosen entrant separately from the things it could copy or
enchant. Those candidates depend on the current board. Check the named
candidate directly for a raw proposal and rebuild the list for a new
view, including after a restore.

For effects that depend on when a type became active, group timestamp
queries by recipient. Order them with the fixed-width radix helper,
walk the type changes once and return answers in provider order. Include
equal timestamps in the test. Replaying the complete history for each
grant multiplies the number of changes by the number of providers.

For borrowed activations, index prior grants, slot numbers and uses for
one immutable visit. Group donors by the source definition and controller.
Check a raw proposal against its named donor and generation or inherited
slot. Identical intrinsic taps on the same source can share an eligibility
check. Emit each actual donor in its original position. A donor returning
to the graveyard needs a new slot even if the card name is unchanged.

While ordering ability effects, a dependency check asks whether a grant
adds or removes an eligible activation. Index the loyalty and nonloyalty
abilities of each donor by grantor and acquisition. Consult current grants
on each pass. A removed ability cannot contribute through a stale result.
Keep the original rows for listing the actual instances in order. Repeated
passes must never walk every inactive link, even for a rejected proposal.
Charge reads of the saved layer and temporary ability lists just as for
persistent state. Include the contents of grant lists when calculating
the work of a dependency pass.

When all effects add unconditional abilities, use stable timestamp
order. An acquired keyword can follow its matching grant after checking
the full grant identity. For exact removals, collect their recipients
once. Unconditional grants and removals can stay in timestamp order when
no removal can disable a provider that has yet to start. Use the metered
dependency pass if a grant can read the result of a removal or the order
is otherwise uncertain. Index surviving self-grants by recipient and
timestamp within the same immutable world. Sum Equipment bonuses once
per wearer, including only effects that actually started.

For controlled creature keyword grants, retain each provider's position
in ability order. Track unconditional grants and those requiring a +1/+1
counter separately. When only the presence of each keyword matters, walk the active
effects backwards. Track grants per controller and exclude a provider
that grants a keyword only to other creatures. A second distinct provider
can cover that exclusion. At a removal, preserve later grants and block
earlier grants of the removed keywords on that recipient. Finish with a
single pass over the creatures. A single-keyword condition can read
this shared result when grants only add keywords and readers cannot change
a watched keyword. Record the first applicable grant and the first one
covering its excluded source. Resume a reader after the last change in
its qualifying recipients, in timestamp order among other waiting readers.
Keep individual grants for counted instances and other dependencies.

Fixed bonuses for a single controlled creature subtype can share a sum
by controller and type. Only subtract a provider's own contribution for
an “other” restriction. Preserve provider order around signed bonuses
and check the live subtype of each recipient once.

Group repeated nonmana grants to controlled subtypes by controller and
printed template. Keep one layer order across the groups. An ability
loss on a recipient erases the portion before that removal. Record where
ordinary grants fall between the groups so the frozen view keeps its
original order. Check each raw request by exact provider and recipient.
For a menu, check readiness, targets and payment once per surviving
template on that recipient. Merge payable grants with unrelated
providers in static source order. A check for an unrelated grant uses
its own ordinary rows. Keep per-instance checks for abilities with use
limits and use the full grant rows for inheritance.

Use `legality_work::Rows<T>` for an ordinary variable-length table in
state, selections, pending announcements and mana projections. Include
nested records such as exile permissions and crew histories. The wrapper
keeps the storage of `Vec<T>`. Use `SharedVec<T>`
when branches should share storage until mutation. Borrowing a whole table,
iterating, comparing or testing membership charges a complete pass. Indexing
a range charges the number of rows borrowed. A point read stays constant
time. Reserve the full cost of a possible copy on write even on a unique
branch so that holding a snapshot cannot change a decision. When projecting
payments, borrow the object slice once for all resource updates. This charges
one possible copy of the arena and one pass over the resources. The source audit
follows type aliases, struct fields and enum variants from state and pending
decisions. It checks nested private tables even inside options and boxes.
Keep the shape of public snapshots stable. Charge borrowed lists from public
records at the point of use. For example, a paid offer indexes its remaining
objects once and reuses that index for both cost reductions and permission
to spend any color.

The [object store](../crates/engine/src/engine_object_store.rs) shares
a directory of 32-row blocks. Each block holds a pointer-free array of
`Copy` rows. A point write detaches the directory and the affected block
if shared. A mutable iterator can detach every block it visits. The
directory can grow when new tokens need slots. When applying a payment
projection, borrow the directory once and compare each resource before
writing it. Pages without changes stay shared. Refresh entry
observers for objects whose zone or card identity changes.

Each block tracks changed slots and refreshes its zone and state-based
action masks on demand. Index only facts local to one object. Keep
visibility checks, library order, continuous effects and projected mana
worlds in the caller. Scans visit slots in ascending card ID order and
reserve the same full-table allowance even with warm masks. Use
`rows()` for an additional explicit scan that previously took a
metered slice. Mask contents and refresh history are absent from equality
and debug output. Snapshots share the same immutable blocks.

For a borrowed slice or a temporary list, charge the scan at the point
of use with `legality_work::rows`. If checks for multiple candidates
consult the same list, build a dense index or a fixed-width key set once
per visit. For example, a replacement event indexes applied effects by
stack ID and effect number, then visits the original effects in order.
A helper that accepts an indexed table must preserve point access. Taking
the whole slice on each lookup would exhaust the allowance prematurely.

Use `linear::IdSet` for membership, `linear::IdIndex` for a first row and
`linear::IdMap` for a group of rows. The compressed trie tests at most 128
bits of a numeric key. Keep both card ID and generation for an exact object.
Emit in the original list order. Visit-local indexes expire when the borrowed
world changes. A clone, restore or temporary payment world must never inherit
an index from a different position. Hand-size statistics share one charged
object scan per immutable board, funded position or cast proposal. The scan
uses the current zone of each physical card and fills both seats' counts.

Check the cost of each rejection. A player with no eligible plays can still
have many hidden exiles, linked permissions and static sources. A per-card
scan of all sources or a per-source scan of all links forms a product before
the first action. The exile index distributes sources to their linked objects
once in provider order. Index the ranges of explicit permissions by
card as well. Check the generation on each grant and share any subtype
count only for the same player, kind restriction and borrowed world.

A morph cost that reveals a card uses one hand index per priority menu.
Add each card to its matching colors in object order. Iterating a color
list then costs one step per emitted choice. A raw proposal tests only the
specified hand object and its generation. Check the prospective face using
the active copy, masked copy or underlying definition in that order. Share
attachment lookups and ability removal groups across ordinary creatures.
For example, Ray of Frost checks the prospective colors after applying
color changes. Use a metered projection when turning the permanent face up
can change the providers or their recipients in a way the index cannot
resolve.

A tap that produces several bonus lots likewise indexes the existing
pool once, preserving producer identity and spending
restrictions. The final spend groups producer receipts by object and the
Cave status recorded when the mana was produced. Each first payment keeps
its original position, even when a later lot adds mana to that row.

Check affordability again after an actual choice only under the same
work limit. When checking outside a menu, start a bounded visit for that
check. If a private auto-tap preview needs to reverse a failed payment,
discard the branch. A player’s real rollback can retain public knowledge
or a completed mana activation. Index the revealed and obscured objects
before restoring the hand or face-down battlefield.

## Combat

Combat menus consider at most 64 distinct rows on each side. Identical
combatants can share a row when no external effect or existing declaration
distinguishes them. A player can supply a raw pair beyond that menu.

After paying mana, players can pay announced enlist and exert costs before,
between or after enchantment returns. A return can release an exiled
permanent immediately. Check public links for additional payments. Evaluate
entry control replacements on the board after the source leaves, including
replacements acquired by copying. Keep the owner in each form's cache key.
Preserve the exact contributors, Aura hosts and copy choices that each
payment depends on. Project departures when an enchantment controls another
permanent, a contributor is reserved or the remaining costs require a
linked return. The indexed menu checks up to 64 such departures. An exact
raw return receives its own check. A projected board checks up to 64
distinct Aura and source pairs, sharing the stat query across possible
hosts. The preview also bounds exceptional entrant forms and copy models
to 64 each. These limits can omit a payment requiring a later witness.

Enlist can reserve a public exiled card that would return untapped with
haste. Check entry replacements individually, then evaluate creature type
and haste with the public cards released together. The menu previews up to
64 linked candidates and 64 copy models. In the enlist and attack-payment
menus, reaching the copy limit or skipping a candidate or departure sets
`manual_actions` for the deciding player. This includes checks made while
paying the attack tax.

If the return inventory needs an enlisted copy as a later enchantment
payment, require one entry form that can pay both costs. It must enter
untapped under the attacker’s control, have haste as a creature and be
an enchantment on the same projected board. The player can tap it before
returning it. Index the announced objects by exact exile identity and
cache reserved and unreserved copies separately. Repeat this check after
mana funding and each proposed departure, within the same copy model
budget used for the return inventory.

An exact proposal gets its own preview budget. A permanent already in play
may also qualify if returning an Aura restores its creature type or a
released permanent grants haste. Check for deferred taps between
successive departures.
When a public exiled creature needs a second release to gain haste, the
preview follows its exact exile object into play. Index waiting objects
once per batch and check up to 64 distinct entry forms for untapped entry.
After control effects settle, capture all simultaneous entrants’ types in
one immutable visit so they share the same subtype provider index.
Carry their new battlefield identities forward even if neither departure
alone could enable the tap.

For one waiting copier and two returns, keep one pair of sources. Honor
the player's first payment. Otherwise release the other source first so
that its entrants can serve as models. If the copier enters first, freeze
each tested model before the later release and check for haste afterward.
These checks share the same departure, model and host allowances. The
first batch uses its first valid host assignment. This preview can miss
lines requiring another partner, multiple copy choices or a longer chain.

The preview budgets 64 departures and 64 alternate host assignments.
First check whether one departure enables all remaining taps.
Otherwise retain the departure with the most proven taps, breaking ties
in menu order, even when the best score is zero. Each step spends one of
the remaining returns. After a failed tap, score only the first 64
contributors and carry unchecked obligations forward. Never backtrack.

A batch shares host and replacement checks across equivalent public
entrants and bounds expensive forms to 64. Prefer the waiting creature
when there is just one. For multiple creatures, also check an assignment
pairing up to 64 incoming Auras with waiting creatures in order. Test
other hosts lazily and stop on the first success. Each distinct Aura
form shares one preview across recipients. The preview can miss other
assignments and payment orders.
If one batch exceeds the form limit, mark the menu partial and keep
checking unrelated departures.

The tap itself requires present eligibility. Recheck haste after each
proposed departure, including removal of a grant or a possible copy
model. Finish the declaration after replacement
choices and linked entries so that the right permanents observe each cost
and the attack itself.

The player supplies attacker and blocker pairs. Check each pair and
declaration restrictions, including minimum numbers of blockers. For
forced blocks, a bounded table tracks proven scores for the blocking
requirements. Reject a declaration when a better legal score is proven.
If the fixed limits prevent proving an optimum, leave the remaining
assignment to the player. In this case the engine can accept a declaration
whose score is below the true maximum. Never reject a declaration because
an incomplete computation omitted an alternative.

The limit on alternatives never truncates the declaration being scored.
Index all submitted pairs by blocker and count blockers per attacker.
Count repeated requirements independently and ignore stale incarnations.
If too many static effects need a whole-board check, count uncertain points
only for the submitted declaration. Reject it only if a known alternative
scores more even under that assumption. Keep cancellation available if a
declaration falls short.

For requirements that every able creature block an attacker, compare the
submitted score with complete assignments using up to eight such attackers
and the entire defense. Check each eligible pair once per candidate in
this pass. Compare both single-attacker and mixed assignments. Respect
each blocker's capacity, minimum group sizes and the defender's choice
of whether to pay a tax. Score alternatives with the same requirements
as the submitted pairs, including obligations on individual blockers.

On a large battlefield, identify recipients of global, player-specific and
individual attack requirements. Check unassigned candidates for a free,
independently legal attack on the opposing player. Check the current
creature type through the visit's indexed layer-four effects and shared
devotion totals. Skip permanents that lost the creature type. Reserve the
separate allowance for type changes for permanents that became creatures,
such as a stationed ship or an animated land.
Before spending the 64 full attacker checks, both the menu and completion
checks skip known exclusions. Index exact permissions to ignore defender,
honor the ordered ability layer and account for haste. Group identical
haste filters by controller, retaining each sole provider's exclusion.
Read live colors through the visit's type-provider and animation indexes.
Look up Equipment, modifications and counters on the exact recipient,
including when a modified defender has permission to attack. Check
source conditions such as dash, cast history and speed directly. Share
up to 64 inclusive counts per visit and subtract an exact source when
the condition requires another permanent.
Check at most 64 distinct filters against a recipient. If a conditional
grant might apply, keep the creature for a full check. More than 64 such
unresolved candidates can still hide a later alternative.
If an attacker must attack any defender, look for a free battle or
planeswalker using the same defender list as the menu. An instruction
to attack a specific player alone does not create that obligation.

When a global effect prefers a player, the first 64 choices of defender
can still be provisional. Recheck them on completion. Check any later
pair when it is selected. This preserves cancellation and keeps a
requirement from disappearing in a long declaration. Never compel an
attacker to pay an optional tax.

## Shared event and characteristic queries

Index previous and proposed target bindings once when committing a changed
spell. Key bindings by target and exact object incarnation, and track the two
controllers already seen in the new acquisition batch. Index targeted-ability
observers by exact attachment or controller and applicable event. Commit in the
original target and observer order.

Evaluate entry multipliers once per batch. Share the effective artifact-or-creature
qualification of each exact entrant with every trigger that observes that batch.
An untap step builds one set of prohibited exact objects for its simultaneous
attempts, including off-turn permanents. Check replacements after the cohort is
locked.

An immutable cast menu shares battlefield mana-value, devotion, and named-card
counts. These earlier-layer facts remain valid when a proposed cast takes an
off-battlefield card to the stack. Payment worlds evaluate their own changed
battlefield sources. A plain Crew menu shares current controlled-name counts
with its characteristic queries and computes eligible contributions once. Each
Vehicle excludes its own exact contribution from that total.

Source-specific prevention uses the exact source and recipient keys of each
event and retains the applicable shields in stable order. Committing a multi-hit
replacement batch uses an ordered index to combine identical positive hits in
O(h log h) comparisons for h hits. Single-hit mana damage skips that index.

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
   python3 scripts/resource_guard.py -- cargo check --locked -p rustmage-funding --lib
   python3 scripts/resource_guard.py -- cargo test -p rustmage-test-access --test fixture legality::
   python3 scripts/resource_guard.py -- cargo test --profile focus --test payment_scenarios --test affordability_performance --test mkm_scenarios
   ```

CI checks the production funding and core crates in a separate invocation.
A workspace test build enables fixture helpers, which can otherwise hide
comparisons or conversions that are unavailable in production.

The [source audit](../crates/test-access/tests/legality.rs) runs in
`scripts/validate.py` during CI and set acceptance. It parses Rust, flags
comparison sorts in covered code, and checks direct calls and unambiguous
helper calls for cycles. It also checks for missing work guards at the
public boundaries and expensive inner scans. It checks that variants in
the priority action families have a matching `Game::priority_card` arm.
Narrow permission visitors that run before the per-card loop as well.
For a raw choice, select its exact source and object before checking
affordability. For a menu, collect the graveyard once in object order.
In particular, a tap must never check pairs of unrelated grants and cards.
When a new action belongs to a different pending decision, test that decision
and record the exception. The audit rejects raw vectors in
state, pending decisions and selection types, including boxed and optional
tables. It flags variable-length table initializers without a charge,
variable prefix scans and repeated membership checks on a growing local
list inside loops. Fixed exceptions name a particular table and its
input domain. Test each new rule with a violating and a bounded example.
Extend coverage for new modules. The audit cannot resolve every method, macro or
function pointer, or prove the work performed by a loop. Reviewers must
trace callbacks and require deterministic work-count tests alongside the
source audit.
