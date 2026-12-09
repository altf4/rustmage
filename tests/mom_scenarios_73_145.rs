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

fn send_unblocked_attacker(game: &mut Game, attacker: CardId) {
    game.state.step = Step::BeginCombat;
    pass_pair(game);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    pass_pair(game);
    act(game, Action::FinishBlockers);
    pass_pair(game);
}

#[test]
fn wicked_slumber_can_put_both_stun_counters_on_the_same_tapped_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let second = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let spell = put(&mut game, player, "Wicked Slumber", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Card(first), Target::Card(second)],
    );
    pass_pair(&mut game);
    let chosen = Action::ChooseEffectObject {
        object: game.object_ref(first),
    };
    act(&mut game, chosen.clone());
    act(&mut game, chosen);
    settle(&mut game);
    assert!(game.object_view(first).tapped && game.object_view(second).tapped);
    assert_eq!(game.counter_count(first, CounterKind::Stun), 2);
    assert_eq!(game.counter_count(second, CounterKind::Stun), 0);
}

#[test]
fn zephyr_singer_puts_flying_counters_only_on_its_convoke_receipt() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P0;
    let mut game = scenario(player);
    let contributor = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let bystander = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let singer = put(&mut game, player, "Zephyr Singer", Zone::Hand);
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 1];
    act(&mut game, Action::AnnounceCast { card: singer });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(contributor);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, singer), (3, 4));
    assert!(
        game.keywords(singer)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    assert_eq!(game.counter_count(contributor, CounterKind::Flying), 1);
    assert!(game.keywords(contributor).contains(Keywords::FLYING));
    assert_eq!(game.counter_count(bystander, CounterKind::Flying), 0);
}

#[test]
fn mindstinger_draws_after_the_transformed_creature_actually_hits_a_player() {
    let player = Player::P1;
    let mut game = scenario(player);
    let agent = put(&mut game, player, "Aetherblade Agent", Zone::Battlefield);
    assert_eq!(stats(&game, agent), (1, 1));
    assert!(game.keywords(agent).contains(Keywords::DEATHTOUCH));
    activate(&mut game, agent, 0);
    activation_route(&mut game, player, ActivationCostRoute::Printed);
    settle(&mut game);
    assert_eq!(stats(&game, agent), (3, 3));
    assert!(game.keywords(agent).contains(Keywords::DEATHTOUCH));
    send_unblocked_attacker(&mut game, agent);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 17);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn archpriest_can_lend_its_reanimation_trigger_and_deathtouch_along_with_backup() {
    let player = Player::P0;
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Archpriest of Shadows", Zone::Hand);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let dead = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Graveyard);
    cast(&mut game, priest, None);
    pass_pair(&mut game);
    target(&mut game, attacker);
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (3, 3));
    assert!(game.keywords(attacker).contains(Keywords::DEATHTOUCH));
    assert!(game.keywords(priest).contains(Keywords::DEATHTOUCH));
    send_unblocked_attacker(&mut game, attacker);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foreign),
        },
    );
    target(&mut game, dead);
    settle(&mut game);
    assert_eq!(game.object_view(dead).zone, Zone::Battlefield);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    game.finish_cleanup();
    assert!(!game.keywords(attacker).contains(Keywords::DEATHTOUCH));
    assert_eq!(game.counter_count(attacker, CounterKind::PlusOne), 1);
}

