//! March of the Machine scenarios for collector numbers 73 through 145.

mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn preening_champion_enters_as_a_flying_knight_and_creates_the_blue_red_elemental() {
    let player = Player::P0;
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Preening Champion", Zone::Hand);
    cast(&mut game, champion, None);
    settle(&mut game);
    assert_eq!(stats(&game, champion), (2, 2));
    assert!(game.keywords(champion).contains(Keywords::FLYING));
    assert!(game.has_subtype(champion, "Knight"));

    let elemental: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(elemental.len(), 1);
    assert_eq!(elemental[0].controller, player);
    assert_eq!((elemental[0].power, elemental[0].toughness), (1, 1));
    assert_eq!(elemental[0].colors, 2 | 8);
    assert!(elemental[0].has_subtype("Elemental"));
}

#[test]
fn protocol_knight_checks_for_another_knight_after_you_choose_an_opposing_creature() {
    let player = Player::P1;
    let mut game = scenario(player);
    let knight = put(&mut game, player, "Protocol Knight", Zone::Hand);
    let other = put(&mut game, player, "Knight of Malice", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, knight, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(knight),
        },
    );
    target(&mut game, victim);
    let mut alone = game.clone();
    alone.move_object(other, Zone::Graveyard);
    settle(&mut alone);
    assert!(alone.object_view(victim).tapped);
    assert_eq!(alone.counter_count(victim, CounterKind::Stun), 0);

    settle(&mut game);
    assert_eq!(stats(&game, knight), (3, 4));
    assert!(game.object_view(victim).tapped);
    assert_eq!(game.counter_count(victim, CounterKind::Stun), 1);
}

#[test]
fn saiba_cryptomancer_can_flash_in_and_grants_only_hexproof_from_backup() {
    let player = Player::P0;
    let mut game = scenario(player);
    game.state.active = player.other();
    let cryptomancer = put(&mut game, player, "Saiba Cryptomancer", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, cryptomancer, None);
    pass_pair(&mut game);
    let mut itself = game.clone();
    target(&mut itself, cryptomancer);
    settle(&mut itself);
    assert_eq!(stats(&itself, cryptomancer), (1, 2));
    assert_eq!(itself.counter_count(ally, CounterKind::PlusOne), 0);

    target(&mut game, ally);
    settle(&mut game);
    assert_eq!(stats(&game, cryptomancer), (0, 1));
    assert_eq!(stats(&game, ally), (3, 3));
    assert!(
        game.keywords(cryptomancer)
            .contains(Keywords::FLASH.union(Keywords::HEXPROOF))
    );
    assert!(game.keywords(ally).contains(Keywords::HEXPROOF));
    assert!(!game.keywords(ally).contains(Keywords::FLASH));
    game.finish_cleanup();
    assert!(!game.keywords(ally).contains(Keywords::HEXPROOF));
    assert_eq!(game.counter_count(ally, CounterKind::PlusOne), 1);
}

