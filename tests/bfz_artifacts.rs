use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn equip(game: &mut Game, equipment: CardId, bearer: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card: equipment,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(bearer),
        },
    );
    pay(game);
    settle(game);
    assert_eq!(
        game.object_view(equipment).attached_to,
        Some(game.object_ref(bearer))
    );
}

#[test]
fn aligned_network_uses_live_power_for_all_creatures_and_returns_its_exact_exiles() {
    let player = Player::P0;
    let mut game = scenario(player);
    let network = put(&mut game, player, "Aligned Hedron Network", Zone::Hand);
    let large = put(&mut game, player, "Baneslayer Angel", Zone::Battlefield);
    let other_large = put(
        &mut game,
        player.other(),
        "Colossal Dreadmaw",
        Zone::Battlefield,
    );
    let small = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let unrelated = put(&mut game, player.other(), "Baneslayer Angel", Zone::Exile);
    cast(&mut game, network, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut departed = game.clone();
    departed.move_object(network, Zone::Graveyard);
    settle(&mut departed);
    assert!(departed.on_battlefield(large));
    assert!(departed.on_battlefield(other_large));

    settle(&mut game);
    assert_eq!(game.object_view(large).zone, Zone::Exile);
    assert_eq!(game.object_view(other_large).zone, Zone::Exile);
    assert!(game.on_battlefield(small));
    game.move_object(network, Zone::Graveyard);
    settle(&mut game);
    assert!(game.on_battlefield(large));
    assert!(game.on_battlefield(other_large));
    assert_eq!(game.object_view(large).controller, player);
    assert_eq!(game.object_view(other_large).controller, player.other());
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);
}

#[test]
fn pathway_arrows_grants_the_bearer_an_ability_and_taps_only_a_colorless_creature_hit() {
    let player = Player::P1;
    let mut game = scenario(player);
    let arrows = put(&mut game, player, "Pathway Arrows", Zone::Battlefield);
    let bearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let colorless = put(&mut game, player.other(), "Ornithopter", Zone::Battlefield);
    let colored = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    equip(&mut game, arrows, bearer);
    for (target, shielded, tapped, damage) in [
        (colorless, false, true, 1),
        (colored, false, false, 1),
        (colorless, true, false, 0),
    ] {
        let mut branch = game.clone();
        if shielded {
            branch.add_counter(target, CounterKind::Shield, 1);
        }
        choose(
            &mut branch,
            |action| matches!(action, Action::AnnounceActivate { card, .. } if *card == bearer),
        );
        act(
            &mut branch,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        pay(&mut branch);
        assert!(branch.object_view(bearer).tapped);
        assert!(!branch.object_view(arrows).tapped);
        branch.move_object(arrows, Zone::Graveyard);
        settle(&mut branch);
        let after = branch.object_view(target);
        assert_eq!((after.tapped, after.damage), (tapped, damage));
    }
}
