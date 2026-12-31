//! Green and multicolor Eldrazi and their colorless support.
use crate::support::*;
use rustmage_core::{cards::authored::CardRules, cards::*, engine::*};

#[test]
fn sire_exiles_from_the_land_entrant_after_that_land_changes_control() {
    const STEAL_LAND: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::Single(TargetSpec::one(TargetRule::LAND)),
            &[Instruction::GainControl {
                subject: Subject::Targets,
                controller: PlayerSet::Controller,
            }],
        ),
        ..CardRules::EMPTY
    };
    let opt = Card::from_name("Opt").unwrap();
    let _rules = fixture_rules::activate(&[(opt, &STEAL_LAND)]);
    let opponent = Player::P0;
    let controller = opponent.other();
    let mut game = scenario(opponent);
    let sire = put(
        &mut game,
        controller,
        "Sire of Stagnation",
        Zone::Battlefield,
    );
    assert_eq!(game.object_view(sire).colors, 0);
    let land = put(&mut game, opponent, "Island", Zone::Hand);
    let steal = spawn(&mut game, controller, opt, Zone::Hand);
    let exiled = ["Mountain", "Swamp"].map(|name| put(&mut game, opponent, name, Zone::Library));
    let drawn = ["Plains", "Forest"].map(|name| put(&mut game, controller, name, Zone::Library));

    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.object_view(land).controller, opponent);
    assert_eq!(game.state.stack.len(), 1);
    assert_eq!(game.state.stack[0].controller, controller);
    assert_eq!(game.actor(), Some(opponent));
    act(&mut game, Action::Pass);
    cast(&mut game, steal, Some(Target::Card(land)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert_eq!(game.object_view(land).controller, controller);
    assert_eq!(game.state.stack.len(), 1);
    for id in exiled.into_iter().chain(drawn) {
        assert_eq!(game.object_view(id).zone, Zone::Library);
    }
    settle(&mut game);
    for id in exiled {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
        assert!(
            game.observe(controller)
                .objects
                .iter()
                .any(|object| object.id == id)
        );
    }
    for id in drawn {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
}

#[test]
fn sire_triggers_once_per_land_in_an_opposing_batch_and_ignores_own_lands() {
    let opponent = Player::P1;
    let player = opponent.other();
    let mut game = scenario(opponent);
    put(&mut game, player, "Sire of Stagnation", Zone::Battlefield);
    let route = put(&mut game, opponent, "Migration Path", Zone::Hand);
    let basics = ["Mountain", "Swamp"].map(|name| put(&mut game, opponent, name, Zone::Library));
    let draw = ["Plains", "Forest", "Island", "Mountain"]
        .map(|name| put(&mut game, player, name, Zone::Library));
    cast(&mut game, route, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for card in basics {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    let exiled: Vec<_> = game.state.players[opponent.index()]
        .library
        .iter()
        .rev()
        .take(4)
        .copied()
        .collect();
    settle(&mut game);
    for id in exiled {
        assert_eq!(game.object_view(id).zone, Zone::Exile);
    }
    for id in draw {
        assert_eq!(game.object_view(id).zone, Zone::Hand);
    }
    for id in basics {
        assert!(game.object_view(id).tapped);
    }

    let mut own = scenario(player);
    put(&mut own, player, "Sire of Stagnation", Zone::Battlefield);
    let land = put(&mut own, player, "Island", Zone::Hand);
    act(&mut own, Action::PlayLand { card: land });
    assert!(own.state.stack.is_empty());
    assert_eq!(own.state.players[player.index()].cards_drawn_this_turn, 0);
}