#[test]
fn thunderhead_squadron_and_transcendent_message_convoke_a_blue_creature() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P1;
    for (name, x) in [
        ("Thunderhead Squadron", None),
        ("Transcendent Message", Some(2)),
    ] {
        let mut game = scenario(player);
        let convoker = put(&mut game, player, "Spectral Sailor", Zone::Battlefield);
        let spell = put(&mut game, player, name, Zone::Hand);
        game.state.players[player.index()].mana = if x.is_some() {
            [0, 3, 0, 0, 0, 2]
        } else {
            [0, 0, 0, 0, 0, 5]
        };
        act(&mut game, Action::AnnounceCast { card: spell });
        if let Some(value) = x {
            act(&mut game, Action::ChooseX { value });
        }
        act(&mut game, Action::BeginConvoke);
        let object = game.object_ref(convoker);
        reject(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Red,
            },
        );
        act(
            &mut game,
            Action::ChooseConvoker {
                object,
                contribution: ConvokeContribution::Blue,
            },
        );
        assert!(!game.object_view(convoker).tapped);
        pay(&mut game);
        assert!(game.object_view(convoker).tapped);

        settle(&mut game);
        if let Some(amount) = x {
            assert_eq!(
                game.state.players[player.index()].cards_drawn_this_turn,
                u64::from(amount)
            );
            assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
        } else {
            assert_eq!(stats(&game, spell), (3, 4));
            assert!(game.keywords(spell).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn zhalfirin_shapecraft_changes_base_stats_then_draws_only_if_its_target_is_legal() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Zhalfirin Shapecraft", Zone::Hand);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(victim, CounterKind::PlusOne, 1);
    cast(&mut game, spell, Some(Target::Card(victim)));
    let mut blinked = game.clone();
    blinked.move_object(victim, Zone::Exile);
    blinked.move_object(victim, Zone::Battlefield);
    settle(&mut blinked);
    assert_eq!(stats(&blinked, victim), (2, 2));
    assert_eq!(
        blinked.state.players[player.index()].cards_drawn_this_turn,
        0
    );

    settle(&mut game);
    assert_eq!(stats(&game, victim), (5, 4));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    game.finish_cleanup();
    assert_eq!(stats(&game, victim), (3, 3));
}

fn activate(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
}

fn activation_route(game: &mut Game, controller: Player, route: ActivationCostRoute) {
    let cost = game
        .observe(controller)
        .cost_choices
        .into_iter()
        .find(|choice| choice.activation_route == Some(route))
        .unwrap()
        .index;
    act(game, Action::ChooseActivationCost { cost });
    pay(game);
}

#[test]
fn rona_loots_untaps_and_can_take_a_land_from_the_damage_sources_controller() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let rona = put(
        &mut game,
        player,
        "Rona, Herald of Invasion",
        Zone::Battlefield,
    );
    let discard = put(&mut game, player, "Island", Zone::Hand);
    let legend = put(&mut game, player, "Zul Ashur, Lich Lord", Zone::Hand);
    activate(&mut game, rona, 0);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    pass_pair(&mut game);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert!(game.object_view(rona).tapped);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    cast(&mut game, legend, None);
    settle(&mut game);
    assert!(!game.object_view(rona).tapped);
    let life = game.state.players[player.index()].life;
    let object = game.object_ref(rona);
    activate(&mut game, rona, 1);
    activation_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
    settle(&mut game);
    assert_eq!(game.object_ref(rona), object);
    assert_eq!(game.state.players[player.index()].life, life - 2);
    assert_eq!(stats(&game, rona), (5, 5));
    assert!(game.keywords(rona).contains(Keywords::TRAMPLE));

    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    let mountain = put(&mut game, opponent, "Mountain", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, shock, Some(Target::Card(rona)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(mountain).zone, Zone::Exile);
    let mut decline = game.clone();
    choose(&mut decline, |action| {
        matches!(action, Action::ChooseOptional { accept: false })
    });
    settle(&mut decline);
    assert_eq!(decline.object_view(mountain).zone, Zone::Exile);
    choose(&mut game, |action| {
        matches!(action, Action::ChooseOptional { accept: true })
    });
    settle(&mut game);
    assert_eq!(game.object_view(mountain).zone, Zone::Battlefield);
    assert_eq!(game.object_view(mountain).owner, opponent);
    assert_eq!(game.object_view(mountain).controller, player);
}

#[test]
fn skyclave_invader_offers_the_exact_private_top_land_or_puts_the_card_in_hand() {
    let player = Player::P1;
    for (name, is_land) in [("Island", true), ("Bear Cub", false)] {
        let mut game = scenario(player);
        let flyer = put(&mut game, player, "Skyclave Aerialist", Zone::Battlefield);
        let under = put(&mut game, player, "Forest", Zone::Library);
        let top = put(&mut game, player, name, Zone::Library);
        assert_eq!(stats(&game, flyer), (2, 1));
        assert!(game.keywords(flyer).contains(Keywords::FLYING));

        activate(&mut game, flyer, 0);
        activation_route(&mut game, player, ActivationCostRoute::Printed);
        pass_pair(&mut game);
        pass_pair(&mut game);
        assert_eq!(stats(&game, flyer), (2, 4));
        assert!(game.keywords(flyer).contains(Keywords::FLYING));
        let visible = game.observe(player).library_selection.unwrap();
        assert_eq!(visible.remaining.len(), 1);
        assert_eq!(visible.remaining[0].reference, game.object_ref(top));
        assert_eq!(visible.candidates.len(), usize::from(is_land));
        assert!(game.observe(player.other()).library_selection.is_none());
        reject(&mut game, Action::SelectLibrary { card: under });
        let mut keep = game.clone();
        act(&mut keep, Action::FinishLibrarySelection);
        assert_eq!(keep.object_view(top).zone, Zone::Hand);
        assert_eq!(keep.state.players[player.index()].cards_drawn_this_turn, 0);
        if is_land {
            act(&mut game, Action::SelectLibrary { card: top });
            act(&mut game, Action::FinishLibrarySelection);
            assert_eq!(game.object_view(top).zone, Zone::Battlefield);
            assert!(!game.object_view(top).tapped);
        } else {
            reject(&mut game, Action::SelectLibrary { card: top });
        }
    }
}

#[test]
fn see_double_checks_the_opponents_graveyard_and_copies_both_kinds_without_being_copied() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let modal = put(&mut game, player, "See Double", Zone::Hand);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    if game.actor() != Some(player) {
        act(&mut game, Action::Pass);
    }
    for _ in 0..8 {
        put(&mut game, player, "Forest", Zone::Graveyard);
    }
    for _ in 0..7 {
        put(&mut game, opponent, "Forest", Zone::Graveyard);
    }
    let mut below = game.clone();
    act(&mut below, Action::AnnounceCast { card: modal });
    reject(&mut below, Action::ChooseMode { mode: 2 });
    let eighth = put(&mut game, opponent, "Forest", Zone::Graveyard);
    act(&mut game, Action::AnnounceCast { card: modal });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(shock),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    pay(&mut game);
    game.move_object(eighth, Zone::Exile);

    if game.actor() != Some(opponent) {
        act(&mut game, Action::Pass);
    }
    let another = put(&mut game, opponent, "See Double", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: another });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(modal),
        },
    );
    pay(&mut game);
    while game.state.stack.len() == 3 {
        act(&mut game, Action::Pass);
    }
    assert!(game.state.stack.iter().all(|item| !item.is_copy));
    pass_pair(&mut game);
    act(&mut game, Action::FinishStackTargets);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 16);
    let tokens: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|view| view.zone == Zone::Battlefield && view.is_token())
        .collect();
    assert_eq!(tokens.len(), 1);
    assert_eq!(tokens[0].controller, player);
    assert_eq!((tokens[0].power, tokens[0].toughness), (2, 2));
    assert!(tokens[0].has_subtype("Bear"));
}

