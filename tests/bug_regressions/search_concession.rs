use crate::support::*;
use rustmage::{
    Action, Game, Outcome,
    Player::{P0, P1},
    Zone,
};

#[allow(dead_code)]
#[path = "../support/iko.rs"]
mod shared;

fn finish_search(spell: &str, selected: &[&str]) -> Game {
    let mut game = scenario(P0);
    let spell = put(&mut game, P0, spell, Zone::Hand);
    let cards: Vec<_> = selected
        .iter()
        .map(|name| put(&mut game, P0, name, Zone::Library))
        .collect();
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in cards {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    game
}

fn concede(mut game: Game) {
    shared::branch(&mut game, Action::Concede);
    for viewer in [P0, P1] {
        let view = game.observe(viewer);
        assert_eq!(view.outcome, Some(Outcome::Winner(P1)));
        assert_eq!(view.actor, None);
        assert!(view.actions.is_empty());
        assert!(view.search_choice.is_none());
        assert!(view.search_destination_choice.is_none());
        assert!(view.search_distribution.is_none());
    }
}

#[test]
fn cultivate_concession_ends_land_distribution() {
    let game = finish_search("Cultivate", &["Forest", "Island"]);
    for viewer in [P0, P1] {
        let choice = game.observe(viewer).search_distribution.unwrap();
        assert_eq!(choice.player, P0);
        assert_eq!(choice.candidates.len(), 2);
    }
    concede(game);
}

#[test]
fn dinas_guidance_concession_ends_destination_choice() {
    let game = finish_search("Dina's Guidance", &["Grizzly Bears"]);
    for viewer in [P0, P1] {
        let choice = game.observe(viewer).search_destination_choice.unwrap();
        assert_eq!(choice.player, P0);
        assert_eq!(choice.cards.len(), 1);
    }
    concede(game);
}
