use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

#[path = "iko_cards_a/bodies.rs"]
mod bodies;
mod support;

fn card(g: &mut Game, p: Player, name: &str, zone: Zone) -> CardId {
    let def = Card::from_name(name).unwrap_or_else(|| panic!("missing {name}"));
    spawn(g, p, def, zone)
}

fn hand(g: &mut Game, p: Player, name: &str) -> CardId {
    card(g, p, name, Zone::Hand)
}

fn field(g: &mut Game, p: Player, name: &str) -> CardId {
    card(g, p, name, Zone::Battlefield)
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

fn activate(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn pass_pair(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn complete(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

fn deploy(g: &mut Game, name: &str, payment: Mana) -> CardId {
    let p = g.actor().unwrap();
    let id = hand(g, p, name);
    g.state.players[p.index()].mana = payment;
    cast(g, id, None);
    assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
    settle(g);
    assert_eq!(g.object_view(id).zone, Zone::Battlefield, "{name}");
    id
}

fn declare(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

fn advance(g: &mut Game, reached: impl Fn(&Game) -> bool) {
    for _ in 0..64 {
        if reached(g) {
            return;
        }
        if g.state.pending == Pending::Damage {
            let range = g.damage_assignment_range().unwrap();
            act(
                g,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(g, |a| {
                matches!(
                    a,
                    Action::Pass
                        | Action::PutTrigger { .. }
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                )
            });
        }
    }
    panic!("did not reach expected step from {:?}", g.state.step);
}

fn next_main(g: &mut Game) {
    let next = g.state.active.other();
    advance(g, |game| {
        game.state.active == next && game.state.step == Step::Main1
    });
}

#[path = "iko_cards_a/cycles.rs"]
mod cycles;

fn order_triggers(g: &mut Game) {
    for _ in 0..16 {
        if let Some(action) = g
            .legal_actions()
            .into_iter()
            .find(|a| matches!(a, Action::PutTrigger { .. }))
        {
            act(g, action);
        } else {
            return;
        }
    }
    panic!("unexpected number of simultaneous triggers");
}

fn branch(root: Game, action: Action) -> Game {
    let actor = root.actor().unwrap();
    let revision = root.revision();
    let index = root
        .legal_actions()
        .iter()
        .position(|a| *a == action)
        .unwrap();
    let before = root.snapshot();
    let mut raw = root.clone();
    let mut indexed = root.clone();
    drop(root);
    act(&mut raw, action.clone());
    indexed.apply_index(actor, revision, index).unwrap();
    assert_eq!(raw.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    act(&mut indexed, action);
    assert_eq!(indexed.snapshot(), raw.snapshot());
    raw
}

fn cycle(g: &mut Game, id: CardId, payment: Mana) {
    let p = g.actor().unwrap();
    g.state.players[p.index()].mana = payment;
    act(g, activate(id));
    pay(g);
    assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[path = "iko_cards_a/mutations.rs"]
mod mutations;

fn white(generic: u32) -> ManaCost {
    ManaCost {
        generic,
        colored: [1, 0, 0, 0, 0, 0],
    }
}

fn blue(generic: u32) -> ManaCost {
    ManaCost {
        generic,
        colored: [0, 1, 0, 0, 0, 0],
    }
}

fn mutate_action(card: CardId, cost: ManaCost) -> Action {
    Action::AnnounceMutate {
        card,
        cost,
        origin: PaidCastOrigin::Ordinary,
        face: CastFace::Normal,
        flash_surcharge: false,
    }
}

fn announce_mutate(g: &mut Game, card: CardId, host: CardId, cost: ManaCost) {
    act(g, mutate_action(card, cost));
    act(g, target(host));
    complete(g);
}

fn merge(g: &mut Game, host: CardId, name: &str, cost: ManaCost, on_top: bool) -> CardId {
    let p = g.actor().unwrap();
    let id = hand(g, p, name);
    let mut mana = cost.colored;
    mana[5] = cost.generic;
    g.state.players[p.index()].mana = mana;
    announce_mutate(g, id, host, cost);
    assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
    pass_pair(g);
    act(g, Action::ChooseMutationPlacement { on_top });
    order_triggers(g);
    assert_eq!(g.object_view(id).zone, Zone::Outside);
    id
}

fn order_departure(g: &mut Game) {
    for _ in 0..8 {
        if g.observe(g.actor().unwrap())
            .merge_ordering_choice
            .is_none()
        {
            return;
        }
        choose(g, |a| matches!(a, Action::ChooseMergeOrder { .. }));
    }
    panic!("unexpected number of components");
}

#[path = "iko_cards_a/spells.rs"]
mod spells;

#[path = "iko_cards_a/statics.rs"]
mod statics;

#[path = "iko_cards_a/choices.rs"]
mod choices;
