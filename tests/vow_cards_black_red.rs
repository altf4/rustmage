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
