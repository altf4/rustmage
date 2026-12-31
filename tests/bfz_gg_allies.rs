//! Green and multicolor Allies, Rally, and their spells.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(id: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(id),
    }
}

#[test]
fn munda_reveals_the_chosen_allies_and_keeps_top_and_bottom_orders_private() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let [first_ally, bear, second_ally, land] = [
        "Tajuru Stalwart",
        "Grizzly Bears",
        "Zada's Commando",
        "Mountain",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let original_order = game.state.players[player.index()].library.clone();
    let munda = put(&mut game, player, "Munda, Ambush Leader", Zone::Hand);
    cast(&mut game, munda, None);
    passes(&mut game);
    assert!(game.keywords(munda).contains(Keywords::HASTE));
    passes(&mut game);

    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(
        decline.state.players[player.index()].library,
        original_order
    );
    assert!(decline.observe(enemy).zone_reveals.is_empty());

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        4
    );
    assert!(game.observe(enemy).library_selection.is_none());
    for card in [bear, land] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    for card in [second_ally, first_ally] {
        act(&mut game, Action::SelectLibrary { card });
    }
    assert!(game.observe(enemy).zone_reveals.is_empty());
    act(&mut game, Action::FinishLibrarySelection);
    let visible = game.observe(enemy).zone_reveals;
    assert_eq!(visible.len(), 2);
    for id in [first_ally, second_ally] {
        assert!(visible.iter().any(|entry| {
            entry.owner == player
                && entry.from == Zone::Library
                && entry.card == game.object_view(id).card
        }));
    }
    assert!(game.observe(enemy).library_selection.is_none());
    for card in [land, bear] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    settle(&mut game);
    let library = &game.state.players[player.index()].library;
    assert_eq!(&library[..2], &[bear, land]);
    assert_eq!(&library[library.len() - 2..], &[first_ally, second_ally]);
    assert!(game.observe(enemy).known_library_top[player.index()].is_none());
}

#[test]
fn march_enforces_eight_total_mana_value_and_returns_allies_as_one_batch() {
    let player = Player::P1;
    let enemy = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "March from the Tomb", Zone::Hand);
    let [beastmaster, commando, ninth, own_nonally, opposing_ally] = [
        (player, "Tajuru Beastmaster"),
        (player, "Zada's Commando"),
        (player, "Cliffside Lookout"),
        (player, "Grizzly Bears"),
        (enemy, "Zada's Commando"),
    ]
    .map(|(owner, name)| put(&mut game, owner, name, Zone::Graveyard));
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });

    let mut zero = game.clone();
    act(&mut zero, Action::FinishTargets);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.object_view(beastmaster).zone, Zone::Graveyard);
    assert_eq!(zero.object_view(commando).zone, Zone::Graveyard);

    for id in [own_nonally, opposing_ally] {
        reject(&mut game, target(id));
    }
    act(&mut game, target(beastmaster));
    act(&mut game, target(commando));
    reject(&mut game, target(ninth));
    act(&mut game, Action::FinishTargets);
    pay(&mut game);
    passes(&mut game);
    assert!(game.on_battlefield(beastmaster) && game.on_battlefield(commando));
    assert_eq!(stats(&game, bear), (2, 2));
    assert!(matches!(game.state.pending, Pending::OrderTriggers { .. }));
    choose(&mut game, |action| {
        matches!(action, Action::PutTrigger { .. })
    });
    assert_eq!(game.state.stack.len(), 2);
    settle(&mut game);
    assert_eq!(stats(&game, bear), (4, 4));
    assert_eq!(game.object_view(ninth).zone, Zone::Graveyard);
}

#[test]
fn grovetender_rally_charges_one_and_each_owned_ally_gets_an_independent_choice() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let druid = put(&mut game, player, "Grovetender Druids", Zone::Hand);
    let ally = put(&mut game, player, "Zada's Commando", Zone::Hand);
    cast(&mut game, druid, None);
    passes(&mut game);
    passes(&mut game);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 1],
        },
    );
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let plant = game.object_view(tokens[0]);
    assert_eq!(plant.card, Card::from_catalogue_id(18693));
    assert_eq!(plant.colors, colors::GREEN);
    assert!(plant.has_subtype("Plant"));
    assert_eq!(stats(&game, plant.id), (1, 1));

    cast(&mut game, ally, None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(player).count(), 1);

    let mut opposing = scenario(enemy);
    put(
        &mut opposing,
        player,
        "Grovetender Druids",
        Zone::Battlefield,
    );
    let ally = put(&mut opposing, enemy, "Zada's Commando", Zone::Hand);
    cast(&mut opposing, ally, None);
    settle(&mut opposing);
    assert_eq!(opposing.controlled_token_ids(player).count(), 0);
}

