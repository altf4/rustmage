use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn cast_named(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, player, name, Zone::Hand);
    cast(game, id, target);
    id
}

fn pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn resolve(game: &mut Game) {
    for _ in 0..64 {
        if game.outcome().is_some() {
            return;
        }
        match game.state.pending {
            Pending::Priority if game.state.stack.is_empty() && game.state.resolving.is_none() => {
                return;
            }
            Pending::Priority => act(game, Action::Pass),
            Pending::OrderTriggers { .. } => {
                choose(game, |a| matches!(a, Action::PutTrigger { .. }))
            }
            _ => panic!("explicit choice required: {:?}", game.state.pending),
        }
    }
    panic!("resolution did not finish");
}

fn step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.prepare_triggers();
}

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn targets_done(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    targets_done(game);
}

fn costs(game: &mut Game, materials: &[CardId]) {
    let mut rest = materials.iter();
    let mut id = rest.next();
    for _ in 0..20 {
        if game.state.announcing.is_none() {
            assert!(id.is_none());
            return;
        }
        let actions = game.legal_actions();
        if let Some(card) = id {
            let choice = Action::ChooseAdditionalCost {
                object: game.object_ref(*card),
            };
            if actions.contains(&choice) {
                act(game, choice);
                id = rest.next();
                continue;
            }
        }
        if actions.contains(&Action::BeginOrderedCosts) {
            act(game, Action::BeginOrderedCosts);
            continue;
        }
        if let Some(choice) = actions
            .iter()
            .find(|a| matches!(a, Action::ChooseCastCost { .. }))
        {
            act(game, choice.clone());
            continue;
        }
        pay(game);
    }
    panic!("announcement did not finish");
}

fn life(game: &Game, p: Player) -> i128 {
    game.state.players[p.index()].life
}
fn tokens(game: &Game, p: Player, id: u16) -> Vec<CardId> {
    game.observe(p)
        .objects
        .iter()
        .filter(|o| {
            o.zone == Zone::Battlefield
                && o.controller == p
                && o.is_token()
                && o.card.index() == usize::from(id)
        })
        .map(|o| o.id)
        .collect()
}
fn attack(game: &mut Game, ids: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in ids {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[path = "mid_cards_black_red/life_and_death.rs"]
mod life_and_death;

fn damage(g: &mut Game, source: CardId, target: Target, amount: i128, combat: bool) {
    let source = g.damage_source(source);
    g.apply_damage_batch(&[DamageEvent {
        source,
        target,
        amount,
        combat,
        preventable: true,
    }]);
    g.state_based_actions();
    g.prepare_triggers();
}

#[path = "mid_cards_black_red/day_and_night.rs"]
mod day_and_night;

#[path = "mid_cards_black_red/graveyard_and_hand.rs"]
mod graveyard_and_hand;

#[path = "mid_cards_black_red/fire_and_combat.rs"]
mod fire_and_combat;

#[path = "mid_cards_black_red/transform_and_relics.rs"]
mod transform_and_relics;