#[test]
fn battle_fan_flashes_in_to_protect_one_recipient_and_can_equip_a_different_one() {
    let player = Player::P1;
    let mut game = scenario(player);
    let fan = put(&mut game, player, "Bladed Battle-Fan", Zone::Hand);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.active = player.other();
    cast(&mut game, fan, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    target(&mut game, first);
    settle(&mut game);
    assert_eq!(stats(&game, first), (3, 2));
    assert!(game.keywords(first).contains(Keywords::INDESTRUCTIBLE));
    game.finish_cleanup();
    assert!(!game.keywords(first).contains(Keywords::INDESTRUCTIBLE));
    game.state.active = player;
    game.state.priority = player;
    game.state.step = Step::Main1;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    activate(&mut game, fan, 0);
    target(&mut game, second);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, first), (2, 2));
    assert_eq!(stats(&game, second), (3, 2));
    assert!(!game.keywords(second).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn blightsower_makes_a_saproling_when_transformed_and_again_when_it_dies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let thallid = put(&mut game, player, "Blightreaper Thallid", Zone::Battlefield);
    let removal = put(&mut game, player, "Deadly Derision", Zone::Hand);
    activate(&mut game, thallid, 0);
    activation_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
    settle(&mut game);
    assert_eq!(stats(&game, thallid), (3, 3));
    let saprolings = |branch: &Game| {
        branch
            .observe(player)
            .objects
            .into_iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.is_token()
                    && object.has_subtype("Phyrexian")
                    && object.has_subtype("Saproling")
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(saprolings(&game).len(), 1);
    cast(&mut game, removal, Some(Target::Card(thallid)));
    settle(&mut game);
    assert_eq!(game.object_view(thallid).zone, Zone::Graveyard);
    let tokens = saprolings(&game);
    assert_eq!(tokens.len(), 2);
    assert!(
        tokens
            .iter()
            .all(|token| token.colors == 16 && (token.power, token.toughness) == (1, 1))
    );
}

#[test]
fn processor_incubates_using_last_known_power_and_huntmaster_spends_its_exact_costs() {
    let player = Player::P0;
    let mut game = scenario(player);
    let processor = put(&mut game, player, "Bloated Processor", Zone::Battlefield);
    let huntmaster = put(
        &mut game,
        player,
        "Compleated Huntmaster",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let invalid = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let removal = put(&mut game, player, "Deadly Derision", Zone::Hand);
    let incubators = |branch: &Game| {
        let mut counters: Vec<_> = branch
            .observe(player)
            .objects
            .into_iter()
            .filter_map(|object| {
                (object.zone == Zone::Battlefield
                    && object.is_token()
                    && object.has_subtype("Incubator"))
                .then(|| branch.counter_count(object.id, CounterKind::PlusOne))
            })
            .collect();
        counters.sort_unstable();
        counters
    };

    let mut processor_branch = game.clone();
    activate(&mut processor_branch, processor, 0);
    let invalid = processor_branch.object_ref(invalid);
    reject(
        &mut processor_branch,
        Action::ChooseAdditionalCost { object: invalid },
    );
    let sacrifice = processor_branch.object_ref(huntmaster);
    act(
        &mut processor_branch,
        Action::ChooseAdditionalCost { object: sacrifice },
    );
    pay(&mut processor_branch);
    settle(&mut processor_branch);
    assert_eq!(stats(&processor_branch, processor), (4, 3));
    assert_eq!(
        processor_branch.object_view(huntmaster).zone,
        Zone::Graveyard
    );
    cast(
        &mut processor_branch,
        removal,
        Some(Target::Card(processor)),
    );
    settle(&mut processor_branch);
    assert_eq!(incubators(&processor_branch), [4]);

    activate(&mut game, huntmaster, 0);
    let source = game.object_ref(huntmaster);
    reject(&mut game, Action::ChooseAdditionalCost { object: source });
    let artifact = game.object_ref(ally);
    act(&mut game, Action::ChooseAdditionalCost { object: artifact });
    assert!(!game.object_view(huntmaster).tapped);
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(huntmaster).tapped);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(incubators(&game), [3]);
}

#[test]
fn nightmare_can_convoke_to_shrink_one_creature_and_aetherborn_grants_lifelink() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P0;
    let mut game = scenario(player);
    let nightmare = put(&mut game, player, "Collective Nightmare", Zone::Hand);
    let aetherborn = put(&mut game, player, "Consuming Aetherborn", Zone::Hand);
    let convoker = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, Action::AnnounceCast { card: nightmare });
    target(&mut game, enemy);
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(convoker);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Black,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(convoker).tapped);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);

    game.state.players[player.index()].mana = [8; 6];
    cast(&mut game, aetherborn, None);
    pass_pair(&mut game);
    target(&mut game, attacker);
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (3, 3));
    assert!(game.keywords(aetherborn).contains(Keywords::LIFELINK));
    assert!(game.keywords(attacker).contains(Keywords::LIFELINK));
    send_unblocked_attacker(&mut game, attacker);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    game.finish_cleanup();
    assert!(!game.keywords(attacker).contains(Keywords::LIFELINK));
}

