//! Played Ixalan green and multicolor cards.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

#[path = "xln_green_gold_cards/battlefield.rs"]
mod battlefield;
#[path = "xln_green_gold_cards/choices.rs"]
mod choices;
#[path = "xln_green_gold_cards/gold.rs"]
mod gold;
#[path = "xln_green_gold_cards/reprints.rs"]
mod reprints;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn cast_named(game: &mut Game, player: Player, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, player, name, Zone::Hand);
    cast(game, card, target);
    card
}

fn advance_to(game: &mut Game, step: Step) {
    for _ in 0..36 {
        if game.state.step == step {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::AssignDamage { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
                    | Action::PutTrigger { .. }
            )
        });
    }
    panic!("could not reach {step:?}");
}

#[test]
fn archer_fights_another_creature_only_while_its_exact_source_is_live() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cub = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let archer = cast_named(&mut game, player, "Atzocan Archer", None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(archer),
        },
    );
    assert!(game.keywords(archer).contains(Keywords::REACH));
    target(&mut game, Target::Card(cub));

    let mut absent = game.clone();
    cast_named(&mut absent, player, "Murder", Some(Target::Card(archer)));
    settle(&mut absent);
    assert_eq!(absent.object_view(archer).zone, Zone::Graveyard);
    assert_eq!(absent.object_view(cub).damage, 0);

    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(cub).damage, 0);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(cub).damage, 1);
    assert_eq!(game.object_view(archer).damage, 2);
}

#[test]
fn tyrant_survives_a_legal_counterspell_target_and_has_battlefield_hexproof() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let tyrant = cast_named(&mut game, player, "Carnage Tyrant", None);
    act(&mut game, Action::Pass);
    let counter = cast_named(&mut game, opponent, "Cancel", Some(Target::Spell(tyrant)));
    settle(&mut game);
    assert_eq!(game.object_view(counter).zone, Zone::Graveyard);
    assert_eq!(game.object_view(tyrant).zone, Zone::Battlefield);
    assert_eq!(stats(&game, tyrant), (7, 6));
    assert!(
        game.keywords(tyrant)
            .contains(Keywords::HEXPROOF.union(Keywords::TRAMPLE))
    );
    act(&mut game, Action::Pass);
    let murder = put(&mut game, opponent, "Murder", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: murder });
}

#[test]
fn champion_grows_only_for_its_controllers_actual_noncreature_cast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let champion = cast_named(&mut game, player, "Deeproot Champion", None);
    settle(&mut game);
    cast_named(&mut game, player, "Bear Cub", None);
    settle(&mut game);
    act(&mut game, Action::Pass);
    cast_named(
        &mut game,
        player.other(),
        "Shock",
        Some(Target::Player(player)),
    );
    settle(&mut game);
    assert_eq!(stats(&game, champion), (1, 1));

    cast_named(
        &mut game,
        player,
        "Shock",
        Some(Target::Player(player.other())),
    );
    pass_pair(&mut game);
    assert_eq!(stats(&game, champion), (2, 2));
    assert_eq!(game.state.players[player.other().index()].life, 20);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 18);
}

#[test]
fn vanguard_explores_only_after_it_deals_player_combat_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vanguard = cast_named(&mut game, player, "Emperor's Vanguard", None);
    settle(&mut game);
    game.state.objects[vanguard as usize].summoning_sick = false;
    let land = put(&mut game, player, "Forest", Zone::Library);
    let blocker = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_to(&mut game, Step::Attackers);
    act(&mut game, Action::Attack { card: vanguard });
    act(&mut game, Action::FinishAttackers);
    advance_to(&mut game, Step::Blockers);

    let mut blocked = game.clone();
    act(
        &mut blocked,
        Action::Block {
            blocker,
            attacker: vanguard,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    advance_to(&mut blocked, Step::Main2);
    assert_eq!(blocked.object_view(land).zone, Zone::Library);
    assert_eq!(blocked.object_view(vanguard).zone, Zone::Graveyard);

    act(&mut game, Action::FinishBlockers);
    advance_to(&mut game, Step::Main2);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.state.players[player.other().index()].life, 16);
}