#[test]
fn stasis_field_replaces_abilities_and_base_stats_until_the_aura_leaves() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(
        &mut game,
        player.other(),
        "Spectral Sailor",
        Zone::Battlefield,
    );
    let aura = put(&mut game, player, "Stasis Field", Zone::Hand);
    game.add_counter(creature, CounterKind::PlusOne, 1);
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(
        game.object_view(aura).attached_to,
        Some(game.object_ref(creature))
    );
    assert_eq!(stats(&game, creature), (1, 3));
    assert!(game.keywords(creature).contains(Keywords::DEFENDER));
    assert!(!game.keywords(creature).contains(Keywords::FLYING));
    act(&mut game, Action::Pass);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: creature,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    game.move_object(aura, Zone::Graveyard);
    assert_eq!(stats(&game, creature), (2, 2));
    assert!(game.keywords(creature).contains(Keywords::FLYING));
    activate(&mut game, creature, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.other().index()].cards_drawn_this_turn,
        1
    );
}

#[test]
fn tidal_terror_cycles_for_an_island_or_taps_two_other_creatures_to_evade_blocks() {
    let player = Player::P1;
    let mut cycling = scenario(player);
    let terror = put(&mut cycling, player, "Tidal Terror", Zone::Hand);
    let island = put(&mut cycling, player, "Island", Zone::Library);
    let mountain = put(&mut cycling, player, "Mountain", Zone::Library);
    activate(&mut cycling, terror, 0);
    pay(&mut cycling);
    assert_eq!(cycling.object_view(terror).zone, Zone::Graveyard);
    pass_pair(&mut cycling);
    reject(&mut cycling, Action::ChooseSearch { card: mountain });
    act(&mut cycling, Action::ChooseSearch { card: island });
    act(&mut cycling, Action::FinishSearch);
    assert_eq!(cycling.object_view(island).zone, Zone::Hand);

    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Tidal Terror", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opposing = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.step = Step::BeginCombat;
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(!decline.object_view(ally).tapped);
    assert!(
        !decline
            .keywords(attacker)
            .contains(Keywords::CANT_BE_BLOCKED)
    );
    let opposing_ref = game.object_ref(opposing);
    reject(
        &mut game,
        Action::ChooseAdditionalCost {
            object: opposing_ref,
        },
    );
    for helper in [ally, other] {
        let object = game.object_ref(helper);
        act(&mut game, Action::ChooseAdditionalCost { object });
        assert!(!game.object_view(helper).tapped);
    }
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    assert!(game.object_view(ally).tapped);
    assert!(game.object_view(other).tapped);
    assert!(game.keywords(attacker).contains(Keywords::CANT_BE_BLOCKED));
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: opposing,
            attacker,
        },
    );
}
