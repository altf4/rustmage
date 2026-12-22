# Automatic mana payment

With an untapped Island and an empty mana pool, the legal menu can offer
Opt. Choose the spell and call `auto_pay_mana` when payment is due. The
helper taps the Island and pays for Opt in the same request.

The same flow works for activated abilities. The player chooses modes,
targets, X and other declarations. For example, Guerrilla Gorilla can
sacrifice itself at sorcery speed to destroy a target noncreature artifact
or noncreature enchantment. It needs no mana. Haywire Mite can exile the
same kinds of targets for one green and its own sacrifice. After the player
chooses the target, the helper can tap a Forest and pay. The source leaves
as a cost. Its ability resolves later.

If the play needs mana from a complex source, activate that source first.
For example, using Molt Tender requires choosing a graveyard card to exile.
Once that action finishes, the helper can use the mana in the pool.

## Native use

Both `Game` and [`SearchGame`](decision-forks.md) expose
`plan_mana_payment`, `auto_pay_mana` and `auto_pay_mana_with_limit`. Preview
is optional. A controller can execute directly with the remaining primitive
action budget.

```rust
use rustmage::{AutoTapOptions, AutoTapResult, DecisionKind, Error, SearchGame};

fn try_payment(host: &mut SearchGame, remaining: usize)
    -> Result<Option<AutoTapResult>, Error>
{
    let game = host.game();
    let Some(actor) = game.actor() else { return Ok(None) };
    let Some(attempt) = game.attempt_view(actor) else { return Ok(None) };
    if game.decision_kind() != Some(DecisionKind::PayCosts)
        || attempt.locked_cost.is_none() || attempt.context.is_none()
    {
        return Ok(None);
    }
    let revision = game.revision();
    host.auto_pay_mana_with_limit(
        actor, revision, attempt.attempt_id, &AutoTapOptions::default(), remaining,
    ).map(Some)
}
```

For preview or execution without a caller step limit, pass the same first
four arguments. The automatic work limit applies to all three methods.
The report contains the input revision, attempt ID, status, ordered raw actions
and optional six-component mana allocation.

| Status | Next step |
| --- | --- |
| `Completed` | The attempt finished. A suspended parent may now be active. |
| `Paid` | The mana was spent. Reobserve for remaining choices, such as which creatures to untap for Halo Fountain. |
| `NeedsDecision` | Handle the current decision through the ordinary menu. |
| `InsufficientSupportedMana` | The selected sources and preferences did not yield a plan. Other legal routes may exist. |

Each successful execution commits a nonempty trace exactly once. Subtract
`actions.len()` from the primitive budget. The revision advances by that many
steps. A search controller can handle the whole operation without a policy
call or additional strategic depth. Validation checks a witness for the
selected taps and uses the ordinary payment domain for the final spend.
`SearchGame` also records both seats' exact pre-action evidence.
Replay the actions only on an independent copy of the original position.

Both decline statuses return an empty trace. A stale revision or attempt ID,
a wrong actor, or a successful plan over budget (`Error::StepLimitExceeded`)
returns an error. All of these leave the game and histories unchanged. A
controller can take a legal funding step, reobserve and try again. Never spin
on the same declined request.

## Observations and recovery

Observation schema 257 added the optional `attempt`, `last_attempt_outcome`
and `special_mana_payments` fields. Use the current actor's observation.

Schema 259 adds the optional `manual_actions` flag to the observation and
legal action space. Only the decision maker's observation can carry it.
A missing flag means false. When true, indexed suggestions may be incomplete.
The player can submit a specific raw action for a separate
[legality check](legality.md). Activate sources with complex costs before
declaring the spell or ability.

The payer and the player controlling their decisions can see the active attempt.
Read `attempt_id` from that view after announcing. IDs are local to the payer.
Do not infer them from revisions or the stack object in `context`. A child
mana activation identifies the suspended attempt in `parent_attempt_id`.
Match receipts by both player and ID. A new attempt clears the previous receipt.