#[test]
fn branchwalkers_land_and_nonland_explores_each_feed_wildgrowth_walker() {
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = cast_named(&mut game, player, "Wildgrowth Walker", None);
    settle(&mut game);
    let branchwalker = put(&mut game, player, "Merfolk Branchwalker", Zone::Hand);

    let mut land_branch = game.clone();
    let land = put(&mut land_branch, player, "Island", Zone::Library);
    cast(&mut land_branch, branchwalker, None);
    settle(&mut land_branch);
    assert_eq!(land_branch.object_view(land).zone, Zone::Hand);
    assert_eq!(stats(&land_branch, branchwalker), (2, 1));
    assert_eq!(stats(&land_branch, walker), (2, 4));
    assert_eq!(land_branch.state.players[player.index()].life, 23);

    let nonland = put(&mut game, player, "Bear Cub", Zone::Library);
    cast(&mut game, branchwalker, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let selection = game.observe(player).explore_choice.unwrap();
    assert_eq!(selection.revealed.object, game.object_ref(nonland));
    assert_eq!(
        game.observe(player.other())
            .explore_choice
            .unwrap()
            .revealed
            .object,
        RevealedLibraryCard::FACE_ONLY
    );
    act(
        &mut game,
        Action::ChooseExplore {
            object: selection.revealed.object,
            graveyard: true,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(nonland).zone, Zone::Graveyard);
    assert_eq!(stats(&game, branchwalker), (3, 2));
    assert_eq!(stats(&game, walker), (2, 4));
    assert_eq!(game.state.players[player.index()].life, 23);
}

#[test]
fn ranging_raptors_search_is_optional_even_when_the_damage_is_lethal() {
    let player = Player::P0;
    let mut game = scenario(player);
    let raptors = cast_named(&mut game, player, "Ranging Raptors", None);
    settle(&mut game);
    let land = put(&mut game, player, "Mountain", Zone::Library);
    cast_named(
        &mut game,
        player,
        "Lightning Strike",
        Some(Target::Card(raptors)),
    );
    pass_pair(&mut game);
    assert_eq!(game.object_view(raptors).zone, Zone::Graveyard);
    pass_pair(&mut game);

    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Library);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseSearch { card: land });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.object_view(land).tapped);
}

#[test]
fn ripjaw_draws_after_nonlethal_and_lethal_damage_from_separate_events() {
    let player = Player::P0;
    let mut game = scenario(player);
    let raptor = cast_named(&mut game, player, "Ripjaw Raptor", None);
    settle(&mut game);
    let fighter = put(
        &mut game,
        player.other(),
        "Colossal Dreadmaw",
        Zone::Battlefield,
    );
    let pounce = put(&mut game, player.other(), "Pounce", Zone::Hand);
    cast_named(&mut game, player, "Shock", Some(Target::Card(raptor)));
    settle(&mut game);
    assert_eq!(game.object_view(raptor).damage, 2);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    act(&mut game, Action::Pass);
    announce(
        &mut game,
        pounce,
        &[Target::Card(fighter), Target::Card(raptor)],
    );
    settle(&mut game);
    assert_eq!(game.object_view(raptor).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn sailback_can_flash_in_and_gain_a_counter_when_it_takes_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    act(&mut game, Action::Pass);
    let sailback = cast_named(&mut game, player, "Snapping Sailback", None);
    settle(&mut game);
    assert!(game.keywords(sailback).contains(Keywords::FLASH));
    cast_named(
        &mut game,
        opponent,
        "Lightning Strike",
        Some(Target::Card(sailback)),
    );
    settle(&mut game);
    assert_eq!(game.object_view(sailback).damage, 3);
    assert_eq!(stats(&game, sailback), (5, 5));
}

#[test]
fn scavenger_can_exile_a_creature_or_land_and_observes_the_exact_result() {
    let player = Player::P0;
    let mut start = scenario(player);
    let creature = put(&mut start, player, "Bear Cub", Zone::Graveyard);
    let land = put(&mut start, player.other(), "Forest", Zone::Graveyard);
    let crypt = put(&mut start, player, "Tormod's Crypt", Zone::Battlefield);
    let source = put(&mut start, player, "Deathgorge Scavenger", Zone::Hand);
    cast(&mut start, source, None);
    act(&mut start, Action::Pass);
    act(&mut start, Action::Pass);

    let mut life = start.clone();
    target(&mut life, Target::Card(creature));
    act(&mut life, Action::Pass);
    act(&mut life, Action::Pass);
    act(&mut life, Action::ChooseOptional { accept: true });
    settle(&mut life);
    assert_eq!(life.object_view(creature).zone, Zone::Exile);
    assert_eq!(life.state.players[player.index()].life, 22);
    assert_eq!(life.object_view(source).power, 3);

    target(&mut start, Target::Card(land));
    let mut grows = start.clone();
    act(&mut grows, Action::Pass);
    act(&mut grows, Action::Pass);
    let mut decline = grows.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Graveyard);
    assert_eq!(decline.object_view(source).power, 3);
    act(&mut grows, Action::ChooseOptional { accept: true });
    settle(&mut grows);
    assert_eq!(grows.object_view(land).zone, Zone::Exile);
    assert_eq!(grows.object_view(source).power, 4);
    assert_eq!(grows.state.players[player.index()].life, 20);

    act(
        &mut start,
        Action::AnnounceActivate {
            card: crypt,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    target(&mut start, Target::Player(player.other()));
    if start
        .legal_actions()
        .iter()
        .any(|action| matches!(action, Action::PayCosts { .. }))
    {
        pay(&mut start);
    }
    settle(&mut start);
    assert_eq!(start.object_view(land).zone, Zone::Exile);
    assert_eq!(start.object_view(source).power, 3);
    assert_eq!(start.state.players[player.index()].life, 20);
}