#[test]
fn deadly_derision_targets_a_planeswalker_and_requires_a_live_target_to_create_treasure() {
    let player = Player::P0;
    let mut game = scenario(player);
    let walker = put(
        &mut game,
        player.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let derision = put(&mut game, player, "Deadly Derision", Zone::Hand);
    cast(&mut game, derision, Some(Target::Card(walker)));
    let count = |branch: &Game| {
        branch
            .observe(player)
            .objects
            .into_iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.is_token()
                    && object.has_subtype("Treasure")
            })
            .count()
    };
    let mut lost = game.clone();
    lost.move_object(walker, Zone::Exile);
    settle(&mut lost);
    assert_eq!(count(&lost), 0);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(count(&game), 1);
}

#[test]
fn recycler_pays_with_itself_or_an_artifact_creature_and_familiar_drains_on_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recycler = put(&mut game, player, "Dreg Recycler", Zone::Battlefield);
    let familiar = put(&mut game, player, "Etched Familiar", Zone::Battlefield);
    activate(&mut game, recycler, 0);
    let mut self_sacrifice = game.clone();
    let recycler_ref = self_sacrifice.object_ref(recycler);
    act(
        &mut self_sacrifice,
        Action::ChooseAdditionalCost {
            object: recycler_ref,
        },
    );
    pay(&mut self_sacrifice);
    settle(&mut self_sacrifice);
    assert_eq!(self_sacrifice.object_view(recycler).zone, Zone::Graveyard);
    assert_eq!(self_sacrifice.state.players[player.index()].life, 21);

    let familiar_ref = game.object_ref(familiar);
    act(
        &mut game,
        Action::ChooseAdditionalCost {
            object: familiar_ref,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(recycler).tapped);
    assert_eq!(game.object_view(familiar).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.state.players[player.other().index()].life, 17);
}

#[test]
fn final_flourish_requires_a_paid_sacrifice_for_the_larger_reduction() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Final Flourish", Zone::Hand);
    let material = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let giant = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    let mut ordinary = game.clone();
    act(&mut ordinary, Action::ChooseKicker { pay: false });
    target(&mut ordinary, giant);
    pay(&mut ordinary);
    settle(&mut ordinary);
    assert_eq!(stats(&ordinary, giant), (1, 1));
    assert!(ordinary.on_battlefield(material));

    act(&mut game, Action::ChooseKicker { pay: true });
    target(&mut game, giant);
    let material_ref = game.object_ref(material);
    act(
        &mut game,
        Action::ChooseAdditionalCost {
            object: material_ref,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(material).zone, Zone::Graveyard);
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
}

#[test]
fn conversion_and_gift_observe_the_same_controlled_phyrexian_death() {
    let player = Player::P1;
    let mut game = scenario(player);
    let gift = put(&mut game, player, "Gift of Compleation", Zone::Hand);
    let aura = put(&mut game, player, "Failed Conversion", Zone::Hand);
    let own = put(&mut game, player, "Etched Familiar", Zone::Battlefield);
    cast(&mut game, gift, None);
    settle(&mut game);
    let incubator = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.has_subtype("Incubator"))
        .unwrap()
        .id;
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 3);

    cast(&mut game, aura, Some(Target::Card(own)));
    let mut graveyard_choices = 0;
    for _ in 0..30 {
        match game.state.pending {
            Pending::OrderTriggers { .. } => choose(&mut game, |action| {
                matches!(action, Action::PutTrigger { .. })
            }),
            Pending::EffectLibrary { .. } => {
                choose(&mut game, |action| {
                    matches!(
                        action,
                        Action::ArrangeLibrary {
                            destination: LibraryDestination::Graveyard,
                            ..
                        }
                    )
                });
                graveyard_choices += 1;
            }
            Pending::Priority if game.state.stack.is_empty() => break,
            Pending::Priority => act(&mut game, Action::Pass),
            pending => panic!("unexpected pending choice {pending:?}"),
        }
    }
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(aura).zone, Zone::Graveyard);
    assert_eq!(graveyard_choices, 3);
}

