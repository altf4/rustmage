//! Played Merfolk targeting, library choices and explore in Rivals.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;

fn reach(game: &mut Game, action: &Action) {
    for _ in 0..18 {
        if game.legal_actions().contains(action) {
            return;
        }
        choose(game, |candidate| {
            matches!(candidate, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("could not reach {action:?}");
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn choose_target(game: &mut Game, card: CardId) {
    let action = target(card);
    reach(game, &action);
    act(game, action);
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn deeproot_elite_observes_kindred_and_can_target_itself() {
    let mut game = scenario(PLAYER);
    let elite = put(&mut game, PLAYER, "Deeproot Elite", Zone::Hand);
    let core = put(&mut game, PLAYER, "Firdoch Core", Zone::Hand);
    cast(&mut game, elite, None);
    settle(&mut game);
    assert_eq!(stats(&game, elite), (1, 1));
    cast(&mut game, core, None);
    choose_target(&mut game, elite);
    settle(&mut game);
    assert!(!game.is_creature(core));
    assert!(game.has_subtype(core, "Merfolk"));
    assert_eq!(stats(&game, elite), (2, 2));
}

#[test]
fn jade_bearer_can_target_another_kindred_merfolk_but_not_itself() {
    let mut game = scenario(PLAYER);
    let core = put(&mut game, PLAYER, "Firdoch Core", Zone::Battlefield);
    let hostile = put(
        &mut game,
        PLAYER.other(),
        "Merfolk Secretkeeper",
        Zone::Battlefield,
    );
    let caster = put(&mut game, PLAYER, "Jade Bearer", Zone::Hand);
    cast(&mut game, caster, None);
    reach(&mut game, &target(core));
    reject(&mut game, target(caster));
    reject(&mut game, target(hostile));
    choose_target(&mut game, core);
    settle(&mut game);
    assert_eq!(game.counter_count(core, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(caster, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(hostile, CounterKind::PlusOne), 0);
}

#[test]
fn forerunner_reveals_only_the_selected_merfolk_and_tracks_later_arrivals() {
    let mut game = scenario(PLAYER);
    let source = put(&mut game, PLAYER, "Forerunner of the Heralds", Zone::Hand);
    let kindred = put(&mut game, PLAYER, "Firdoch Core", Zone::Library);
    let other = put(&mut game, PLAYER, "Merfolk Secretkeeper", Zone::Library);
    let top = put(&mut game, PLAYER, "Swamp", Zone::Library);
    let merfolk = put(&mut game, PLAYER, "Merfolk Secretkeeper", Zone::Hand);
    let draw = put(&mut game, PLAYER, "Divination", Zone::Hand);
    cast(&mut game, source, None);
    let yes = Action::ChooseOptional { accept: true };
    reach(&mut game, &yes);
    let mut decline = game.clone();
    let library = decline.state.players[PLAYER.index()].library.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[PLAYER.index()].library, library);

    act(&mut game, yes);
    assert!(game.observe(PLAYER).search_choice.is_some());
    assert!(game.observe(PLAYER.other()).search_choice.is_none());
    assert!(
        !game
            .observe(PLAYER.other())
            .objects
            .iter()
            .any(|object| object.id == kindred)
    );
    reject(&mut game, Action::ChooseSearch { card: top });
    act(&mut game, Action::ChooseSearch { card: kindred });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(
        game.state.players[PLAYER.index()].library.last(),
        Some(&kindred)
    );
    assert_eq!(game.object_view(other).zone, Zone::Library);
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(game.object_view(kindred).zone, Zone::Hand);
    cast(&mut game, merfolk, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (4, 3));
}

#[test]
fn jadecraft_artisan_can_pump_an_opposing_creature_until_cleanup() {
    let mut game = scenario(PLAYER);
    let caster = put(&mut game, PLAYER, "Jadecraft Artisan", Zone::Hand);
    let enemy = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, caster, None);
    choose_target(&mut game, enemy);
    settle(&mut game);
    assert_eq!(stats(&game, caster), (3, 3));
    assert_eq!(stats(&game, enemy), (4, 4));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert_eq!(stats(&game, enemy), (2, 2));
}

fn explore(object: ObjectRef, graveyard: bool) -> Action {
    Action::ChooseExplore { object, graveyard }
}

#[test]
fn jadelight_ranger_explores_the_top_card_again_if_kept() {
    let mut game = scenario(PLAYER);
    let ranger = put(&mut game, PLAYER, "Jadelight Ranger", Zone::Hand);
    let land = put(&mut game, PLAYER, "Mountain", Zone::Library);
    let nonland = put(&mut game, PLAYER, "Shock", Zone::Library);
    cast(&mut game, ranger, None);
    let object = game.object_ref(nonland);
    let keep = explore(object, false);
    reach(&mut game, &keep);

    let mut mill = game.clone();
    act(&mut mill, explore(object, true));
    settle(&mut mill);
    assert_eq!(mill.object_view(land).zone, Zone::Hand);
    assert_eq!(mill.object_view(nonland).zone, Zone::Graveyard);
    assert_eq!(stats(&mill, ranger), (3, 2));

    act(&mut game, keep.clone());
    act(&mut game, keep);
    settle(&mut game);
    assert_eq!(stats(&game, ranger), (4, 3));
    assert_eq!(
        game.state.players[PLAYER.index()].library.last(),
        Some(&nonland)
    );
}

#[test]
fn jungleborn_pioneer_makes_a_blue_merfolk_with_hexproof() {
    let mut game = scenario(PLAYER);
    let pioneer = put(&mut game, PLAYER, "Jungleborn Pioneer", Zone::Hand);
    let murder = put(&mut game, PLAYER.other(), "Murder", Zone::Hand);
    cast(&mut game, pioneer, None);
    settle(&mut game);
    let token = game
        .observe(PLAYER)
        .objects
        .into_iter()
        .find(|object| object.is_token() && object.has_subtype("Merfolk"))
        .unwrap();
    assert_eq!(token.card, Card::from_catalogue_id(5576));
    assert_eq!(token.colors, 1 << 1);
    assert_eq!(stats(&game, token.id), (1, 1));
    assert!(game.keywords(token.id).contains(Keywords::HEXPROOF));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: murder });
    reject(&mut game, target(token.id));
    assert!(game.legal_actions().contains(&target(pioneer)));
}

#[test]
fn path_of_discovery_explores_only_for_your_untargeted_entrant() {
    let mut game = scenario(PLAYER);
    let path = put(&mut game, PLAYER, "Path of Discovery", Zone::Hand);
    let creature = put(&mut game, PLAYER, "Vine Mare", Zone::Hand);
    let opposing = put(&mut game, PLAYER.other(), "Bear Cub", Zone::Hand);
    let nonland = put(&mut game, PLAYER, "Shock", Zone::Library);
    cast(&mut game, path, None);
    settle(&mut game);
    cast(&mut game, creature, None);
    let pick = explore(game.object_ref(nonland), false);
    reach(&mut game, &pick);
    act(&mut game, pick);
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::HEXPROOF));
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);

    game.state.active = PLAYER.other();
    game.state.priority = PLAYER.other();
    cast(&mut game, opposing, None);
    settle(&mut game);
    assert_eq!(game.object_view(opposing).zone, Zone::Battlefield);
    assert_eq!(game.counter_count(opposing, CounterKind::PlusOne), 0);
    assert_eq!(
        game.state.players[PLAYER.index()].library.last(),
        Some(&nonland)
    );
}

#[test]
fn swift_warden_can_flash_in_to_save_a_merfolk_from_a_spell() {
    let mut game = scenario(PLAYER.other());
    let merfolk = put(&mut game, PLAYER, "Merfolk Secretkeeper", Zone::Battlefield);
    let warden = put(&mut game, PLAYER, "Swift Warden", Zone::Hand);
    let murder = put(&mut game, PLAYER.other(), "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(merfolk)));
    act(&mut game, Action::Pass);
    cast(&mut game, warden, None);
    choose_target(&mut game, merfolk);
    settle(&mut game);
    assert_eq!(game.object_view(merfolk).zone, Zone::Battlefield);
    assert_eq!(game.object_view(murder).zone, Zone::Graveyard);
    assert!(game.keywords(merfolk).contains(Keywords::HEXPROOF));
    game.begin_step(Step::Cleanup);
    game.finish_cleanup();
    assert!(!game.keywords(merfolk).contains(Keywords::HEXPROOF));
}
