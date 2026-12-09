//! March of the Machine scenarios for collector numbers 1 through 72.

mod support;

use rustmage as _;
use rustmage_core::{cards::*, engine::*};
use support::*;

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate_first(game: &mut Game, source: CardId) {
    choose(game, |action| {
        matches!(action, Action::Activate { card, ability: 0, .. }
            | Action::AnnounceActivate { card, ability: 0, .. } if *card == source)
    });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn named_token(game: &Game, name: &str) -> Vec<CardId> {
    let token = Card::from_name(name).unwrap();
    game.state
        .objects
        .iter()
        .enumerate()
        .filter(|(_, object)| object.zone == Zone::Battlefield && object.card == token)
        .map(|(id, _)| id as CardId)
        .collect()
}

fn order_own_triggers(game: &mut Game) {
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(game, |action| matches!(action, Action::PutTrigger { .. }));
    }
}

#[test]
fn aerial_boost_and_meeting_of_minds_use_actual_convoke_payments() {
    use rustmage_core::engine::convoke::ConvokeContribution;

    let player = Player::P0;
    let mut game = scenario(player);
    let lion = put(&mut game, player, "Savannah Lions", Zone::Battlefield);
    let scout = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let target = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let aerial = put(&mut game, player, "Aerial Boost", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: aerial });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(lion);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::White,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(lion).tapped);
    assert_eq!(stats(&game, target), (5, 5));
    assert!(game.keywords(target).contains(Keywords::FLYING));

    let meeting = put(&mut game, player, "Meeting of Minds", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: meeting });
    act(&mut game, Action::BeginConvoke);
    let object = game.object_ref(scout);
    act(
        &mut game,
        Action::ChooseConvoker {
            object,
            contribution: ConvokeContribution::Generic,
        },
    );
    pay(&mut game);
    settle(&mut game);
    assert!(game.object_view(scout).tapped);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}

#[test]
fn printed_combat_abilities_and_the_coalition_token_are_present() {
    let player = Player::P1;
    let mut game = scenario(player);
    for (name, power, toughness, keyword) in [
        ("Alabaster Host Sanctifier", 2, 2, Keywords::LIFELINK),
        ("Kithkin Billyrider", 1, 3, Keywords::DOUBLE_STRIKE),
        ("Knight of the New Coalition", 2, 2, Keywords::VIGILANCE),
    ] {
        let card = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert_eq!(stats(&game, card), (power, toughness));
        assert!(game.keywords(card).contains(keyword), "{name}");
    }
    let knights = named_token(&game, "@token/mom-knight-vigilance");
    assert_eq!(knights.len(), 1);
    assert_eq!(stats(&game, knights[0]), (2, 2));
    assert!(game.keywords(knights[0]).contains(Keywords::VIGILANCE));
    assert_eq!(game.object_view(knights[0]).colors, 3);
}

#[test]
fn inspired_charge_and_sigiled_sentinel_grant_only_their_frozen_recipients() {
    let player = Player::P0;
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let charge = put(&mut game, player, "Inspired Charge", Zone::Hand);
    cast(&mut game, charge, None);
    settle(&mut game);
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, recipient), (4, 3));
    assert_eq!(stats(&game, opponent), (2, 2));
    assert_eq!(stats(&game, late), (2, 2));

    let sentinel = put(&mut game, player, "Sigiled Sentinel", Zone::Hand);
    cast(&mut game, sentinel, None);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(opponent),
        },
    );
    settle(&mut game);
    assert_eq!(game.counter_count(opponent, CounterKind::PlusOne), 1);
    assert!(game.keywords(opponent).contains(Keywords::VIGILANCE));
    assert!(game.keywords(sentinel).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, sentinel), (2, 2));
}

