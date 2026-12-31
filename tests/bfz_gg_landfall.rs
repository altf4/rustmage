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

fn awaken(game: &mut Game, spell: CardId, cost: ManaCost, first: CardId, land: CardId) {
    act(
        game,
        Action::AnnouncePrintedManaAlternative {
            object: game.object_ref(spell),
            face: CastFace::Normal,
            cost,
            flash_surcharge: false,
            origin: PaidCastOrigin::Ordinary,
        },
    );
    for id in [first, land] {
        act(
            game,
            Action::ChooseTarget {
                target: Target::Card(id),
            },
        );
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn earthen_arms_can_choose_one_land_twice_and_roil_spout_still_awakes_when_only_its_land_is_legal()
{
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    let arms = put(&mut game, player, "Earthen Arms", Zone::Hand);
    let arm_cost = ManaCost::with_symbols(6, &[ChoiceColor::Green]);
    let mut base = game.clone();
    cast(&mut base, arms, Some(Target::Card(land)));
    settle(&mut base);
    assert_eq!(base.counter_count(land, CounterKind::PlusOne), 2);
    assert!(!base.is_creature(land));
    awaken(&mut game, arms, arm_cost, land, land);
    settle(&mut game);
    assert_eq!(game.counter_count(land, CounterKind::PlusOne), 6);
    assert_eq!(stats(&game, land), (6, 6));
    assert_eq!(game.current_kinds(land), LAND_KIND | CREATURE_KIND);
    assert!(game.has_subtype(land, "Island") && game.has_subtype(land, "Elemental"));
    assert!(game.keywords(land).contains(Keywords::HASTE));

    let creature = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, player, "Forest", Zone::Battlefield);
    let spout = put(&mut game, player, "Roil Spout", Zone::Hand);
    let response = put(&mut game, enemy, "Boomerang", Zone::Hand);
    let spout_cost = ManaCost::with_symbols(4, &[ChoiceColor::White, ChoiceColor::Blue]);
    let mut base = game.clone();
    base.change_controller(base.object_ref(creature), player);
    cast(&mut base, spout, Some(Target::Card(creature)));
    settle(&mut base);
    assert_eq!(base.top_library_card(enemy), Some(creature));
    assert!(!base.is_creature(second));

    awaken(&mut game, spout, spout_cost, creature, second);
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(stats(&game, second), (4, 4));
    assert!(game.has_subtype(second, "Forest") && game.has_subtype(second, "Elemental"));
    assert!(game.keywords(second).contains(Keywords::HASTE));
}

#[test]
fn noyan_dar_animates_only_when_the_optional_counter_placement_is_paid() {
    let player = Player::P1;
    let mut game = scenario(player);
    let noyan = put(
        &mut game,
        player,
        "Noyan Dar, Roil Shaper",
        Zone::Battlefield,
    );
    let land = put(&mut game, player, "Island", Zone::Battlefield);
    let spell = put(&mut game, player, "Divination", Zone::Hand);
    let noble = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let mut normal = game.clone();
    cast(&mut normal, noble, None);
    assert_eq!(normal.state.stack.len(), 1);
    settle(&mut normal);
    assert!(!normal.is_creature(land));

    cast(&mut game, spell, None);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    assert_eq!(game.state.stack.len(), 2);
    let mut blocked = game.clone();
    put(&mut blocked, player.other(), "Solemnity", Zone::Battlefield);
    act(&mut blocked, Action::Pass);
    act(&mut blocked, Action::Pass);
    let decline = Action::ChooseOptional { accept: false };
    if blocked.legal_actions().contains(&decline) {
        act(&mut blocked, decline.clone());
    }
    settle(&mut blocked);
    assert_eq!(blocked.counter_count(land, CounterKind::PlusOne), 0);
    assert!(!blocked.is_creature(land));

    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    let mut declined = game.clone();
    act(&mut declined, decline);
    settle(&mut declined);
    assert!(!declined.is_creature(land));

    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(stats(&game, land), (3, 3));
    assert!(game.has_subtype(land, "Island") && game.has_subtype(land, "Elemental"));
    assert!(game.keywords(land).contains(Keywords::HASTE));
    game.move_object(noyan, Zone::Graveyard);
    game.finish_cleanup();
    assert_eq!(stats(&game, land), (3, 3));
}

#[test]
fn undergrowth_champion_prevents_one_damage_event_per_counter() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Undergrowth Champion", Zone::Battlefield);
    let route = put(&mut game, player, "Migration Path", Zone::Hand);
    let basics = ["Forest", "Mountain"].map(|name| put(&mut game, player, name, Zone::Library));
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
    settle(&mut game);
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 2);

    for remaining in [1, 0] {
        let burn = put(&mut game, enemy, "Lightning Strike", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, burn, Some(Target::Card(champion)));
        settle(&mut game);
        assert_eq!(
            game.counter_count(champion, CounterKind::PlusOne),
            remaining
        );
        assert_eq!(game.object_view(champion).damage, 0);
    }
    let lethal = put(&mut game, enemy, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, lethal, Some(Target::Card(champion)));
    settle(&mut game);
    assert_eq!(game.object_view(champion).zone, Zone::Graveyard);
}

#[test]
fn murasa_ranger_asks_once_per_land_and_only_paid_landfall_adds_two_counters() {
    let player = Player::P1;
    let mut game = scenario(player);
    let ranger = put(&mut game, player, "Murasa Ranger", Zone::Battlefield);
    let route = put(&mut game, player, "Migration Path", Zone::Hand);
    let basics = ["Forest", "Mountain"].map(|name| put(&mut game, player, name, Zone::Library));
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
    let payment = [0, 0, 0, 0, 1, 3];
    game.state.players[player.index()].mana = payment;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 1, 2],
        },
    );
    act(&mut game, Action::PayResolutionMana { payment });
    assert_eq!(game.counter_count(ranger, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    game.state.players[player.index()].mana = payment;
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.counter_count(ranger, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].mana, payment);
}

#[test]
fn retreat_to_kazandu_chooses_a_creature_target_for_counters_and_can_gain_life_without_one() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let retreat = put(&mut game, player, "Retreat to Kazandu", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    let mut no_creatures = game.clone();
    act(&mut no_creatures, Action::PlayLand { card: land });
    reject(&mut no_creatures, Action::ChooseMode { mode: 0 });
    if no_creatures
        .legal_actions()
        .contains(&Action::ChooseMode { mode: 1 })
    {
        act(&mut no_creatures, Action::ChooseMode { mode: 1 });
    }
    settle(&mut no_creatures);
    assert_eq!(no_creatures.state.players[player.index()].life, 22);

    let bear = put(&mut game, enemy, "Grizzly Bears", Zone::Battlefield);
    act(&mut game, Action::PlayLand { card: land });
    act(&mut game, Action::ChooseMode { mode: 0 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(retreat),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(bear, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[player.index()].life, 20);
}
