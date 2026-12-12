use crate::support::*;
use rustmage_core::engine::ability_world::CharacteristicWorld;
use rustmage_core::engine::funding::{FundingGoal, FundingState};
use rustmage_core::engine::*;

pub(crate) fn check(creature_name: &str, aura_name: &str) {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Vraska, the Silencer", Zone::Battlefield);
    let source = put(&mut game, player.other(), creature_name, Zone::Battlefield);
    let aura = put(&mut game, player, aura_name, Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(source)));
    settle(&mut game);
    let kill = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(source)));
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    // Gloomshrieker can retrieve the spent Aura on reentry.
    let target = Action::ChooseTarget {
        target: Target::Card(aura),
    };
    if game.legal_actions().contains(&target) {
        act(&mut game, target);
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
    }
    settle(&mut game);
    let treasure = game.object_view(source);
    assert_eq!(treasure.kinds, 16);
    assert!(treasure.has_subtype("Treasure"));
    assert_eq!(treasure.controller, player);
    assert!(treasure.tapped);
    game.state.objects[source as usize].tapped = false;
    let world = FundingState::from_game(
        &game,
        &FundingGoal {
            actor: player,
            required: [0; 6],
            generic: 0,
            reserve: None,
            source: None,
        },
    );
    assert!(
        world.cost_departures(&[treasure.reference], Zone::Graveyard, &mut |next| {
            assert_eq!(next.object(source).zone, Zone::Exile);
            true
        })
    );

    // Pay using the returned Treasure's own granted sacrifice ability.
    let production = [1, 0, 0, 0, 0, 0];
    let tap = Action::TapGrantedMana {
        card: source,
        grantor: treasure.reference,
        production,
    };
    let index = game.legal_actions().iter().position(|a| *a == tap).unwrap();
    let both = game.snapshot();
    let mut indexed = game.clone();
    indexed
        .apply_index(player, indexed.revision(), index)
        .unwrap();
    act(&mut game, tap);
    assert_eq!(game.snapshot(), indexed.snapshot());
    if matches!(game.state.pending, Pending::EffectMana { .. }) {
        act(&mut game, Action::ChooseMana { production });
    }
    assert_eq!(game.object_view(source).zone, Zone::Exile);
    game.restore(&both).unwrap();
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
}