The stages are `declare`, `generate_mana`, `pay_costs` and `recover`. The
ordinary `payment_request` describes the current adjusted requirement. Check
the actual decision before calling the helper. A locked cost alone does not
authorize a target, contributor, replacement or other player choice.
The last outcome can be `completed`, `recovering` during a cast reversal or
`failed` after reversal. Retrying a failed cast gets a fresh ID. To abandon
a speculative child, restore the snapshot taken before announcing it.
Restoring a snapshot or cancelling an enclosing special payment (such as
putting a companion into hand) restores the checkpoint's attempt sequence.
Discard cached IDs at those boundaries. An ID can repeat, but the revision
changes and the old request remains stale.

`special_mana_payments` lists concrete allocations from the actor's menu for
turning face up, unlocking a Room, plotting, foretelling, resolution payments
and putting a companion into hand. Use one offered row as a whole. These
actions remain separate from automatic spell and activation payment.

## Preferences and limits

By default the helper can sacrifice a source to produce mana. Paying life
requires opting in. The helper protects no individual sources by default,
uses visible follow-up plays and asks for no additional distinct colors.
Mana vectors use white, blue, black, red, green, colorless order. Source
references include both card ID and generation.

- `protected_sources` excludes those permanents from automatic taps.
- `follow_up` supplies a mana cost. Alternatively, `follow_up_action` names
  a visible normal cast or printed battlefield activation. These are preferences
  for preserving resources. They cannot guarantee the later play is legal.
- `allow_life_payment` permits optional life payments. Set
  `prefer_distinct_colors` from 0 to 5 to request more colors.
  See [`AutoTapOptions`](../crates/engine/src/engine_auto_tap.rs) for
  all source preferences.

For example, when casting Boom Box with Counterspell in hand, two Islands,
a Plains and a Mountain, the default plan pays with the Plains and Mountain.
An explicit double-blue follow-up produces the same result.

The helper considers floating and restricted mana, flexible sources, selected
multi-mana producers and mana-lot spends. It can decline complex layers,
snow requirements, extra-large costs and unsupported sources. Proposal
legality still uses the engine's funding checks. The compatibility constructor
`Game::new_with_proposal_affordability` uses the same checks as `Game::new`.
The helper never filters the action menu.

## Work per automatic request

The linear bound covers one preview or execution, including declines. Its
input size includes the game state, source modes, visible follow-up costs,
caller hints and any retained evidence. Asking for a fresh legal menu or
applying a manual action is a separate operation.

- Discovery scans objects and indexes protected incarnations by card ID.
  The allocator uses six mana types, 64 subset counts, a fixed shortlist
  of follow-ups and advancing cursors. It spends floating mana in chunks.
- The helper projects one selected sequence. On a plain basic-land board
  with no tracked mana lots, that sequence establishes the continuation
  after each tap. On other boards each tap must also pass the same check
  as a manual action. An indivisible output such as Gilded Lotus considers
  colors still needed after floating mana and fixed single-mana sources.
  Validating a primitive can
  scan the state, so the entire trace is limited to 12 primitives including
  payment and any mana-lot decisions. A longer tap list hands off before
  projection. Raising `max_steps` cannot raise this limit.
- A suspended payment or an evidence frame can require another funding
  check. The request shares an allowance of 64 checks across all frames,
  projected steps and engine transitions. A secondary allocation uses a
  fixed set of eight payment roles. Manual and automatic requests share
  the [legality rules](legality.md) for complex sources.
- An unsupported request returns `NeedsDecision` with no actions or payment.
  An insufficient inventory returns `InsufficientSupportedMana`. Nothing
  commits in either case, including partial histories. A `SearchGame` can
  hand off where a plain `Game` succeeds if producing the full evidence
  would require more work. Preview and commit use the same limit on each host.

The [work limits](../crates/engine/src/engine_auto_tap_limits.rs) also bound
the number of objects that can interact during a state scan. For example,
the helper can execute on up to 32 permanents with at most eight static
providers. It counts up to 64 active objects in other zones, including
the spell on the stack and both graveyards. A graveyard card never takes
the place of a permanent in that count. The same limits apply to a
secondary payment check. A mixed board can have up to 256 objects in
total, including both libraries.

A basic land type chosen as a land entered is already known. On a bounded
board the helper reads the resulting mana ability of Multiversal Passage.
It never chooses the type, decides whether to pay life on entry, or
reinstates printed abilities that the type change removed. An additional
effect changing abilities can still require manual payment.
A max speed ability on the permanent itself can be ignored for pricing
when it grants only a non-mana activation, as on Perilous Snare. A grant
that adds a mana ability, as on Muraganda Raceway, still requires manual
play.

