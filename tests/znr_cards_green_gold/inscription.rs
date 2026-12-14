//! Inscription of Abundance's printed mode order and live, target-relative power.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn life(game: &Game, p: Player) -> i128 {
    game.observe(p).players[p.index()].life
}

#[test]
fn inscription_of_abundance_uses_the_target_players_power_after_counters_and_before_fight() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Inscription of Abundance", Zone::Hand);
    let fighter = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let largest = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    game.add_counter(largest, CounterKind::PlusOne, 8);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 7 });
    reject(&mut game, Action::ChooseKicker { pay: false });
    act(&mut game, Action::ChooseKicker { pay: true });
    act(&mut game, target(enemy));
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(&mut game, target(fighter));
    act(&mut game, target(enemy));
    pay(&mut game);

    let mut missing_fighter = game.clone();
    missing_fighter.move_object(fighter, Zone::Exile);
    settle(&mut missing_fighter);
    assert_eq!(missing_fighter.object_view(enemy).damage, 0);
    assert_eq!(life(&missing_fighter, p.other()), STARTING_LIFE + 4);

    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE + 4);
    assert_eq!(life(&game, p), STARTING_LIFE);
    assert_eq!(game.object_view(fighter).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enemy).damage, 2);
}

#[test]
fn inscription_of_abundance_allows_zero_kicked_modes_and_zero_life_for_no_creatures() {
    let p = Player::P1;
    for mode in [0, 2] {
        let mut game = scenario(p);
        let spell = put(&mut game, p, "Inscription of Abundance", Zone::Hand);
        put(&mut game, p, "Hill Giant", Zone::Battlefield);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        if mode == 0 {
            reject(&mut game, Action::ChooseKicker { pay: false });
        }
        act(&mut game, Action::ChooseKicker { pay: mode == 0 });
        if mode == 2 {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(p.other()),
                },
            );
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(life(&game, p.other()), STARTING_LIFE);
        assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
    }
}