#[test]
fn guerrilla_mills_both_players_and_exiles_itself_before_choosing_a_battle() {
    let player = Player::P1;
    let mut game = scenario(player);
    let faerie = put(&mut game, player, "Flitting Guerrilla", Zone::Battlefield);
    let spell = put(&mut game, player, "Deadly Derision", Zone::Hand);
    let battle = put(&mut game, player, "Invasion of Segovia", Zone::Library);
    let island = put(&mut game, player, "Island", Zone::Library);
    let opposing = put(&mut game, player.other(), "Bear Cub", Zone::Library);
    cast(&mut game, spell, Some(Target::Card(faerie)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(island).zone, Zone::Graveyard);
    assert_eq!(game.object_view(battle).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).zone, Zone::Graveyard);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(faerie).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(faerie).zone, Zone::Exile);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opposing),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(island),
        },
    );
    target(&mut game, battle);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.last(),
        Some(&battle)
    );
}

#[test]
fn deluge_applies_its_extra_reduction_once_to_a_green_white_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let deluge = put(&mut game, player, "Glistening Deluge", Zone::Hand);
    let both = put(
        &mut game,
        player,
        "Sovereign Okinec Ahau",
        Zone::Battlefield,
    );
    let unrelated = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let green = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, deluge, None);
    settle(&mut game);
    assert_eq!(stats(&game, both), (0, 1));
    assert_eq!(stats(&game, unrelated), (2, 2));
    assert_eq!(game.object_view(green).zone, Zone::Graveyard);
    game.finish_cleanup();
    assert_eq!(stats(&game, both), (3, 4));
}

#[test]
fn mauler_swampcycles_or_gives_another_creature_two_counters_and_menace() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mauler = put(&mut game, player, "Gloomfang Mauler", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let swamp = put(&mut game, player, "Swamp", Zone::Library);
    let mut cycling = game.clone();
    activate(&mut cycling, mauler, 0);
    pay(&mut cycling);
    pass_pair(&mut cycling);
    act(&mut cycling, Action::ChooseSearch { card: swamp });
    act(&mut cycling, Action::FinishSearch);
    assert_eq!(cycling.object_view(swamp).zone, Zone::Hand);
    assert_eq!(cycling.object_view(mauler).zone, Zone::Graveyard);

    cast(&mut game, mauler, None);
    pass_pair(&mut game);
    target(&mut game, creature);
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
    assert!(game.keywords(mauler).contains(Keywords::MENACE));
    assert!(game.keywords(creature).contains(Keywords::MENACE));
    game.finish_cleanup();
    assert!(!game.keywords(creature).contains(Keywords::MENACE));
}