On larger battlefields the helper can only pay a standalone mana-only
spell with plain basic lands and at most 256 objects off the battlefield.
It hands off before building a payment for potential contributors or
selected evidence, and before exploring choices between tap-trigger
colors. The same limits apply to floating mana.

`SearchGame` records both seats' views before each payment action. It allows
up to 32 permanents and separately up to 64 active objects in other zones.
A hand or graveyard card never takes a permanent's place in this count.
The limit of 32 permanents still applies on an all-basic battlefield
because the recorded views need the full payment menu. These counts use
only zones, keeping hidden identities private. They limit the optional
helper, leaving the player's individual actions available.

Rustmage requires `panic = "unwind"` for transactional rejection. The
engine rejects builds configured to abort on panic.

For example, casting Nature's Rhythm with 12 untapped Forests and X = 10
would take 12 taps and a payment. Choose a legal tap manually and request
a plan again at the new revision. The 11 remaining taps and payment fit.

A direct effect of a mana ability can matter before the enclosing payment
finishes. For example, Shivan Reef can deal damage to its controller. Use
its damage ability in advance to get colored mana. Its independent tap for
colorless mana remains available. A separate triggered ability that sees
a tap or sacrifice can trigger normally.

A single mana lot can represent many delayed triggers. For example, two
Nyxbloom Ancients let Pyromancer's Goggles produce nine red mana with
one tap. Spending all nine on Volcanic Geyser creates nine separate copy
triggers. The helper leaves that payment to the player before creating
the triggers, even if the Ancients have since left the battlefield.

## How the menu checks affordability

The menu counts the current pool and sources with self-contained costs.
Tapping or sacrificing the source itself and paying life can qualify.
Two abilities on the same permanent share a physical source.
Life costs share the payer's life total. The menu can offer choices the
optional payment policy declines.

A proposed payment uses each source at most once, even for an ability
that can be activated repeatedly for life. Activate extra uses first.
Sacrificing a source can change another producer's output if the departing
source also supplies a static effect. When two such producers depend on
each other, activate one before declaring a spell that needs both. The
menu can then use the floating mana and the other source's actual output.

With one Forest, an untapped Molt Tender and a card in the graveyard, the
menu can offer Tender's activation. It cannot count that activation toward
Nature's Rhythm. Float the green mana first. With that green and the
untapped Forest, the spell can be announced for X = 0 and the remaining
mana can be paid automatically.

The engine checks a bounded payment witness. It never tries alternative
sequences of activations or simulates future replacement choices. Some
legal casts therefore require earlier preparation, including using a
filter or a mana ability that consumes another object. See the
[legality contract](legality.md) for the full scope.

## Python and JSON

```python
view = game.observe(actor)
hold = {"colored": [0, 2, 0, 0, 0, 0], "generic": 0}
plan = game.plan_mana_payment(view, follow_up=hold)
response = game.auto_pay_mana(view, follow_up=hold)
assert response["auto_tap"] == plan
view = response["observation"]
if view is None:
    # Ask separately when the next full menu is needed.
    view = game.observe(actor)
```

The JSON operations `plan_mana_payment` and `auto_pay_mana` accept `actor`,
`revision`, `attempt_id` and optional `options`. The report is in `auto_tap`.
On a decline, JSON returns a null observation and the Python convenience
method reuses the supplied view. After a commit, the observation can be
null if the next menu requires a separate request. Use the new revision
and request that menu explicitly before making a manual choice.
A named follow-up uses `{"kind":"cast","object":ref}` or
`{"kind":"activate","object":ref,"ability":0}` with an observed object reference.

## Fixed-deal smoke check

```sh
python3 scripts/resource_guard.py -- cargo run --release --bin benchmark -- 10 data/decks/hartford-standard.json verify --auto-tap
```

Omit `--auto-tap` for ordinary play on the same starting deals. Verification
replays each assisted trace on a sibling. The report separates requests,
successful primitives and unassisted steps at the payment window. These are
Rustmage smoke-policy metrics. Measuring a learned controller's fallback
steps and policy calls requires running that controller separately.
