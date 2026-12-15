//! Green and multicolored Ikoria scenarios using the shared legal-action fixtures.
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

mod support;
use support::*;

#[path = "iko_cards_c/cycling.rs"]
mod cycling;
#[path = "iko_cards_c/green.rs"]
mod green;

fn resolve(g: &mut Game) {
    act(g, Action::Pass);
    act(g, Action::Pass);
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn aim(g: &mut Game, t: Target) {
    act(g, Action::ChooseTarget { target: t });
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
}

fn branch(g: &mut Game, action: Action) {
    let before = g.snapshot();
    let legal = g.legal_actions();
    let at = legal
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?} in {legal:?}"));
    let mut other = g.clone();
    other
        .apply_index(other.actor().unwrap(), other.revision(), at)
        .unwrap();
    assert_eq!(g.snapshot(), before);
    act(g, action);
    let after = g.snapshot();
    assert_eq!(other.snapshot(), after);
    other.restore(&before).unwrap();
    assert_eq!(other.snapshot(), before);
    assert_eq!(g.snapshot(), after);
}

fn attack(g: &mut Game, attackers: &[CardId]) {
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for &card in attackers {
        act(g, Action::Attack { card });
    }
    act(g, Action::FinishAttackers);
}

#[path = "iko_cards_c/mutation.rs"]
mod mutation;

fn mutate_action(g: &Game, card: CardId, generic: u32, colored: Mana) -> Action {
    Action::AnnounceMutate {
        card,
        face: CastFace::Normal,
        cost: ManaCost { generic, colored },
        origin: if g.object_view(card).zone == Zone::Graveyard {
            PaidCastOrigin::GraveyardMutate
        } else {
            PaidCastOrigin::Ordinary
        },
        flash_surcharge: false,
    }
}

fn triggers(g: &mut Game) {
    for _ in 0..8 {
        if !matches!(g.state.pending, Pending::OrderTriggers { .. }) {
            return;
        }
        choose(g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    panic!("unexpected number of simultaneous triggers");
}

fn mutate(g: &mut Game, card: CardId, host: CardId, generic: u32, colored: Mana, on_top: bool) {
    let before = g.object_ref(host);
    let announce = mutate_action(g, card, generic, colored);
    act(g, announce);
    aim(g, Target::Card(host));
    pay(g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().method,
        CastMethod::Mutate
    );
    resolve(g);
    act(g, Action::ChooseMutationPlacement { on_top });
    assert_eq!(g.object_ref(host), before);
    triggers(g);
}

#[path = "iko_cards_c/hybrid.rs"]
mod hybrid;

fn tokens(g: &Game, p: Player) -> Vec<ObjectView> {
    g.observe(p)
        .objects
        .into_iter()
        .filter(|o| o.zone == Zone::Battlefield && o.is_token() && o.controller == p)
        .collect()
}

#[path = "iko_cards_c/apex.rs"]
mod apex;

fn free(g: &Game, card: CardId) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(card),
        face: CastFace::Normal,
    }
}

fn finish_casts(g: &mut Game) {
    if matches!(g.state.pending, Pending::ResolutionCasts { .. }) {
        act(g, Action::FinishResolutionCasts);
    }
}

#[path = "iko_cards_c/library.rs"]
mod library;

fn recover(g: &Game, card: CardId) -> Action {
    Action::SelectGraveyardReturn {
        object: g.object_ref(card),
    }
}

#[path = "iko_cards_c/graveyard.rs"]
mod graveyard;

#[path = "iko_cards_c/ultimatums.rs"]
mod ultimatums;

fn pick(g: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: g.object_ref(card),
    }
}

#[path = "iko_cards_c/spells.rs"]
mod spells;

fn step(g: &mut Game, step: Step) {
    g.begin_step(step);
    g.prepare_triggers();
}

#[path = "iko_cards_c/mana.rs"]
mod mana;

#[path = "iko_cards_c/costs.rs"]
mod costs;

#[path = "iko_cards_c/walkers.rs"]
mod walkers;

#[path = "iko_cards_c/attacks.rs"]
mod attacks;

#[path = "iko_cards_c/grants.rs"]
mod grants;

#[path = "iko_cards_c/combat.rs"]
mod combat;

#[path = "iko_cards_c/steps.rs"]
mod steps;
