use crate::flows::{
    announce_activation, apply_raw_and_index, attack, checkpoint, choose_targets, resolve,
    start_step, tokens,
};
use crate::support::*;
use crate::{activate, cast_named};
use rustmage_core::{cards::*, engine::*};

#[test]
fn pilferer_draws_from_paid_untap_and_an_opponents_exile_cast() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spirit = put(&mut game, player, "Ghostly Pilferer", Zone::Battlefield);
    let fodder = put(&mut game, player, "Forest", Zone::Hand);
    game.state.objects[spirit as usize].tapped = true;
    cast_named(&mut game, "Shore Up", Some(Target::Card(spirit)));
    checkpoint(&mut game, Action::DeclineResolutionMana);
    assert!(!game.object_view(spirit).tapped);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    resolve(&mut decline);
    assert_eq!(
        decline.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    let payment = game
        .legal_actions()
        .into_iter()
        .find(|a| matches!(a, Action::PayResolutionMana { .. }))
        .unwrap();
    apply_raw_and_index(&mut game, payment);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    announce_activation(&mut game, spirit, 0);
    let object = game.object_ref(fodder);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(fodder).zone, Zone::Graveyard);
    assert!(game.keywords(spirit).contains(Keywords::CANT_BE_BLOCKED));

    act(&mut game, Action::Pass);
    cast_named(&mut game, "Shock", Some(Target::Player(player)));
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    act(&mut game, Action::Pass);
    let spell = put(&mut game, opponent, "Shock", Zone::Exile);
    game.grant_exile_play_permission(opponent, game.object_ref(spell), false);
    act(&mut game, Action::AnnounceExile { card: spell });
    choose_targets(&mut game, &[Target::Player(player)]);
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn freebooter_reveals_the_whole_hand_and_returns_only_its_linked_exile() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, opponent, "Forest", Zone::Hand);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Hand);
    let spell = put(&mut game, opponent, "Negate", Zone::Hand);
    let unrelated = put(&mut game, opponent, "Shock", Zone::Exile);
    let pirate = cast_named(&mut game, "Kitesail Freebooter", None);
    let target = Action::ChooseTarget {
        target: Target::Player(opponent),
    };
    checkpoint(&mut game, target);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    choose_targets(&mut game, &[Target::Player(opponent)]);
    assert!(game.keywords(pirate).contains(Keywords::FLYING));
    assert!(game.observe(player).known_hand.is_empty());

    let mut departed = game.clone();
    departed.move_object(pirate, Zone::Graveyard);
    resolve(&mut departed);
    assert_eq!(departed.object_view(spell).zone, Zone::Hand);
    assert!(
        departed
            .observe(player)
            .known_hand
            .contains(&departed.object_ref(spell))
    );

    let spell_ref = game.object_ref(spell);
    let selection = Action::ChooseHandCard {
        object: Some(spell_ref),
    };
    checkpoint(&mut game, selection.clone());
    let known = game.observe(player).known_hand;
    for card in [land, creature, spell] {
        assert!(known.contains(&game.object_ref(card)));
    }
    for card in [land, creature] {
        let reference = game.object_ref(card);
        reject(
            &mut game,
            Action::ChooseHandCard {
                object: Some(reference),
            },
        );
    }
    reject(&mut game, Action::ChooseHandCard { object: None });
    apply_raw_and_index(&mut game, selection);
    resolve(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    let exile = game.observe(opponent).exile_links;
    assert_eq!(exile[0].source, game.object_ref(pirate));
    assert_eq!(exile[0].exiled, game.object_ref(spell));
    game.move_object(pirate, Zone::Graveyard);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);
}

#[test]
fn harbinger_keeps_its_damage_sized_look_private_until_it_reveals_the_pick() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let harbinger = put(&mut game, player, "Garruk's Harbinger", Zone::Battlefield);
    let below = put(&mut game, player, "Serra Angel", Zone::Library);
    let beast = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let land = put(&mut game, player, "Forest", Zone::Library);
    let wrong = put(&mut game, player, "The Eternal Wanderer", Zone::Library);
    let garruk = put(&mut game, player, "Garruk, Unleashed", Zone::Library);
    assert!(
        game.keywords(harbinger)
            .contains(Keywords::hexproof_from_color(ChoiceColor::Black))
    );

    attack(&mut game, harbinger);
    let choose_garruk = Action::SelectLibrary { card: garruk };
    checkpoint(&mut game, choose_garruk.clone());
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 4);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        4
    );
    assert!(game.observe(opponent).library_selection.is_none());
    for card in [below, land, wrong] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    assert!(
        game.legal_actions()
            .contains(&Action::SelectLibrary { card: beast })
    );
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    resolve(&mut declined);
    assert_eq!(declined.object_view(garruk).zone, Zone::Library);

    apply_raw_and_index(&mut game, choose_garruk);
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(garruk).zone, Zone::Hand);
    assert!(
        game.observe(opponent)
            .known_hand
            .contains(&game.object_ref(garruk))
    );
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&below)
    );
}

