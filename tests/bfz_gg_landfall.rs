//! Green and multicolor landfall and land animation.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn omnath_creates_red_green_elementals_and_two_deaths_deal_three_each() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let omnath = put(&mut game, player, "Omnath, Locus of Rage", Zone::Hand);
    cast(&mut game, omnath, None);
    settle(&mut game);
    assert_eq!(stats(&game, omnath), (5, 5));

    let land = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let elemental = tokens[0];
    assert_eq!(stats(&game, elemental), (5, 5));
    let token = game.object_view(elemental);
    assert_eq!(token.card, Card::from_catalogue_id(18694));
    assert_eq!(token.colors, colors::RED | colors::GREEN);
    assert!(token.has_subtype("Elemental"));

    put(&mut game, player, "Hill Giant", Zone::Battlefield);
    put(&mut game, enemy, "Creeping Trailblazer", Zone::Battlefield);
    let wrath = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, wrath, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    for recipient in [player, enemy] {
        if matches!(game.state.pending, Pending::OrderTriggers { .. }) {
            choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            });
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(recipient),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
    }
    assert_eq!(game.object_view(omnath).zone, Zone::Graveyard);
    assert!(!game.on_battlefield(elemental));
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 17);
    assert_eq!(game.state.players[enemy.index()].life, 17);
}

#[test]
fn nissas_renewal_batches_tapped_basics_for_both_landfall_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let leopard = put(&mut game, player, "Scythe Leopard", Zone::Battlefield);
    let rumbler = put(&mut game, player, "Grove Rumbler", Zone::Battlefield);
    let basics =
        ["Forest", "Plains", "Island"].map(|name| put(&mut game, player, name, Zone::Library));
    let nonbasic = put(&mut game, player, "Hallowed Fountain", Zone::Library);
    let renewal = put(&mut game, player, "Nissa's Renewal", Zone::Hand);
    cast(&mut game, renewal, None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);

    assert!(game.observe(player).search_choice.is_some());
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    let rng = game.state.rng;
    let mut zero = game.clone();
    act(&mut zero, Action::FinishSearch);
    settle(&mut zero);
    assert_ne!(zero.state.rng, rng);
    assert_eq!(zero.state.players[player.index()].life, 27);
    assert_eq!(stats(&zero, leopard), (1, 1));
    assert_eq!(stats(&zero, rumbler), (3, 3));

    for card in basics {
        act(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::FinishSearch);
    assert_ne!(game.state.rng, rng);
    for basic in basics {
        let land = game.object_view(basic);
        assert_eq!(land.zone, Zone::Battlefield);
        assert!(land.tapped);
    }
    assert_eq!(stats(&game, leopard), (1, 1));
    for _ in 0..5 {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 6);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 27);
    assert_eq!(stats(&game, leopard), (4, 4));
    assert_eq!(stats(&game, rumbler), (9, 9));
    assert!(game.keywords(rumbler).contains(Keywords::TRAMPLE));
    game.finish_cleanup();
    assert_eq!(stats(&game, leopard), (1, 1));
    assert_eq!(stats(&game, rumbler), (3, 3));
}

#[test]
fn oran_rief_hydra_remembers_a_departed_forest_dual_but_island_gives_one_counter() {
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let hydra = put(&mut game, player, "Oran-Rief Hydra", Zone::Battlefield);
    let island = put(&mut game, player, "Island", Zone::Hand);
    let forest = put(&mut game, player, "Breeding Pool", Zone::Hand);
    let bounce = put(&mut game, enemy, "Boomerang", Zone::Hand);

    let mut one = game.clone();
    act(&mut one, Action::PlayLand { card: island });
    settle(&mut one);
    assert_eq!(one.counter_count(hydra, CounterKind::PlusOne), 1);

    act(&mut game, Action::PlayLand { card: forest });
    if game
        .legal_actions()
        .contains(&Action::ChooseEntryLife { pay: false })
    {
        act(&mut game, Action::ChooseEntryLife { pay: false });
    }
    assert!(game.has_subtype(forest, "Forest"));
    act(&mut game, Action::Pass);
    cast(&mut game, bounce, Some(Target::Card(forest)));
    settle(&mut game);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 2);
}
