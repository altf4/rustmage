//! Exact Rivals transform faces and the Dinosaur cast-granted trigger.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

fn activation(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, chosen: Option<CardId>) {
    act(game, activation(card, ability));
    if let Some(chosen) = chosen {
        act(game, target(chosen));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(game, Action::FinishTargets);
        }
    }
    pay(game);
}

fn mana(game: &mut Game, producer: CardId, expected: [u32; 6]) {
    let before = game.state.players[PLAYER.index()].mana;
    choose(
        game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == producer && *production == expected),
    );
    assert_eq!(
        game.state.players[PLAYER.index()].mana,
        std::array::from_fn(|index| before[index] + expected[index]),
    );
}

fn gateway_exile(game: &mut Game, gateway: CardId, card: CardId) {
    activate(game, gateway, 0, None);
    act(game, Action::Pass);
    act(game, Action::Pass);
    assert!(game.observe(PLAYER).effect_choice.is_some());
    assert!(game.observe(PLAYER.other()).effect_choice.is_none());
    let object = game.object_ref(card);
    act(game, Action::SelectResolutionExile { object });
    settle(game);
    assert_eq!(game.object_view(card).zone, Zone::Exile);
}

#[test]
fn azors_gateway_transforms_after_five_distinct_exiles_and_its_land_reads_life() {
    let mut game = scenario(PLAYER);
    let gateway = put(&mut game, PLAYER, "Azor's Gateway", Zone::Hand);
    cast(&mut game, gateway, None);
    settle(&mut game);
    let reference = game.object_ref(gateway);
    let front = game.object_view(gateway).card;
    assert!(game.object_view(gateway).is_legendary());
    let choices = [
        "Forest",
        "Opt",
        "Bear Cub",
        "Garruk's Uprising",
        "Grizzly Bears",
    ];
    for name in choices {
        let input = put(&mut game, PLAYER, name, Zone::Hand);
        let key = put(&mut game, PLAYER, "Manifold Key", Zone::Battlefield);
        gateway_exile(&mut game, gateway, input);
        assert_eq!(game.object_view(gateway).card, front);
        assert!(game.object_view(gateway).tapped);
        assert_eq!(game.state.players[PLAYER.index()].life, 20);
        activate(&mut game, key, 0, Some(gateway));
        settle(&mut game);
    }

    let drawn = put(&mut game, PLAYER, "Hill Giant", Zone::Library);
    gateway_exile(&mut game, gateway, drawn);
    let land = game.object_view(gateway);
    assert_eq!(land.reference, reference);
    assert_eq!(land.card, Card::from_catalogue_id(12277));
    assert!(!land.tapped);
    assert!(land.is_legendary());
    assert_eq!(game.state.players[PLAYER.index()].life, 25);
    mana(&mut game, gateway, [0, 25, 0, 0, 0, 0]);
}

#[test]
fn golden_guardian_fights_and_returns_as_a_golem_producing_land() {
    let mut game = scenario(PLAYER);
    let guardian = put(&mut game, PLAYER, "Golden Guardian", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Colossal Dreadmaw", Zone::Battlefield);
    let enemy = put(
        &mut game,
        PLAYER.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, guardian, None);
    settle(&mut game);
    let original = game.object_ref(guardian);
    assert!(game.keywords(guardian).contains(Keywords::DEFENDER));

    act(&mut game, activation(guardian, 0));
    reject(&mut game, target(guardian));
    reject(&mut game, target(enemy));
    act(&mut game, target(ally));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(ally).damage, 4);
    let land = game.object_view(guardian);
    assert_eq!(land.card, Card::from_catalogue_id(12286));
    assert_eq!(land.zone, Zone::Battlefield);
    assert_eq!(land.controller, PLAYER);
    assert_ne!(land.reference, original);

    let mut mana_branch = game.clone();
    mana(&mut mana_branch, guardian, [0, 0, 0, 2, 0, 0]);
    activate(&mut game, guardian, 1, None);
    settle(&mut game);
    let golem = game
        .observe(PLAYER)
        .objects
        .into_iter()
        .find(|object| {
            object.zone == Zone::Battlefield && object.is_token() && object.has_subtype("Golem")
        })
        .unwrap();
    assert_eq!(golem.card, Card::from_catalogue_id(12305));
    assert_eq!(golem.controller, PLAYER);
    assert_eq!(golem.colors, 0);
    assert_eq!(golem.kinds, 17);
    assert_eq!(stats(&game, golem.id), (4, 4));
}

fn reach_trigger_action(game: &mut Game, action: &Action) {
    for _ in 0..16 {
        if game.legal_actions().contains(action) {
            return;
        }
        choose(game, |candidate| {
            matches!(candidate, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("could not reach {action:?}");
}

fn choose_fight(game: &mut Game, creature: CardId, accept: bool) {
    let target = target(creature);
    reach_trigger_action(game, &target);
    act(game, target);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    let choice = Action::ChooseOptional { accept };
    reach_trigger_action(game, &choice);
    act(game, choice);
    settle(game);
}

#[test]
fn cherished_hatchling_grants_each_dinosaur_spell_an_optional_fight() {
    let opponent = PLAYER.other();
    let mut game = scenario(opponent);
    let hatchling = put(&mut game, PLAYER, "Cherished Hatchling", Zone::Battlefield);
    let murder = put(&mut game, PLAYER, "Murder", Zone::Hand);
    let dreadmaw = put(&mut game, PLAYER, "Colossal Dreadmaw", Zone::Hand);
    let frillback = put(&mut game, PLAYER, "Orazca Frillback", Zone::Hand);
    let ordinary = put(&mut game, PLAYER, "Bear Cub", Zone::Hand);
    let first = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let second = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);

    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: dreadmaw });
    cast(&mut game, murder, Some(Target::Card(hatchling)));
    settle(&mut game);
    assert_eq!(game.object_view(hatchling).zone, Zone::Graveyard);
    assert_eq!(
        game.observe(opponent).players[PLAYER.index()].flash_subtypes_until_cleanup,
        vec!["Dinosaur"]
    );

    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: ordinary });
    cast(&mut game, dreadmaw, None);
    choose_fight(&mut game, first, true);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(dreadmaw).damage, 3);

    act(&mut game, Action::Pass);
    cast(&mut game, frillback, None);
    choose_fight(&mut game, second, false);
    assert_eq!(game.object_view(second).damage, 0);
    assert_eq!(game.object_view(frillback).damage, 0);
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(
        game.observe(opponent).players[PLAYER.index()]
            .flash_subtypes_until_cleanup
            .is_empty()
    );
}