#[test]
fn butcher_sacrifices_an_artifact_then_grants_menace_and_boosts_other_phyrexians() {
    let player = Player::P1;
    let mut game = scenario(player);
    let butcher = put(&mut game, player, "Grafted Butcher", Zone::Graveyard);
    let artifact = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let familiar = put(&mut game, player, "Etched Familiar", Zone::Battlefield);
    let opponent = put(
        &mut game,
        player.other(),
        "Etched Familiar",
        Zone::Battlefield,
    );
    activate(&mut game, butcher, 0);
    let artifact_ref = game.object_ref(artifact);
    act(
        &mut game,
        Action::ChooseAdditionalCost {
            object: artifact_ref,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.object_view(butcher).zone, Zone::Battlefield);
    assert_eq!(stats(&game, butcher), (2, 2));
    assert_eq!(stats(&game, familiar), (4, 3));
    assert_eq!(stats(&game, opponent), (3, 2));
    assert!(game.keywords(butcher).contains(Keywords::MENACE));
    assert!(game.keywords(familiar).contains(Keywords::MENACE));
    assert!(!game.keywords(opponent).contains(Keywords::MENACE));
    game.finish_cleanup();
    assert_eq!(stats(&game, familiar), (4, 3));
    assert!(!game.keywords(familiar).contains(Keywords::MENACE));
}

#[test]
fn shade_requires_a_battlefield_departure_and_drinker_exiles_to_incubate() {
    let player = Player::P0;
    let mut game = scenario(player);
    let shade = put(&mut game, player, "Ichor Shade", Zone::Battlefield);
    let drinker = put(&mut game, player, "Ichor Drinker", Zone::Graveyard);
    let material = put(
        &mut game,
        player.other(),
        "Goldvein Pick",
        Zone::Battlefield,
    );
    assert!(
        game.object_view(drinker)
            .card
            .info()
            .keywords
            .contains(Keywords::LIFELINK)
    );
    activate(&mut game, drinker, 0);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(drinker).zone, Zone::Exile);
    let incubator = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.has_subtype("Incubator"))
        .unwrap()
        .id;
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 2);
    game.state.step = Step::Main2;
    let mut no_departure = game.clone();
    pass_pair(&mut no_departure);
    settle(&mut no_departure);
    assert_eq!(no_departure.counter_count(shade, CounterKind::PlusOne), 0);

    game.move_object(material, Zone::Graveyard);
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(shade, CounterKind::PlusOne), 1);
}

#[test]
fn strobe_knight_uses_two_actual_casts_to_unlock_a_vigilant_knight() {
    let player = Player::P0;
    let mut game = scenario(player);
    let knight = put(&mut game, player, "Xerex Strobe-Knight", Zone::Battlefield);
    assert!(
        game.keywords(knight)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let activation = Action::AnnounceActivate {
        card: knight,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, activation.clone());
    for number in 0..2 {
        let shock = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, shock, Some(Target::Player(player.other())));
        settle(&mut game);
        if number == 0 {
            reject(&mut game, activation.clone());
        }
    }
    act(&mut game, activation);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert!(game.object_view(knight).tapped);
    let tokens: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(tokens.len(), 1);
    let token = &tokens[0];
    assert!(token.has_subtype("Knight"));
    assert_eq!(token.colors, 1 | 2);
    assert_eq!((token.power, token.toughness), (2, 2));
    assert!(game.keywords(token.id).contains(Keywords::VIGILANCE));
}

#[test]
fn breach_selects_from_both_graveyards_and_changes_current_creature_subtypes() {
    let player = Player::P0;
    let mut game = scenario(player);
    let breach = put(&mut game, player, "Breach the Multiverse", Zone::Hand);
    let old = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let mine = put(&mut game, player, "Grizzly Bears", Zone::Library);
    let walker = put(
        &mut game,
        player.other(),
        "Ajani, Caller of the Pride",
        Zone::Library,
    );
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Library);
    cast(&mut game, breach, None);
    pass_pair(&mut game);
    for _ in 0..2 {
        let action = game.legal_actions().into_iter().find(|action| {
            matches!(action, Action::SelectGraveyardReturn { object } if [mine, walker].contains(&object.card))
        }).expect("one still-unselected graveyard card");
        act(&mut game, action);
    }
    settle(&mut game);
    assert_eq!(game.object_view(foreign).zone, Zone::Graveyard);
    assert!(game.on_battlefield(mine) && game.on_battlefield(walker));
    assert_eq!(game.object_view(walker).controller, player);
    assert!(game.has_subtype(mine, "Phyrexian") && game.has_subtype(mine, "Bear"));
    assert!(game.has_subtype(old, "Phyrexian"));
    assert!(!game.has_subtype(walker, "Phyrexian"));
}

