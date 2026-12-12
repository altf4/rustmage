use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const BLOOD: Card = Card::from_catalogue_id(5346);
const ZOMBIE: Card = Card::from_catalogue_id(5258);

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}
fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn declared_attack(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}
fn tokens(game: &Game, player: Player, definition: Card) -> Vec<CardId> {
    game.state
        .objects
        .iter()
        .enumerate()
        .filter_map(|(index, o)| {
            (o.zone == Zone::Battlefield
                && o.controller == player
                && o.is_token()
                && o.card == definition)
                .then_some(index as CardId)
        })
        .collect()
}
fn cast_named(game: &mut Game, owner: Player, name: &str, target: Option<Target>) -> CardId {
    let id = put(game, owner, name, Zone::Hand);
    cast(game, id, target);
    id
}
fn life_total(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}
fn damage(game: &mut Game, source: CardId, target: Target, amount: i128, combat: bool) {
    let actor = game.damage_source(source);
    game.apply_damage_batch(&[DamageEvent {
        source: actor,
        target,
        amount,
        combat,
        preventable: true,
    }]);
    game.state_based_actions();
    game.prepare_triggers();
}

#[path = "vow_cards_black_red/blood.rs"]
mod blood;
#[path = "vow_cards_black_red/cleave_exploit.rs"]
mod cleave_exploit;
#[path = "vow_cards_black_red/werewolves.rs"]
mod werewolves;

fn step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.prepare_triggers();
}

fn pay_with(game: &mut Game, materials: &[CardId]) {
    let mut next = 0;
    for _ in 0..16 {
        if game.state.announcing.is_none() {
            assert_eq!(next, materials.len());
            return;
        }
        let actions = game.legal_actions();
        if let Some(&id) = materials.get(next) {
            let action = Action::ChooseAdditionalCost {
                object: game.object_ref(id),
            };
            if actions.contains(&action) {
                act(game, action);
                next += 1;
                continue;
            }
        }
        if actions.contains(&Action::BeginOrderedCosts) {
            act(game, Action::BeginOrderedCosts);
            continue;
        }
        if let Some(action) = actions
            .iter()
            .find(|a| matches!(a, Action::ChooseCastCost { .. }))
        {
            act(game, action.clone());
            continue;
        }
        pay(game);
    }
    panic!("initial costs did not finish");
}
#[path = "vow_cards_black_red/black.rs"]
mod black;
#[path = "vow_cards_black_red/cemetery_walkers.rs"]
mod cemetery_walkers;
#[path = "vow_cards_black_red/red.rs"]
mod red;
#[path = "vow_cards_black_red/transforms.rs"]
mod transforms;
