use crate::support::*;
use rustmage_core::{cards::*, engine::*};

const PLAYER: Player = Player::P0;
const OTHER: Player = Player::P1;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn play_land(game: &mut Game, name: &str) -> CardId {
    let card = put(game, PLAYER, name, Zone::Hand);
    act(game, Action::PlayLand { card });
    card
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn each_rally_source_sees_itself_and_friendly_allies_but_not_opponents() {
    for (name, body, keyword) in [
        ("Hero of Goma Fada", (4, 3), Keywords::INDESTRUCTIBLE),
        ("Kor Bladewhirl", (2, 2), Keywords::FIRST_STRIKE),
        ("Lantern Scout", (3, 2), Keywords::LIFELINK),
        ("Makindi Patrol", (2, 3), Keywords::VIGILANCE),
    ] {
        let mut game = scenario(PLAYER);
        let ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
        let source = put(&mut game, PLAYER, name, Zone::Hand);
        cast(&mut game, source, None);
        settle(&mut game);
        assert_eq!(stats(&game, source), body, "{name}");
        assert!(game.has_subtype(source, "Ally"));
        for recipient in [source, ally] {
            assert!(game.keywords(recipient).contains(keyword), "{name}");
        }
        assert!(!game.keywords(enemy).contains(keyword), "{name}");
        let late = put(&mut game, PLAYER, "Bear Cub", Zone::Hand);
        cast(&mut game, late, None);
        settle(&mut game);
        assert!(!game.keywords(late).contains(keyword), "{name}");
        let enemy_ally = put(&mut game, OTHER, "Stonework Puma", Zone::Hand);
        assert!(game.move_object(enemy_ally, Zone::Battlefield).moved);
        settle(&mut game);
        assert!(!game.keywords(late).contains(keyword), "{name}");
        let envoy = put(&mut game, PLAYER, "Expedition Envoy", Zone::Hand);
        cast(&mut game, envoy, None);
        settle(&mut game);
        let view = game.object_view(envoy);
        assert_eq!((view.power, view.toughness), (2, 1));
        assert!(view.has_subtype("Ally") && view.has_subtype("Human") && view.has_subtype("Scout"));
        assert!(game.keywords(late).contains(keyword), "{name}");
        game.finish_cleanup();
        assert!(!game.keywords(late).contains(keyword), "{name}");
    }
}

#[test]
fn kor_entanglers_targets_only_opposing_creatures_for_each_friendly_rally() {
    let mut game = scenario(PLAYER);
    let entanglers = put(&mut game, PLAYER, "Kor Entanglers", Zone::Hand);
    let ally = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let foes =
        ["Grizzly Bears", "Hill Giant"].map(|name| put(&mut game, OTHER, name, Zone::Battlefield));
    cast(&mut game, entanglers, None);
    pass_pair(&mut game);
    reject(&mut game, target(ally));
    act(&mut game, target(foes[0]));
    settle(&mut game);
    assert_eq!(stats(&game, entanglers), (3, 4));
    assert!(game.object_view(foes[0]).tapped);
    assert!(!game.object_view(foes[1]).tapped);
    let envoy = put(&mut game, PLAYER, "Expedition Envoy", Zone::Hand);
    cast(&mut game, envoy, None);
    pass_pair(&mut game);
    act(&mut game, target(foes[1]));
    settle(&mut game);
    assert!(game.object_view(foes[1]).tapped);
}

#[test]
fn angel_of_renewal_counts_live_friendly_creatures_including_itself() {
    let mut game = scenario(PLAYER);
    let angel = put(&mut game, PLAYER, "Angel of Renewal", Zone::Hand);
    let lost = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, PLAYER, "Hill Giant", Zone::Battlefield);
    put(&mut game, OTHER, "Hill Giant", Zone::Battlefield);
    let response = put(&mut game, OTHER, "Boomerang", Zone::Hand);
    let life = game.state.players[PLAYER.index()].life;
    cast(&mut game, angel, None);
    pass_pair(&mut game);
    assert_eq!(stats(&game, angel), (4, 4));
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    act(&mut game, Action::Pass);
    cast(&mut game, response, Some(Target::Card(lost)));
    settle(&mut game);
    assert_eq!(game.state.players[PLAYER.index()].life, life + 2);
}

#[test]
fn emeria_shepherd_can_decline_hand_return_or_use_a_nonbasic_plains() {
    for land in ["Forest", "Hallowed Fountain"] {
        let mut game = scenario(PLAYER);
        let shepherd = put(&mut game, PLAYER, "Emeria Shepherd", Zone::Hand);
        let own = put(&mut game, PLAYER, "Shivan Dragon", Zone::Graveyard);
        let invalid_land = put(&mut game, PLAYER, "Island", Zone::Graveyard);
        let foreign = put(&mut game, OTHER, "Short Bow", Zone::Graveyard);
        cast(&mut game, shepherd, None);
        settle(&mut game);
        assert_eq!(stats(&game, shepherd), (4, 4));
        assert!(game.keywords(shepherd).contains(Keywords::FLYING));
        play_land(&mut game, land);
        if land == "Hallowed Fountain" {
            act(&mut game, Action::ChooseEntryLife { pay: false });
        }
        for invalid in [invalid_land, foreign] {
            reject(&mut game, target(invalid));
        }
        act(&mut game, target(own));
        pass_pair(&mut game);
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        settle(&mut decline);
        assert_eq!(decline.object_view(own).zone, Zone::Graveyard);
        act(&mut game, Action::ChooseOptional { accept: true });
        if land == "Hallowed Fountain" {
            let mut hand = game.clone();
            act(&mut hand, Action::FinishGraveyardReturn);
            settle(&mut hand);
            assert_eq!(hand.object_view(own).zone, Zone::Hand);
            let object = game.object_ref(own);
            act(&mut game, Action::SelectGraveyardReturn { object });
            settle(&mut game);
            assert_eq!(game.object_view(own).zone, Zone::Battlefield);
        } else {
            settle(&mut game);
            assert_eq!(game.object_view(own).zone, Zone::Hand);
        }
    }
}