#[test]
fn ayara_uses_sacrificed_mana_value_and_later_returns_and_exiles_the_creature() {
    let player = Player::P1;
    let mut game = scenario(player);
    let ayara = put(
        &mut game,
        player,
        "Ayara, Widow of the Realm",
        Zone::Battlefield,
    );
    let sacrifice = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    activate(&mut game, ayara, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player.other()),
        },
    );
    let own = game.object_ref(ayara);
    reject(&mut game, Action::ChooseAdditionalCost { object: own });
    let material = game.object_ref(sacrifice);
    act(&mut game, Action::ChooseAdditionalCost { object: material });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(game.state.players[player.other().index()].life, 18);
    assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);

    activate(&mut game, ayara, 1);
    activation_route(&mut game, player, ActivationCostRoute::Printed);
    settle(&mut game);
    assert_eq!(stats(&game, ayara), (4, 4));
    pass_pair(&mut game);
    target(&mut game, sacrifice);
    settle(&mut game);
    assert_eq!(game.object_view(sacrifice).zone, Zone::Battlefield);
    assert!(game.keywords(sacrifice).contains(Keywords::HASTE));
    game.move_object(ayara, Zone::Graveyard);
    game.state.step = Step::Main2;
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(sacrifice).zone, Zone::Exile);
}

#[test]
fn skald_backup_produces_two_combat_damage_steps_for_its_recipient() {
    let player = Player::P0;
    let mut game = scenario(player);
    let skald = put(&mut game, player, "Fearless Skald", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, skald, None);
    pass_pair(&mut game);
    target(&mut game, creature);
    settle(&mut game);
    assert!(game.keywords(skald).contains(Keywords::DOUBLE_STRIKE));
    assert!(game.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
    assert_eq!(stats(&game, creature), (3, 3));
    send_unblocked_attacker(&mut game, creature);
    assert_eq!(game.state.players[player.other().index()].life, 17);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.other().index()].life, 14);
    game.finish_cleanup();
    assert!(!game.keywords(creature).contains(Keywords::DOUBLE_STRIKE));
}

#[test]
fn gremlin_incubates_its_boosted_power_and_charger_can_mountaincycle() {
    let player = Player::P0;
    let mut game = scenario(player);
    let gremlin = put(&mut game, player, "Furnace Gremlin", Zone::Battlefield);
    let charger = put(&mut game, player, "Furnace Host Charger", Zone::Hand);
    let mountain = put(&mut game, player, "Mountain", Zone::Library);
    let lethal = put(&mut game, player, "Shock", Zone::Hand);
    assert!(
        game.object_view(charger)
            .card
            .info()
            .keywords
            .contains(Keywords::HASTE)
    );
    for _ in 0..2 {
        activate(&mut game, gremlin, 0);
        pay(&mut game);
        settle(&mut game);
    }
    assert_eq!(stats(&game, gremlin), (3, 2));
    cast(&mut game, lethal, Some(Target::Card(gremlin)));
    settle(&mut game);
    let incubator = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.has_subtype("Incubator"))
        .unwrap()
        .id;
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 3);
    activate(&mut game, charger, 0);
    pay(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseSearch { card: mountain });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(mountain).zone, Zone::Hand);
    assert_eq!(game.object_view(charger).zone, Zone::Graveyard);
}