#[test]
fn warleader_taps_a_summoning_sick_ally_and_gains_only_the_keyword_chosen_at_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let warleader = put(&mut game, player, "Veteran Warleader", Zone::Battlefield);
    let helper = put(&mut game, player, "Zada's Commando", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let tapped = put(&mut game, player, "Zada's Commando", Zone::Battlefield);
    game.state.objects[helper as usize].summoning_sick = true;
    game.state.objects[tapped as usize].tapped = true;
    assert_eq!(stats(&game, warleader), (4, 4));
    game.move_object(other, Zone::Hand);
    assert_eq!(stats(&game, warleader), (3, 3));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: warleader,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    for invalid in [warleader, other, tapped] {
        let object = game.object_ref(invalid);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(helper);
    act(&mut game, Action::ChooseAdditionalCost { object });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(helper).tapped);
    assert!(!game.object_view(warleader).tapped);
    assert_eq!(game.keywords(warleader), Keywords::NONE);
    passes(&mut game);
    for (index, expected) in [
        (0, Keywords::FIRST_STRIKE),
        (1, Keywords::VIGILANCE),
        (2, Keywords::TRAMPLE),
    ] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseKeyword { index });
        settle(&mut branch);
        assert_eq!(branch.keywords(warleader), expected);
        branch.finish_cleanup();
        assert_eq!(branch.keywords(warleader), Keywords::NONE);
    }
}

#[test]
fn beastcaller_haste_funds_a_creature_but_its_mana_cannot_cast_an_instant() {
    let player = Player::P1;
    let mut game = scenario(player);
    let savant = put(&mut game, player, "Beastcaller Savant", Zone::Hand);
    let creature = put(&mut game, player, "Merfolk Secretkeeper", Zone::Hand);
    let instant = put(&mut game, player, "Opt", Zone::Hand);
    let activated = put(
        &mut game,
        player,
        "Forerunner of Slaughter",
        Zone::Battlefield,
    );
    cast(&mut game, savant, None);
    settle(&mut game);
    assert!(game.keywords(savant).contains(Keywords::HASTE));

    game.state.players[player.index()].mana = [0; 6];
    let blue = [0, 1, 0, 0, 0, 0];
    act(
        &mut game,
        Action::ActivateMana {
            card: savant,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: blue,
        },
    );
    assert!(game.object_view(savant).tapped);
    assert_eq!(game.state.players[player.index()].mana, blue);
    reject(&mut game, Action::AnnounceCast { card: instant });
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: activated,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    cast(&mut game, creature, None);
    settle(&mut game);
    assert!(game.on_battlefield(creature));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn angelic_captain_counts_only_other_allies_still_attacking_on_resolution() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let [captain, commando, second, other] = [
        "Angelic Captain",
        "Zada's Commando",
        "Zada's Commando",
        "Grizzly Bears",
    ]
    .map(|name| put(&mut game, player, name, Zone::Battlefield));
    let bounce = put(&mut game, enemy, "Boomerang", Zone::Hand);
    let islands = [(); 2].map(|_| put(&mut game, enemy, "Island", Zone::Battlefield));
    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    for card in [captain, commando, second, other] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.state.stack.len(), 1);
    act(&mut game, Action::Pass);
    for card in islands {
        act(&mut game, Action::TapMana { card });
    }
    cast(&mut game, bounce, Some(Target::Card(second)));
    settle(&mut game);
    assert_eq!(stats(&game, captain), (5, 4));
    assert_eq!(stats(&game, commando), (2, 1));
    assert_eq!(stats(&game, other), (2, 2));
    assert!(game.keywords(captain).contains(Keywords::FLYING));
    game.finish_cleanup();
    assert_eq!(stats(&game, captain), (4, 3));
}

#[test]
fn dranas_emissary_drains_the_opponent_only_on_its_controllers_upkeep() {
    let player = Player::P0;
    let enemy = player.other();
    for active in [player, enemy] {
        let mut game = scenario(active);
        let emissary = put(&mut game, player, "Drana's Emissary", Zone::Battlefield);
        assert!(game.keywords(emissary).contains(Keywords::FLYING));
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        let change = i128::from(active == player);
        assert_eq!(game.state.players[player.index()].life, 20 + change);
        assert_eq!(game.state.players[enemy.index()].life, 20 - change);
    }
}

#[test]
fn rally_reaches_non_allies_but_leaves_opponents_without_the_bonus_and_double_strike() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let rally = [
        "Tajuru Beastmaster",
        "Tajuru Warcaller",
        "Resolute Blademaster",
    ]
    .map(|name| put(&mut game, player, name, Zone::Battlefield));
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foe = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    let ally = put(&mut game, player, "Zada's Commando", Zone::Hand);
    cast(&mut game, ally, None);
    passes(&mut game);
    for _ in 0..2 {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.state.stack.len(), 3);
    settle(&mut game);
    for own in rally.into_iter().chain([bear, ally]) {
        assert!(game.keywords(own).contains(Keywords::DOUBLE_STRIKE));
    }
    assert_eq!(stats(&game, bear), (5, 5));
    assert_eq!(stats(&game, foe), (2, 2));
    assert!(!game.keywords(foe).contains(Keywords::DOUBLE_STRIKE));
    let late = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    assert!(!game.keywords(late).contains(Keywords::DOUBLE_STRIKE));

    game.begin_step(Step::BeginCombat);
    passes(&mut game);
    act(&mut game, Action::Attack { card: bear });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(game.state.step, Step::FirstStrikeDamage);
    assert_eq!(game.state.players[enemy.index()].life, 15);
    passes(&mut game);
    assert_eq!(game.state.step, Step::CombatDamage);
    assert_eq!(game.state.players[enemy.index()].life, 10);
    game.finish_cleanup();
    assert_eq!(stats(&game, bear), (2, 2));
    assert!(!game.keywords(bear).contains(Keywords::DOUBLE_STRIKE));
}