#[test]
fn guardian_taps_for_any_land_but_skips_untap_for_a_departed_island() {
    for (name, skip) in [("Forest", false), ("Island", true)] {
        let mut game = scenario(PLAYER);
        let guardian = put(&mut game, PLAYER, "Guardian of Tazeem", Zone::Hand);
        let ours = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
        let theirs = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
        let response = put(&mut game, OTHER, "Boomerang", Zone::Hand);
        cast(&mut game, guardian, None);
        settle(&mut game);
        assert_eq!(stats(&game, guardian), (4, 5));
        assert!(game.keywords(guardian).contains(Keywords::FLYING));
        let land = play_land(&mut game, name);
        reject(&mut game, target(ours));
        act(&mut game, target(theirs));
        act(&mut game, Action::Pass);
        cast(&mut game, response, Some(Target::Card(land)));
        settle(&mut game);
        assert!(game.object_view(theirs).tapped);
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        game.finish_cleanup();
        assert_eq!(game.object_view(theirs).tapped, skip);
    }
}

#[test]
fn tidecaller_returns_printed_awaken_and_gives_only_friendly_land_creatures_flying() {
    let mut game = scenario(PLAYER);
    let caller = put(&mut game, PLAYER, "Halimar Tidecaller", Zone::Hand);
    let awaken = put(&mut game, PLAYER, "Clutch of Currents", Zone::Graveyard);
    let opposing = put(&mut game, OTHER, "Clutch of Currents", Zone::Graveyard);
    let wrong = put(&mut game, PLAYER, "Divination", Zone::Graveyard);
    let animated = put(&mut game, PLAYER, "Crawling Barrens", Zone::Battlefield);
    let their_animated = put(&mut game, OTHER, "Crawling Barrens", Zone::Battlefield);
    let land = put(&mut game, PLAYER, "Forest", Zone::Battlefield);
    let bears = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    for card in [animated, their_animated] {
        if card == their_animated {
            act(&mut game, Action::Pass);
        }
        act(
            &mut game,
            Action::AnnounceActivate {
                card,
                ability: 1,
                counter_payment: Counters::default(),
            },
        );
        pay(&mut game);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseOptional { accept: true });
        settle(&mut game);
    }
    cast(&mut game, caller, None);
    pass_pair(&mut game);
    for card in [opposing, wrong] {
        reject(&mut game, target(card));
    }
    act(&mut game, target(awaken));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(awaken).zone, Zone::Graveyard);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(awaken).zone, Zone::Hand);
    assert_eq!(stats(&game, caller), (2, 3));
    assert!(game.keywords(animated).contains(Keywords::FLYING));
    for exclude in [caller, their_animated, land, bears] {
        assert!(!game.keywords(exclude).contains(Keywords::FLYING));
    }
}

#[test]
fn retreats_offer_their_own_modes_before_targets_and_resolution() {
    let mut game = scenario(PLAYER);
    let retreat = put(&mut game, PLAYER, "Retreat to Emeria", Zone::Hand);
    let scout = put(&mut game, PLAYER, "Lantern Scout", Zone::Battlefield);
    let creature = put(&mut game, PLAYER, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, retreat, None);
    settle(&mut game);
    play_land(&mut game, "Forest");
    let mut tokens = game.clone();
    act(&mut tokens, Action::ChooseMode { mode: 0 });
    settle(&mut tokens);
    let view = tokens.observe(PLAYER);
    let token = view.objects.iter().find(|row| row.is_token()).unwrap();
    assert!(token.has_subtype("Kor") && token.has_subtype("Ally"));
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 1));
    assert!(tokens.keywords(creature).contains(Keywords::LIFELINK));
    assert!(tokens.keywords(scout).contains(Keywords::LIFELINK));
    act(&mut game, Action::ChooseMode { mode: 1 });
    settle(&mut game);
    assert_eq!(stats(&game, creature), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));

    let mut game = scenario(PLAYER);
    let retreat = put(&mut game, PLAYER, "Retreat to Coralhelm", Zone::Hand);
    let creature = put(&mut game, OTHER, "Grizzly Bears", Zone::Battlefield);
    cast(&mut game, retreat, None);
    settle(&mut game);
    play_land(&mut game, "Forest");
    let mut tap = game.clone();
    act(&mut tap, Action::ChooseMode { mode: 0 });
    act(&mut tap, target(creature));
    pass_pair(&mut tap);
    let mut decline = tap.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(!decline.object_view(creature).tapped);
    act(&mut tap, Action::ChooseOptional { accept: true });
    settle(&mut tap);
    assert!(tap.object_view(creature).tapped);
    act(&mut game, Action::ChooseMode { mode: 1 });
    pass_pair(&mut game);
    let scry = game.observe(PLAYER).library_choice.unwrap();
    let top = game.top_library_card(PLAYER).unwrap();
    assert_eq!(scry.remaining.len(), 1);
    assert_eq!(scry.remaining[0].id, top);
    assert!(game.observe(OTHER).library_choice.is_none());
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut game);
    assert_eq!(
        game.state.players[PLAYER.index()].library.first(),
        Some(&top)
    );
    assert!(!game.object_view(creature).tapped);
}