#[test]
fn draw_two_grows_the_sage_and_jolrael_freezes_the_hand_size_for_current_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sage = put(&mut game, player, "Gnarled Sage", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(bear, CounterKind::PlusOne, 1);
    cast_named(&mut game, "Revitalize", None);
    resolve(&mut game);
    assert_eq!(stats(&game, sage), (4, 4));
    assert!(game.keywords(sage).contains(Keywords::REACH));
    assert!(!game.keywords(sage).contains(Keywords::VIGILANCE));
    let jolrael = put(
        &mut game,
        player,
        "Jolrael, Mwonvuli Recluse",
        Zone::Battlefield,
    );
    for _ in 0..2 {
        cast_named(&mut game, "Revitalize", None);
        resolve(&mut game);
    }
    let cat = tokens(&game, player, Card::from_catalogue_id(9301));
    assert_eq!(cat.len(), 1);
    assert_eq!(stats(&game, cat[0]), (2, 2));
    assert_eq!(stats(&game, sage), (4, 6));
    assert!(game.keywords(sage).contains(Keywords::VIGILANCE));

    activate(&mut game, jolrael, &[]);
    assert_eq!(stats(&game, jolrael), (3, 3));
    assert_eq!(stats(&game, sage), (3, 5));
    assert_eq!(stats(&game, bear), (4, 4));
    let new = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let drawn = game
        .state
        .objects
        .iter()
        .enumerate()
        .find_map(|(index, object)| {
            (object.owner == player && object.zone == Zone::Hand).then_some(index as CardId)
        })
        .unwrap();
    game.move_object(drawn, Zone::Graveyard);
    assert_eq!(stats(&game, bear), (4, 4));
    assert_eq!(stats(&game, new), (2, 2));
}

#[test]
fn hunters_edge_places_its_counter_only_on_group_zero_before_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let friendly = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Hunter's Edge", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_targets(&mut game, &[Target::Card(friendly), Target::Card(enemy)]);
    pay(&mut game);

    let mut invalid_target = game.clone();
    invalid_target.move_object(enemy, Zone::Exile);
    resolve(&mut invalid_target);
    assert_eq!(stats(&invalid_target, friendly), (3, 3));
    resolve(&mut game);
    assert_eq!(stats(&game, friendly), (3, 3));
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
}

#[test]
fn leafkin_counts_itself_for_mana_and_uses_last_known_power_for_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let druid = put(&mut game, player, "Leafkin Avenger", Zone::Battlefield);
    put(&mut game, player, "Serra Angel", Zone::Battlefield);
    put(&mut game, opponent, "Serra Angel", Zone::Battlefield);
    let before = game.state.players[player.index()].mana[4];
    choose(
        &mut game,
        |a| matches!(a, Action::ActivateMana { card, ability: 0, .. } if *card == druid),
    );
    if game
        .legal_actions()
        .iter()
        .any(|a| matches!(a, Action::ChooseMana { .. }))
    {
        act(
            &mut game,
            Action::ChooseMana {
                production: [0, 0, 0, 0, 2, 0],
            },
        );
    }
    assert!(game.object_view(druid).tapped);
    assert_eq!(game.state.players[player.index()].mana[4], before + 2);

    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 6);
    game.add_counter(druid, CounterKind::PlusOne, 1);
    announce_activation(&mut game, druid, 1);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    choose_targets(&mut game, &[Target::Card(walker)]);
    pay(&mut game);
    game.move_object(druid, Zone::Graveyard);
    resolve(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn scythe_carries_soul_counters_between_exact_equipped_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let scythe = cast_named(&mut game, "Malefic Scythe", None);
    resolve(&mut game);
    assert_eq!(game.counter_count(scythe, CounterKind::Soul), 1);
    activate(&mut game, scythe, &[Target::Card(first)]);
    assert_eq!(stats(&game, first), (3, 3));
    cast_named(&mut game, "Murder", Some(Target::Card(first)));
    resolve(&mut game);
    assert_eq!(game.counter_count(scythe, CounterKind::Soul), 2);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    activate(&mut game, scythe, &[Target::Card(second)]);
    assert_eq!(stats(&game, second), (4, 4));
}

#[test]
fn kinetic_augur_counts_own_spells_in_all_zones_and_draws_only_for_discards() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Shock", Zone::Graveyard);
    put(&mut game, player, "Divination", Zone::Graveyard);
    put(&mut game, player.other(), "Shock", Zone::Graveyard);
    let augur = put(&mut game, player, "Kinetic Augur", Zone::Hand);
    let instant = put(&mut game, player, "Negate", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let extra = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    assert_eq!(stats(&game, augur), (2, 4));
    cast(&mut game, augur, None);
    checkpoint(&mut game, Action::Discard { card: instant });
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    resolve(&mut decline);
    assert_eq!(
        decline.state.players[player.index()].cards_drawn_this_turn,
        0
    );

    apply_raw_and_index(&mut game, Action::Discard { card: instant });
    act(&mut game, Action::Discard { card: land });
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert_eq!(stats(&game, augur), (3, 4));
    assert_eq!(game.object_view(extra).zone, Zone::Hand);
    assert!(game.keywords(augur).contains(Keywords::TRAMPLE));
}
