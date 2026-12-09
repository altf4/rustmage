//! Outcome checks for inherited entries with no other focused card scenario.

use crate::support::*;
use rustmage as _;
use rustmage_core::engine::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn elspeths_smite_marks_only_a_combat_creature_for_exile_that_turn() {
    let attacker = Player::P0;
    let defender = attacker.other();
    for (name, immediate) in [("Hill Giant", true), ("Ghalta, Primal Hunger", false)] {
        let mut game = scenario(attacker);
        let creature = put(&mut game, attacker, name, Zone::Battlefield);
        let smite = put(&mut game, defender, "Elspeth's Smite", Zone::Hand);
        let idle = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
        let murder = put(&mut game, defender, "Murder", Zone::Hand);
        game.state.step = Step::BeginCombat;
        pass_pair(&mut game);
        act(&mut game, Action::Attack { card: creature });
        act(&mut game, Action::FinishAttackers);
        act(&mut game, Action::Pass);
        game.state.players[defender.index()].mana = [1, 0, 2, 0, 0, 1];
        act(&mut game, Action::AnnounceCast { card: smite });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(idle),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(creature),
            },
        );
        pay(&mut game);
        settle(&mut game);
        if !immediate {
            assert_eq!(game.object_view(creature).damage, 3);
            if game.actor() != Some(defender) {
                act(&mut game, Action::Pass);
            }
            cast(&mut game, murder, Some(Target::Card(creature)));
            settle(&mut game);
        }
        assert_eq!(game.object_view(creature).zone, Zone::Exile);
        assert!(game.on_battlefield(idle));
    }
}

#[test]
fn wary_thespian_surveys_on_actual_entry_and_death() {
    let player = Player::P1;
    let mut game = scenario(player);
    let cat = put(&mut game, player, "Wary Thespian", Zone::Hand);
    let bottom = put(&mut game, player, "Island", Zone::Library);
    let top = put(&mut game, player, "Swamp", Zone::Library);
    let shock = put(&mut game, player, "Shock", Zone::Hand);

    cast(&mut game, cat, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(stats(&game, cat), (3, 1));
    assert!(game.has_subtype(cat, "Cat") && game.has_subtype(cat, "Druid"));
    assert!(game.observe(player.other()).library_choice.is_none());
    let mill = |card| Action::ArrangeLibrary {
        card,
        destination: LibraryDestination::Graveyard,
    };
    reject(&mut game, mill(bottom));
    act(&mut game, mill(top));
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bottom).zone, Zone::Library);

    cast(&mut game, shock, Some(Target::Card(cat)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, mill(bottom));
    assert_eq!(game.object_view(cat).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bottom).zone, Zone::Graveyard);
}
