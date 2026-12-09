//! Rules scenarios for ONE's black cards at collector numbers 92–105.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn infectious_inquiry_enables_feed_and_the_graveyard_activation() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let gladiator = put(&mut game, player, "Fleshless Gladiator", Zone::Graveyard);
    let inquiry = put(&mut game, player, "Infectious Inquiry", Zone::Hand);
    let feed = put(&mut game, player, "Feed the Infection", Zone::Hand);
    let activation = Action::AnnounceActivate {
        card: gladiator,
        ability: 0,
        counter_payment: Counters::default(),
    };
    game.state.players[opponent.index()].poison_counters = 2;
    reject(&mut game, activation.clone());
    let mut uncorrupted = game.clone();
    cast(&mut uncorrupted, feed, None);
    settle(&mut uncorrupted);
    assert_eq!(uncorrupted.state.players[opponent.index()].life, 20);

    cast(&mut game, inquiry, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 3);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);
    assert_eq!(game.state.players[player.index()].life, 18);
    cast(&mut game, feed, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 5);
    assert_eq!(game.state.players[player.index()].life, 15);
    assert_eq!(game.state.players[opponent.index()].life, 17);
    act(&mut game, activation);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(gladiator).tapped);
    assert_eq!(game.object_view(gladiator).zone, Zone::Battlefield);
    assert_eq!(game.state.players[player.index()].life, 14);
}

#[test]
fn geth_reanimates_with_a_negative_anthem_and_exact_departure_replacement() {
    let player = Player::P1;
    let mut game = scenario(player);
    let geth = put(
        &mut game,
        player,
        "Geth, Thane of Contracts",
        Zone::Battlefield,
    );
    let angel = put(&mut game, player, "Serra Angel", Zone::Graveyard);
    let alien = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: geth,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(alien),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(angel),
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(geth).tapped);
    assert_eq!(game.stats(geth).power, 3);
    assert_eq!(
        (game.stats(angel).power, game.stats(angel).toughness),
        (3, 3)
    );
    game.move_object(geth, Zone::Graveyard);
    assert_eq!(game.stats(angel).power, 4);
    game.move_object(angel, Zone::Hand);
    assert_eq!(game.object_view(angel).zone, Zone::Exile);
    game.move_object(angel, Zone::Battlefield);
    game.move_object(angel, Zone::Hand);
    assert_eq!(game.object_view(angel).zone, Zone::Hand);
}

#[test]
fn karumonix_only_grants_to_other_controlled_rats_and_privately_selects_any_rat() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let rat = put(&mut game, player, "Blightbelly Rat", Zone::Battlefield);
    let foreign_rat = put(&mut game, opponent, "Blightbelly Rat", Zone::Battlefield);
    let syphoner = put(&mut game, player, "Pestilent Syphoner", Zone::Battlefield);
    let first = put(&mut game, player, "Blightbelly Rat", Zone::Library);
    let second = put(&mut game, player, "Chittering Skitterling", Zone::Library);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let king = put(&mut game, player, "Karumonix, the Rat King", Zone::Hand);
    cast(&mut game, king, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(king).toxic, 1);
    assert_eq!(game.object_view(rat).toxic, 2);
    assert_eq!(game.object_view(foreign_rat).toxic, 1);
    assert_eq!(game.object_view(syphoner).toxic, 1);
    assert!(game.keywords(syphoner).contains(Keywords::FLYING));
    pass_pair(&mut game);
    assert!(game.observe(player).library_selection.is_some());
    assert!(game.observe(opponent).library_selection.is_none());
    let choice = game.snapshot();
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    assert_eq!(decline.hand_count(player), 0);
    reject(&mut game, Action::SelectLibrary { card: forest });
    for card in [first, second] {
        act(&mut game, Action::SelectLibrary { card });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.hand_count(player), 2);
    assert_eq!(game.object_view(forest).zone, Zone::Library);
    decline.restore(&choice).unwrap();
    assert_eq!(decline.snapshot(), choice);
}