#[test]
fn furnace_reins_untaps_and_borrows_a_creature_that_makes_treasure_in_combat() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let reins = put(&mut game, player, "Furnace Reins", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.state.objects[creature as usize].tapped = true;
    cast(&mut game, reins, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(!game.object_view(creature).tapped);
    assert_eq!(game.object_view(creature).controller, player);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    send_unblocked_attacker(&mut game, creature);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert!(game.observe(player).objects.iter().any(|object| {
        object.zone == Zone::Battlefield
            && object.controller == player
            && object.has_subtype("Treasure")
    }));
    game.finish_cleanup();
    assert_eq!(game.object_view(creature).controller, opponent);
    assert!(!game.keywords(creature).contains(Keywords::HASTE));
}

#[test]
fn scrounger_lends_an_optional_discard_draw_trigger_to_a_mana_creature() {
    let player = Player::P1;
    let mut game = scenario(player);
    let scrounger = put(&mut game, player, "Hangar Scrounger", Zone::Hand);
    let helper = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let discard = put(&mut game, player, "Island", Zone::Hand);
    cast(&mut game, scrounger, None);
    pass_pair(&mut game);
    target(&mut game, helper);
    settle(&mut game);
    assert_eq!(game.counter_count(helper, CounterKind::PlusOne), 1);
    act(&mut game, Action::TapMana { card: helper });
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert_eq!(decline.object_view(discard).zone, Zone::Hand);
    assert_eq!(
        decline.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    act(&mut game, Action::Discard { card: discard });
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn harried_artisan_can_pay_life_and_keeps_haste_while_gaining_flying() {
    let player = Player::P1;
    let mut game = scenario(player);
    let artisan = put(&mut game, player, "Harried Artisan", Zone::Hand);
    cast(&mut game, artisan, None);
    settle(&mut game);
    let exact = game.object_ref(artisan);
    assert_eq!(stats(&game, artisan), (2, 3));
    assert!(game.keywords(artisan).contains(Keywords::HASTE));
    assert!(!game.keywords(artisan).contains(Keywords::FLYING));
    activate(&mut game, artisan, 0);
    activation_route(&mut game, player, ActivationCostRoute::PhyrexianLife);
    settle(&mut game);
    assert_eq!(game.object_ref(artisan), exact);
    assert_eq!(stats(&game, artisan), (3, 4));
    assert_eq!(game.state.players[player.index()].life, 18);
    assert!(
        game.keywords(artisan)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
}

#[test]
fn into_the_fire_hits_listed_permanents_or_replaces_selected_hand_cards() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Into the Fire", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let walker = put(
        &mut game,
        opponent,
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let battle = put(&mut game, player, "Invasion of Belenon", Zone::Battlefield);
    let exact = game.object_ref(battle);
    game.add_counter(battle, CounterKind::Defense, 5);
    game.set_battle_protector(exact, opponent);
    let in_hand = put(&mut game, player, "Island", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });

    let mut damage = game.clone();
    act(&mut damage, Action::ChooseMode { mode: 0 });
    pay(&mut damage);
    settle(&mut damage);
    assert_eq!(damage.object_view(creature).zone, Zone::Graveyard);
    assert_eq!(damage.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(damage.counter_count(battle, CounterKind::Defense), 3);
    assert!(damage.on_battlefield(artifact));
    assert_eq!(damage.state.players[opponent.index()].life, 20);

    act(&mut game, Action::ChooseMode { mode: 1 });
    pay(&mut game);
    pass_pair(&mut game);
    let mut none = game.clone();
    act(&mut none, Action::FinishEffectChoice);
    assert_eq!(none.state.players[player.index()].cards_drawn_this_turn, 1);
    let bottom = game.object_ref(in_hand);
    act(&mut game, Action::BottomHandCard { object: bottom });
    act(&mut game, Action::FinishEffectChoice);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&in_hand)
    );
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn kaldheim_exiles_the_hand_and_pyre_triggers_on_a_land_discard_cost() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let siege = put(&mut game, player, "Invasion of Kaldheim", Zone::Hand);
    let old = put(&mut game, player, "Mountain", Zone::Hand);
    let old_spell = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, siege, None);
    settle(&mut game);
    assert_eq!(game.counter_count(siege, CounterKind::Defense), 4);
    assert_eq!(game.object_view(old).zone, Zone::Exile);
    assert_eq!(game.object_view(old_spell).zone, Zone::Exile);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    assert!(
        game.legal_actions()
            .contains(&Action::PlayLand { card: old })
    );

    let dealer = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.apply_damage_batch(&[DamageEvent {
        source: game.damage_source(dealer),
        target: Target::Card(siege),
        amount: 4,
        preventable: true,
        combat: false,
    }]);
    game.prepare_triggers();
    pass_pair(&mut game);
    let exiled = game.object_ref(siege);
    act(
        &mut game,
        Action::CastExiledDuringResolution {
            object: exiled,
            face: CastFace::Back,
        },
    );
    pay(&mut game);
    if matches!(game.state.pending, Pending::ResolutionCasts { .. }) {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(
        game.object_view(siege).card.name(),
        "Pyre of the World Tree"
    );

    let land = put(&mut game, player, "Island", Zone::Hand);
    let not_land = put(&mut game, player, "Shock", Zone::Hand);
    let top = put(&mut game, player, "Swamp", Zone::Library);
    activate(&mut game, siege, 0);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    let invalid = game.object_ref(not_land);
    reject(&mut game, Action::ChooseAdditionalCost { object: invalid });
    let payable = game.object_ref(land);
    act(&mut game, Action::ChooseAdditionalCost { object: payable });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    assert!(
        game.legal_actions()
            .contains(&Action::PlayLand { card: top })
    );
}

#[test]
fn doombringer_drains_an_opponent_or_adjusts_defense_by_the_current_protector() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let doombringer = put(&mut game, player, "Etched Host Doombringer", Zone::Hand);
    let yours = put(&mut game, player, "Invasion of Belenon", Zone::Battlefield);
    let theirs = put(
        &mut game,
        opponent,
        "Invasion of Belenon",
        Zone::Battlefield,
    );
    for (battle, protector) in [(yours, opponent), (theirs, player)] {
        let exact = game.object_ref(battle);
        game.add_counter(battle, CounterKind::Defense, 5);
        game.set_battle_protector(exact, protector);
    }
    cast(&mut game, doombringer, None);
    pass_pair(&mut game);
    let mut drain = game.clone();
    act(&mut drain, Action::ChooseMode { mode: 0 });
    reject(
        &mut drain,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut drain,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    settle(&mut drain);
    assert_eq!(drain.state.players[player.index()].life, 22);
    assert_eq!(drain.state.players[opponent.index()].life, 18);

    for (battle, defense) in [(yours, 2), (theirs, 8)] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseMode { mode: 1 });
        target(&mut branch, battle);
        settle(&mut branch);
        assert_eq!(branch.counter_count(battle, CounterKind::Defense), defense);
    }
}