#[test]
fn incubators_enter_with_counters_and_awakening_sees_the_transformed_subtype() {
    let player = Player::P0;
    let mut game = scenario(player);
    let awakening = put(&mut game, player, "Phyrexian Awakening", Zone::Hand);
    cast(&mut game, awakening, None);
    settle(&mut game);
    let incubator = named_token(&game, "@token/incubator")[0];
    assert_eq!(game.counter_count(incubator, CounterKind::PlusOne), 4);
    assert!(!game.keywords(incubator).contains(Keywords::VIGILANCE));
    activate_first(&mut game, incubator);
    settle(&mut game);
    assert!(game.object_view(incubator).has_subtype("Phyrexian"));
    assert!(game.keywords(incubator).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, incubator), (4, 4));

    let defector = put(&mut game, player, "Infected Defector", Zone::Hand);
    cast(&mut game, defector, None);
    settle(&mut game);
    assert!(game.keywords(defector).contains(Keywords::VIGILANCE));
    game.move_object(defector, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(named_token(&game, "@token/incubator").len(), 1);

    let eyes = put(&mut game, player, "Eyes of Gitaxias", Zone::Hand);
    cast(&mut game, eyes, None);
    settle(&mut game);
    let incubators = named_token(&game, "@token/incubator");
    assert_eq!(incubators.len(), 2);
    for token in incubators {
        assert_eq!(game.counter_count(token, CounterKind::PlusOne), 3);
    }
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn monastery_mentor_and_its_tokens_have_independent_prowess() {
    let player = Player::P1;
    let mut game = scenario(player);
    let mentor = put(&mut game, player, "Monastery Mentor", Zone::Hand);
    cast(&mut game, mentor, None);
    settle(&mut game);
    let mut first_token = None;
    for count in 1..=2 {
        let spell = put(&mut game, player, "Divination", Zone::Hand);
        cast(&mut game, spell, None);
        order_own_triggers(&mut game);
        settle(&mut game);
        let monks = named_token(&game, "@token/tdm-monk-prowess");
        assert_eq!(monks.len(), count);
        assert_eq!(stats(&game, mentor), (2 + count as i128, 2 + count as i128));
        if let Some(monastery_token) = first_token {
            assert_eq!(stats(&game, monastery_token), (2, 2));
            assert_eq!(stats(&game, monks[1]), (1, 1));
        } else {
            assert_eq!(stats(&game, monks[0]), (1, 1));
            first_token = Some(monks[0]);
        }
    }
}

#[test]
fn hawker_funds_analysts_activation_but_not_spells() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hawker = put(&mut game, player, "Omen Hawker", Zone::Battlefield);
    let analyst = put(&mut game, player, "Furtive Analyst", Zone::Battlefield);
    let candidate = put(&mut game, player, "Opt", Zone::Hand);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let drawn = put(&mut game, player, "Shock", Zone::Library);
    game.state.players[player.index()].mana = [0; 6];
    assert!(game.keywords(analyst).contains(Keywords::VIGILANCE));
    choose(&mut game, |action| {
        matches!(action, Action::ActivateMana { card, ability: 0, production, .. }
            if *card == hawker && *production == [0, 1, 0, 0, 0, 1])
    });
    assert!(game.object_view(hawker).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0, 1, 0, 0, 0, 1]);
    reject(&mut game, Action::AnnounceCast { card: candidate });
    activate_first(&mut game, analyst);
    pass_pair(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert!(game.object_view(analyst).tapped);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
}

#[test]
fn surge_of_salvation_shields_red_damage_but_preserves_live_creature_relation() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let existing = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let surge = put(&mut game, player, "Surge of Salvation", Zone::Hand);
    cast(&mut game, surge, None);
    settle(&mut game);
    assert!(game.state.players[player.index()].hexproof_until_end_turn);
    assert!(game.keywords(existing).contains(Keywords::HEXPROOF));

    let late = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    assert!(!game.keywords(late).contains(Keywords::HEXPROOF));
    let red = put(&mut game, opponent, "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, red, Some(Target::Card(late)));
    settle(&mut game);
    assert_eq!(game.object_view(late).damage, 0);
    assert_eq!(game.observe(player).creature_damage_shields.len(), 1);
}

#[test]
fn moment_of_truth_commits_a_private_choice_in_each_destination_order() {
    let player = Player::P1;
    let mut game = scenario(player);
    let lower = put(&mut game, player, "Forest", Zone::Library);
    let bottom = put(&mut game, player, "Shock", Zone::Library);
    let hand = put(&mut game, player, "Negate", Zone::Library);
    let graveyard = put(&mut game, player, "Disenchant", Zone::Library);
    let moment = put(&mut game, player, "Moment of Truth", Zone::Hand);
    cast(&mut game, moment, None);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: lower });
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: hand });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(hand).zone, Zone::Hand);
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: graveyard });
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(graveyard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].library[0], bottom);
}
