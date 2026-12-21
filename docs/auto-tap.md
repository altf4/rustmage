# Automatic mana payment

Use this optional helper after the player has chosen a spell or activation,
modes, targets, X and other declarations. For example, when casting Boom Box
with Counterspell in hand, two Islands, a Plains and a Mountain, the default
plan pays with the Plains and Mountain. An explicit double-blue follow-up
produces the same result.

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

For a preview or unbounded execution, pass the same first four arguments.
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
call or additional strategic depth. Each primitive passes through normal
validation and, in `SearchGame`, records both seats' pre-action evidence.
Replay the actions only on an independent copy of the original position.

Both decline statuses return an empty trace. A stale revision or attempt ID,
a wrong actor, or a successful plan over budget (`Error::StepLimitExceeded`)
returns an error. All of these leave the game and histories unchanged. A
controller can take a legal funding step, reobserve and try again. Never spin
on the same declined request.

## Observations and recovery

Observation schema 257 adds the optional `attempt`, `last_attempt_outcome` and
`special_mana_payments` fields. Use the current actor's observation. The
payer and the player controlling their decisions can see the active attempt.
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

The default allows Treasure and disallows optional life payments. It protects
no individual sources, uses visible follow-up plays and asks for no additional
distinct colors. Mana vectors use white, blue, black, red, green, colorless
order. Source references include both card ID and generation.

- `protected_sources` excludes those permanents from automatic taps.
- `follow_up` supplies a mana cost. Alternatively, `follow_up_action` names
  a visible normal cast or printed battlefield activation. These are preferences
  for preserving resources. They cannot guarantee the later play is legal.
- `allow_treasure`, `allow_life_payment` and `prefer_distinct_colors` (0–5)
  adjust source and spending preferences for this request.

The helper considers floating and restricted mana, flexible sources, selected
multi-mana producers and mana-lot spends. It can decline complex layers,
snow requirements, extra-large costs and unsupported sources. Proposal
legality still uses the engine's funding checks. The compatibility constructor
`Game::new_with_proposal_affordability` uses the same checks as `Game::new`.
The helper never filters the action menu.

## How the menu checks affordability

A legal cast can require a choice the auto-tapper leaves to the player.
For example, Molt Tender can make the second green for Nature's Rhythm
when a Forest and a graveyard card are available. The player chooses the
card to exile. After that activation, automatic payment can tap the Forest
and finish the cast.

For fixed one-unit sources the funding planner assigns colors, generic
mana, eligible partner taps, graveyard cards and conversion inputs together.
A tap can serve only one role, even if several abilities grant it different
outputs. A conversion needs an actual input. Two abilities that each charge
life share the payer's life total. The menu can use a payment
only after the engine has replayed its steps in a speculative world and
checked the enclosing costs.

The planner can rule out a payment only when its inventory covers every
legal route and even the relaxed assignment fails. For example, the planner
can count a potential partner by permanent type and leave any required
keywords to the engine. If a sequence fails or a cost might change the available
sources, the engine continues the exact search. No time limit decides
whether an action is legal.

## Python and JSON

```python
view = game.observe(actor)
hold = {"colored": [0, 2, 0, 0, 0, 0], "generic": 0}
plan = game.plan_mana_payment(view, follow_up=hold)
response = game.auto_pay_mana(view, follow_up=hold)
assert response["auto_tap"] == plan
view = response["observation"]
```

The JSON operations `plan_mana_payment` and `auto_pay_mana` accept `actor`,
`revision`, `attempt_id` and optional `options`. The report is in `auto_tap`.
Execution also returns the requesting actor's observation. A named follow-up
uses `{"kind":"cast","object":ref}` or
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
