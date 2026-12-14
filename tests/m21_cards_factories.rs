use rustmage as _;

mod support;

use rustmage_core::{cards::*, engine::*};
use support::*;

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap()
}

fn token(game: &Game, player: Player, factory: Card) -> CardId {
    game.controlled_token_ids(player)
        .find(|&id| game.object_view(id).card == factory)
        .unwrap()
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn start_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.prepare_triggers();
}

#[test]
fn fixed_factories_keep_their_types_colors_base_stats_and_keywords() {
    let player = Player::P0;
    let mut game = scenario(player);
    for (factory, subtype, colors, kinds, expected, keywords) in [
        ("angel", "Angel", 1, 1, (4, 4), Keywords::FLYING),
        ("griffin", "Griffin", 1, 1, (2, 2), Keywords::FLYING),
        ("demon", "Demon", 4, 1, (5, 5), Keywords::FLYING),
        ("goblin-wizard", "Goblin", 8, 1, (1, 1), Keywords::NONE),
        ("pirate", "Pirate", 8, 1, (1, 1), Keywords::CANT_BLOCK),
        ("construct", "Construct", 0, 17, (4, 4), Keywords::NONE),
        ("cat", "Cat", 16, 1, (1, 1), Keywords::NONE),
    ] {
        let card = named(&format!("@token/m21-{factory}"));
        game.create_tokens(player, card, 1, false);
        let id = token(&game, player, card);
        let view = game.object_view(id);
        assert!(view.has_subtype(subtype));
        assert_eq!((view.colors, view.kinds), (colors, kinds));
        assert_eq!(stats(&game, id), expected);
        assert_eq!(view.keywords, keywords);
        if factory == "goblin-wizard" {
            assert!(view.has_subtype("Wizard"));
        }
    }
}

#[test]
fn weird_uses_the_factory_chosen_base_size_without_counters() {
    let player = Player::P0;
    let factory = named("@token/m21-weird");
    for amount in [1, 5] {
        let mut game = scenario(player);
        game.create_sized_token(player, factory, amount);
        let id = token(&game, player, factory);
        let view = game.object_view(id);
        assert!(view.has_subtype("Weird"));
        assert_eq!((view.colors, view.kinds), (10, 1));
        assert_eq!(stats(&game, id), (amount as i128, amount as i128));
        assert_eq!(game.counter_count(id, CounterKind::PlusOne), 0);
    }
}

#[test]
fn goblin_wizard_grows_from_its_controllers_noncreature_casts_only_until_cleanup() {
    let player = Player::P0;
    let mut game = scenario(player);
    let factory = named("@token/m21-goblin-wizard");
    game.create_tokens(player, factory, 1, false);
    let id = token(&game, player, factory);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(stats(&game, id), (1, 1));

    let spell = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, id), (2, 2));

    act(&mut game, Action::Pass);
    let opposing_spell = put(&mut game, player.other(), "Shock", Zone::Hand);
    cast(&mut game, opposing_spell, Some(Target::Player(player)));
    settle(&mut game);
    assert_eq!(stats(&game, id), (2, 2));
    start_step(&mut game, Step::End);
    pass_pair(&mut game);
    assert_eq!(stats(&game, id), (1, 1));
}

#[test]
fn pirate_requires_its_controllers_eligible_creatures_to_attack_and_cannot_block() {
    let player = Player::P0;
    let factory = named("@token/m21-pirate");
    let mut attack = scenario(player);
    attack.create_tokens(player, factory, 1, false);
    let pirate = token(&attack, player, factory);
    attack.state.objects[pirate as usize].summoning_sick = false;
    let ally = put(&mut attack, player, "Bear Cub", Zone::Battlefield);
    start_step(&mut attack, Step::BeginCombat);
    pass_pair(&mut attack);
    reject(&mut attack, Action::FinishAttackers);
    act(&mut attack, Action::Attack { card: pirate });
    reject(&mut attack, Action::FinishAttackers);
    act(&mut attack, Action::Attack { card: ally });
    act(&mut attack, Action::FinishAttackers);
    assert_eq!(attack.state.attackers.len(), 2);

    let mut block = scenario(player.other());
    block.create_tokens(player, factory, 1, false);
    let pirate = token(&block, player, factory);
    let foe = put(&mut block, player.other(), "Hill Giant", Zone::Battlefield);
    start_step(&mut block, Step::BeginCombat);
    pass_pair(&mut block);
    act(&mut block, Action::Attack { card: foe });
    act(&mut block, Action::FinishAttackers);
    pass_pair(&mut block);
    reject(
        &mut block,
        Action::Block {
            blocker: pirate,
            attacker: foe,
        },
    );
}

#[test]
fn basris_emblem_creates_the_soldier_before_the_counter_batch() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.create_emblem(player, named("@emblem/m21-basri-ket"));
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut off_turn = game.clone();
    off_turn.state.active = player.other();
    off_turn.state.priority = player.other();
    start_step(&mut off_turn, Step::BeginCombat);
    assert!(off_turn.state.stack.is_empty());
    assert_eq!(off_turn.controlled_token_ids(player).count(), 0);

    start_step(&mut game, Step::BeginCombat);
    settle(&mut game);
    let soldier = token(&game, player, Card::test_index(5318));
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(soldier, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(foe, CounterKind::PlusOne), 0);
}

#[test]
fn garruks_emblem_can_decline_or_search_the_private_library_for_a_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.create_emblem(player, named("@emblem/m21-garruk-unleashed"));
    let creature = put(&mut game, player, "Hill Giant", Zone::Library);
    let land = put(&mut game, player, "Plains", Zone::Library);
    start_step(&mut game, Step::End);
    pass_pair(&mut game);
    let library = game.state.players[player.index()].library.clone();
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.state.players[player.index()].library, library);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(player.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: land });
    let search = Action::ChooseSearch { card: creature };
    let saved = game.snapshot();
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == search)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, search);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&saved).unwrap();
    assert_eq!(indexed.snapshot(), saved);
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert!(!game.object_view(creature).tapped);
}

#[test]
fn lilianas_emblem_grants_haste_to_the_exact_creature_it_returns_under_its_control() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    game.create_emblem(player, named("@emblem/m21-liliana-waker-of-the-dead"));
    let creature = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    let land = put(&mut game, player, "Plains", Zone::Graveyard);
    let old = game.object_ref(creature);
    start_step(&mut game, Step::BeginCombat);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    let mut lost_target = game.clone();
    lost_target.move_object(creature, Zone::Exile);
    settle(&mut lost_target);
    assert_eq!(lost_target.object_view(creature).zone, Zone::Exile);

    settle(&mut game);
    let view = game.object_view(creature);
    assert_eq!(
        (view.zone, view.owner, view.controller),
        (Zone::Battlefield, opponent, player)
    );
    assert_ne!(view.reference, old);
    assert!(view.keywords.contains(Keywords::HASTE));
    start_step(&mut game, Step::End);
    pass_pair(&mut game);
    assert!(
        game.object_view(creature)
            .keywords
            .contains(Keywords::HASTE)
    );
}