#[test]
fn broodlord_convoke_applies_to_a_private_searched_spell_while_the_permission_outlasts_it() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let broodlord = put(&mut game, player, "Hoarding Broodlord", Zone::Hand);
    let helper = put(&mut game, player, "Vampire Nighthawk", Zone::Battlefield);
    let prey = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Stab", Zone::Library);
    cast(&mut game, broodlord, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    reject(&mut game, Action::FinishSearch);
    act(&mut game, Action::ChooseSearch { card: spell });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(spell).zone, Zone::Exile);
    assert!(
        game.observe(opponent)
            .objects
            .iter()
            .all(|object| object.id != spell)
    );
    assert!(game.keywords(broodlord).contains(Keywords::FLYING));

    let announce = Action::AnnounceExile { card: spell };
    game.state.players[player.index()].mana = [0; 6];
    let mut gone = game.clone();
    gone.move_object(broodlord, Zone::Graveyard);
    reject(&mut gone, announce.clone());
    gone.state.players[player.index()].mana = [0, 0, 1, 0, 0, 0];
    act(&mut gone, announce.clone());
    target(&mut gone, prey);
    pay(&mut gone);
    settle(&mut gone);
    assert_eq!(gone.object_view(prey).zone, Zone::Graveyard);

    act(&mut game, announce);
    target(&mut game, prey);
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(helper);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Black,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(helper).tapped);
    assert_eq!(game.object_view(prey).zone, Zone::Graveyard);
}