#[test]
fn necrosquito_counts_creature_and_artifact_once_each_but_not_exiles() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Necrosquito", Zone::Hand);
    let artifact_creature = put(&mut game, player, "Gingerbrute", Zone::Battlefield);
    let equipment = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let other = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, source, None);
    settle(&mut game);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    assert_eq!(
        (game.stats(source).power, game.stats(source).toughness),
        (2, 2)
    );
    game.move_object(artifact_creature, Zone::Graveyard);
    game.move_object(equipment, Zone::Graveyard);
    game.move_object(other, Zone::Exile);
    game.prepare_triggers();
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(
        (game.stats(source).power, game.stats(source).toughness),
        (4, 4)
    );
}

#[test]
fn offer_immortality_preserves_obliterator_and_its_damage_receipt() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let obliterator = put(
        &mut game,
        player,
        "Phyrexian Obliterator",
        Zone::Battlefield,
    );
    let offer = put(&mut game, player, "Offer Immortality", Zone::Hand);
    let source = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    cast(&mut game, offer, Some(Target::Card(obliterator)));
    settle(&mut game);
    assert!(
        game.keywords(obliterator).contains(
            Keywords::TRAMPLE
                .union(Keywords::DEATHTOUCH)
                .union(Keywords::INDESTRUCTIBLE)
        )
    );
    let damage_source = game.damage_source(source);
    game.apply_damage_batch(&[DamageEvent {
        source: damage_source,
        target: Target::Card(obliterator),
        amount: 5,
        combat: false,
        preventable: true,
    }]);
    assert!(!game.advance_replacements(false));
    game.state_based_actions();
    game.prepare_triggers();
    assert!(game.on_battlefield(obliterator));
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    for card in [source, land] {
        let object = game.object_ref(card);
        act(&mut game, Action::Sacrifice { object });
        assert_eq!(game.object_view(obliterator).zone, Zone::Battlefield);
    }
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
}

#[test]
fn phyrexian_arena_adds_a_card_to_the_duress_controllers_hand() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Phyrexian Arena", Zone::Battlefield);
    let duress = put(&mut game, player, "Duress", Zone::Library);
    let retained = put(&mut game, opponent, "Pestilent Syphoner", Zone::Hand);
    let discarded = put(&mut game, opponent, "Infectious Inquiry", Zone::Hand);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 19);
    assert_eq!(game.object_view(duress).zone, Zone::Hand);
    game.begin_step(Step::Main1);
    cast(&mut game, duress, Some(Target::Player(opponent)));
    pass_pair(&mut game);
    let object = game.object_ref(retained);
    reject(&mut game, Action::ChooseRevealedDiscard { object });
    let object = game.object_ref(discarded);
    act(&mut game, Action::ChooseRevealedDiscard { object });
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(game.object_view(retained).zone, Zone::Hand);
}

#[test]
fn gulping_scraptrap_proliferates_twice_and_nimraiser_has_a_mana_value_ceiling() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let scraptrap = put(&mut game, player, "Gulping Scraptrap", Zone::Hand);
    let paladin = put(&mut game, player, "Nimraiser Paladin", Zone::Hand);
    let rat = put(&mut game, player, "Blightbelly Rat", Zone::Graveyard);
    game.state.players[opponent.index()].poison_counters = 1;
    cast(&mut game, scraptrap, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    game.move_object(scraptrap, Zone::Graveyard);
    game.prepare_triggers();
    pass_pair(&mut game);
    act(&mut game, Action::ProliferatePlayer { player: opponent });
    act(&mut game, Action::FinishProliferate);
    assert_eq!(game.state.players[opponent.index()].poison_counters, 3);

    cast(&mut game, paladin, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(scraptrap),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rat),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(rat).zone, Zone::Hand);
    assert_eq!(game.object_view(paladin).toxic, 2);
}
