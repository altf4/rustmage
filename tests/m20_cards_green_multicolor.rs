//! Actual Core Set 2020 card wiring and cross-card interactions.
use crate::support::*;
use rustmage::Card;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance(game: &mut Game, condition: impl Fn(&Game) -> bool) {
    for _ in 0..32 {
        if condition(game) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("M20 choice or resolution exceeded 32 actions");
}

fn resolve(game: &mut Game) {
    advance(game, |game| {
        game.state.pending == Pending::Priority
            && game.state.stack.is_empty()
            && game.state.pending_triggers.is_empty()
            && game.state.resolving.is_none()
    });
}

fn announce_ability(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

#[test]
fn green_and_multicolor_creature_stats_and_intrinsic_keywords_enter_through_a_cast() {
    let player = Player::P0;
    let rows = [
        ("Canopy Spider", (1, 3), Keywords::REACH),
        ("Centaur Courser", (3, 3), Keywords::NONE),
        ("Greenwood Sentinel", (2, 2), Keywords::VIGILANCE),
        ("Mammoth Spider", (3, 5), Keywords::REACH),
        ("Sedge Scorpion", (1, 1), Keywords::DEATHTOUCH),
        (
            "Lightning Stormkin",
            (2, 2),
            Keywords::FLYING.union(Keywords::HASTE),
        ),
        ("Woodland Mystic", (1, 1), Keywords::NONE),
    ];
    for (name, expected, keywords) in rows {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        assert!(game.on_battlefield(card), "{name}");
        assert_eq!(stats(&game, card), expected, "{name}");
        assert_eq!(game.keywords(card), keywords, "{name}");
        if name == "Woodland Mystic" {
            game.state.objects[card as usize].summoning_sick = false;
            game.state.players[player.index()].mana = [0; 6];
            let production = [0, 0, 0, 0, 1, 0];
            choose(&mut game, |action| {
                matches!(action, Action::ActivateMana { card: source, production: mana, .. } if *source == card && *mana == production)
                    || matches!(action, Action::TapMana { card: source } if *source == card)
            });
            assert_eq!(game.state.players[player.index()].mana, production);
            assert!(game.object_view(card).tapped);
        }
    }
}

#[test]
fn wolf_producers_grow_woodland_champion_and_the_saddle_attaches_to_its_wolf() {
    let player = Player::P1;
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Woodland Champion", Zone::Hand);
    cast(&mut game, champion, None);
    settle(&mut game);

    let wolf_count = |game: &Game| {
        game.observe(player)
            .objects
            .iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token()
                    && object.has_subtype("Wolf")
            })
            .count()
    };
    let pup = put(&mut game, player, "Ferocious Pup", Zone::Hand);
    cast(&mut game, pup, None);
    resolve(&mut game);
    assert_eq!((wolf_count(&game), stats(&game, pup)), (1, (0, 1)));
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 1);

    let giant = put(&mut game, player, "Howling Giant", Zone::Hand);
    cast(&mut game, giant, None);
    resolve(&mut game);
    assert_eq!(wolf_count(&game), 3);
    assert!(game.keywords(giant).contains(Keywords::REACH));
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 3);

    let aura = put(&mut game, player, "Wolfkin Bond", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(pup)));
    resolve(&mut game);
    assert_eq!(wolf_count(&game), 4);
    assert_eq!(stats(&game, pup), (2, 3));
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 4);

    let saddle = put(&mut game, player, "Wolfrider's Saddle", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 6];
    cast(&mut game, saddle, None);
    resolve(&mut game);
    assert_eq!(wolf_count(&game), 5);
    assert_eq!(game.counter_count(champion, CounterKind::PlusOne), 5);
    let wolf = game.state.objects[saddle as usize]
        .attached_to
        .unwrap()
        .card;
    assert!(game.object_view(wolf).is_token());
    assert!(game.has_subtype(wolf, "Wolf"));
    assert_eq!(stats(&game, wolf), (3, 3));
    assert!(game.keywords(wolf).contains(Keywords::MAX_ONE_BLOCKER));

    act(&mut game, announce_ability(saddle, 0));
    act(&mut game, target(champion));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, wolf), (2, 2));
    assert_eq!(stats(&game, champion), (8, 8));
    assert!(game.keywords(champion).contains(Keywords::MAX_ONE_BLOCKER));
}

#[test]
fn healer_natural_end_and_pulse_apply_their_life_gain_and_zone_changes() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let healer = put(&mut game, player, "Healer of the Glade", Zone::Hand);
    cast(&mut game, healer, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);

    let equipment = put(&mut game, opponent, "Short Bow", Zone::Battlefield);
    let destroy = put(&mut game, player, "Natural End", Zone::Hand);
    cast(&mut game, destroy, Some(Target::Card(equipment)));
    settle(&mut game);
    assert_eq!(game.object_view(equipment).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 26);

    let land = put(&mut game, opponent, "Forest", Zone::Graveyard);
    let pulse = put(&mut game, player, "Pulse of Murasa", Zone::Hand);
    cast(&mut game, pulse, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).owner, opponent);
    assert_eq!(game.state.players[player.index()].life, 32);
    assert_eq!(game.hand_count(opponent), 1);
}

#[test]
fn feral_invocation_casts_at_instant_speed_while_oakenform_waits_for_main_phase() {
    let player = Player::P0;
    let mut game = scenario(player.other());
    game.state.step = Step::End;
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let flash = put(&mut game, player, "Feral Invocation", Zone::Hand);
    let aura = put(&mut game, player, "Oakenform", Zone::Hand);
    act(&mut game, Action::Pass);
    reject(&mut game, Action::AnnounceCast { card: aura });
    cast(&mut game, flash, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 4));
    pass_pair(&mut game);
    assert_eq!(game.state.active, player);
    advance(&mut game, |game| game.state.step == Step::Main1);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 2];
    cast(&mut game, aura, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (7, 7));
}

#[test]
fn barkhide_troll_spends_its_counter_and_sandwalla_observes_its_turn_limit() {
    let player = Player::P0;
    let mut game = scenario(player);
    let troll = put(&mut game, player, "Barkhide Troll", Zone::Hand);
    let lizard = put(&mut game, player, "Frilled Sandwalla", Zone::Hand);
    for card in [troll, lizard] {
        cast(&mut game, card, None);
        settle(&mut game);
    }
    assert_eq!(game.counter_count(troll, CounterKind::PlusOne), 1);
    let protection = Action::AnnounceActivate {
        card: troll,
        ability: 0,
        counter_payment: Counters::of(CounterKind::PlusOne, 1),
    };
    act(&mut game, protection.clone());
    pay_if_needed(&mut game);
    assert_eq!(game.counter_count(troll, CounterKind::PlusOne), 0);
    assert!(!game.keywords(troll).contains(Keywords::HEXPROOF));
    settle(&mut game);
    assert!(game.keywords(troll).contains(Keywords::HEXPROOF));
    reject(&mut game, protection);

    let pump = announce_ability(lizard, 0);
    act(&mut game, pump.clone());
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, lizard), (3, 3));
    reject(&mut game, pump.clone());
    game.state.step = Step::End;
    pass_pair(&mut game);
    assert_eq!(game.state.active, player.other());
    assert_eq!(stats(&game, lizard), (1, 1));
    assert!(!game.keywords(troll).contains(Keywords::HEXPROOF));
    act(&mut game, Action::Pass);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    assert!(game.legal_actions().contains(&pump));
}

fn named(name: &str) -> Card {
    Card::from_name(name).unwrap_or_else(|| panic!("unknown card {name}"))
}

fn replace_library(game: &mut Game, player: Player, names: &[&str]) -> Vec<CardId> {
    for card in game.state.players[player.index()].library.clone() {
        game.move_object(card, Zone::Exile);
    }
    let mut cards: Vec<_> = names
        .iter()
        .rev()
        .map(|name| put(game, player, name, Zone::Library))
        .collect();
    cards.reverse();
    cards
}

fn graveyard_play(game: &Game, id: CardId) -> Option<Action> {
    let exact = game.object_ref(id);
    game.legal_actions().into_iter().find(|action| {
        matches!(
            action,
            Action::AnnounceGraveyardPaid { object, .. }
                | Action::PlayGrantedGraveyardLand { object, .. }
                if *object == exact
        )
    })
}

#[test]
fn corpse_knight_and_moldervine_reclamation_count_their_own_batches() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let enchantment = put(&mut game, player, "Moldervine Reclamation", Zone::Hand);
    let knight = put(&mut game, player, "Corpse Knight", Zone::Hand);
    let giant = put(&mut game, player, "Howling Giant", Zone::Hand);
    for card in [enchantment, knight] {
        cast(&mut game, card, None);
        resolve(&mut game);
    }
    assert_eq!(game.state.players[opponent.index()].life, 20);
    cast(&mut game, giant, None);
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 17);

    let sweep = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, sweep, None);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].life, 24);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);
    assert_eq!(game.hand_count(player), 4);
    assert!(game.on_battlefield(enchantment));
}

#[test]
fn ethereal_elk_can_find_its_vivien_in_the_graveyard_and_crocodile_needs_her_in_play() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let elk = put(&mut game, player, "Ethereal Elk", Zone::Hand);
    let crocodile = put(&mut game, player, "Vivien's Crocodile", Zone::Battlefield);
    let vivien = put(
        &mut game,
        player,
        "Vivien, Nature's Avenger",
        Zone::Graveyard,
    );
    let wrong = put(&mut game, player, "Vivien, Arkbow Ranger", Zone::Graveyard);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let before = game.state.players[player.index()].library.clone();
    cast(&mut game, elk, None);
    let zones = Action::ChooseSearchZones {
        library: false,
        graveyard: true,
    };
    advance(&mut game, |game| game.legal_actions().contains(&zones));
    act(&mut game, zones);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    act(&mut game, Action::ChooseSearch { card: vivien });
    act(&mut game, Action::FinishSearch);
    resolve(&mut game);
    assert!(game.keywords(elk).contains(Keywords::TRAMPLE));
    assert!(
        game.observe(opponent)
            .known_hand
            .contains(&game.object_ref(vivien))
    );
    assert_eq!(game.top_library_card(player), Some(forest));
    assert_eq!(game.state.players[player.index()].library, before);
    assert_eq!(stats(&game, crocodile), (3, 3));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 4];
    cast(&mut game, vivien, None);
    settle(&mut game);
    assert_eq!(stats(&game, crocodile), (4, 4));
    game.change_controller(game.object_ref(vivien), opponent);
    assert_eq!(stats(&game, crocodile), (3, 3));
}

#[test]
fn kethis_pays_with_two_legendary_cards_and_grants_ordinary_legendary_plays() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Kethis, the Hidden Hand", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (3, 4));

    let first = put(&mut game, player, "Skrelv, Defector Mite", Zone::Graveyard);
    let second = put(
        &mut game,
        player,
        "Thalia, Guardian of Thraben",
        Zone::Graveyard,
    );
    let ordinary = put(&mut game, player, "Hill Giant", Zone::Graveyard);
    let artifact = put(&mut game, player, "The Irencrag", Zone::Graveyard);
    let land = put(&mut game, player, "Boseiju, Who Endures", Zone::Hand);
    let late = put(&mut game, player, "Eiganjo, Seat of the Empire", Zone::Hand);

    assert!(graveyard_play(&game, artifact).is_none());
    act(&mut game, announce_ability(source, 0));
    let cost = |game: &Game, card| Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    };
    let illegal = cost(&game, ordinary);
    reject(&mut game, illegal);
    let choose_first = cost(&game, first);
    act(&mut game, choose_first.clone());
    reject(&mut game, choose_first);
    let choose_second = cost(&game, second);
    act(&mut game, choose_second);
    pay_if_needed(&mut game);
    for paid in [first, second] {
        assert_eq!(game.object_view(paid).zone, Zone::Exile);
    }

    game.move_object(land, Zone::Graveyard);
    settle(&mut game);
    game.move_object(late, Zone::Graveyard);
    for excluded in [ordinary, late] {
        assert!(graveyard_play(&game, excluded).is_none());
    }

    let play = graveyard_play(&game, land).expect("Kethis allowed its captured legendary land");
    act(&mut game, play);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(!game.object_view(land).tapped);

    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    let cast = graveyard_play(&game, artifact).expect("Kethis reduces The Irencrag to one mana");
    act(&mut game, cast);
    let payment = [0, 0, 0, 0, 0, 1];
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(
        game.state.stack.last().unwrap().cast.unwrap().payment,
        payment
    );
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Battlefield);
}

#[test]
fn kaalia_privately_assigns_three_distinct_subtype_slots_and_reveals_the_picks() {
    let player = Player::P1;
    let mut game = scenario(player);
    let cards = replace_library(
        &mut game,
        player,
        &[
            "Crib Swap",
            "Serra Angel",
            "Serra Angel",
            "Abyssal Harvester",
            "Shivan Dragon",
            "Island",
            "Demon of Loathing",
        ],
    );
    let [changeling, angel, duplicate, demon, dragon, land, outside] =
        <[CardId; 7]>::try_from(cards).unwrap();
    let source = put(&mut game, player, "Kaalia, Zenith Seeker", Zone::Hand);
    cast(&mut game, source, None);
    advance(&mut game, |game| {
        game.observe(player).library_selection.is_some()
    });
    assert_eq!(stats(&game, source), (3, 3));
    assert!(
        game.keywords(source)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let view = game.observe(player).library_selection.unwrap();
    assert_eq!(
        (view.remaining.len(), view.minimum, view.maximum),
        (6, 0, 3)
    );
    assert!(view.reveal && !view.public);
    assert!(game.observe(player.other()).library_selection.is_none());
    let select = |card| Action::SelectLibrary { card };
    for excluded in [land, outside] {
        reject(&mut game, select(excluded));
    }
    let mut decline = game.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    resolve(&mut decline);
    assert_eq!(decline.hand_count(player), 0);

    act(&mut game, select(changeling));
    act(&mut game, select(angel));
    reject(&mut game, select(duplicate));
    assert!(game.legal_actions().contains(&select(dragon)));
    act(&mut game, select(demon));
    reject(&mut game, select(dragon));
    act(&mut game, Action::FinishLibrarySelection);
    resolve(&mut game);

    let public = game.observe(player.other());
    for selected in [changeling, angel, demon] {
        assert_eq!(game.object_view(selected).zone, Zone::Hand);
        assert!(public.known_hand.contains(&game.object_ref(selected)));
    }
    for remaining in [duplicate, dragon, land, outside] {
        assert_eq!(game.object_view(remaining).zone, Zone::Library);
        assert!(!public.objects.iter().any(|object| object.id == remaining));
    }
    assert_eq!(game.top_library_card(player), Some(outside));
}

#[test]
fn rienne_boosts_other_multicolor_creatures_and_returns_owned_cards_at_the_end_step() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Rienne, Angel of Rebirth", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (5, 4));
    assert!(game.keywords(source).contains(Keywords::FLYING));

    let friendly = put(&mut game, player, "Fleshtaker", Zone::Battlefield);
    let borrowed = put(&mut game, opponent, "Fleshtaker", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Fleshtaker", Zone::Battlefield);
    let mono = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), player);
    for card in [friendly, borrowed] {
        assert_eq!(stats(&game, card), (3, 2));
    }
    for card in [foreign, mono] {
        assert_eq!(stats(&game, card), (2, 2));
    }

    let wipe = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, wipe, None);
    resolve(&mut game);
    for card in [source, friendly, borrowed, foreign, mono] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    resolve(&mut game);
    assert_eq!(game.object_view(friendly).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(game.object_view(borrowed).owner, opponent);
    for excluded in [source, foreign, mono] {
        assert_eq!(game.object_view(excluded).zone, Zone::Graveyard);
    }
}

#[test]
fn scheming_symmetry_gives_both_players_an_independent_private_top_choice() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let own = replace_library(&mut game, player, &["Island", "Opt", "Forest"])[1];
    let theirs = replace_library(&mut game, opponent, &["Swamp", "Shock", "Mountain"])[1];
    let spell = put(&mut game, player, "Scheming Symmetry", Zone::Hand);
    announce(
        &mut game,
        spell,
        &[Target::Player(opponent), Target::Player(player)],
    );
    pass_pair(&mut game);
    for (chooser, card, other_card) in [(player, own, theirs), (opponent, theirs, own)] {
        assert_eq!(game.actor(), Some(chooser));
        let search = game.observe(chooser).search_choice.unwrap();
        assert_eq!((search.minimum, search.maximum), (1, 1));
        assert_eq!(search.destination, SearchDestination::Top);
        assert!(!search.reveal);
        assert!(game.observe(chooser.other()).search_choice.is_none());
        reject(&mut game, Action::ChooseSearch { card: other_card });
        act(&mut game, Action::ChooseSearch { card });
        act(&mut game, Action::FinishSearch);
    }
    assert!(game.state.resolving.is_none());
    for (owner, card) in [(player, own), (opponent, theirs)] {
        assert_eq!(game.top_library_card(owner), Some(card));
        assert_eq!(
            game.observe(owner).known_library_top[owner.index()]
                .unwrap()
                .object,
            game.object_ref(card)
        );
        assert!(game.observe(owner.other()).known_library_top[owner.index()].is_none());
    }
}

#[test]
fn veil_draws_for_blue_or_black_and_leaves_a_later_spell_uncounterable() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, protected) in [("Unsummon", true), ("Murder", true), ("Shock", false)] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let incoming = put(&mut game, opponent, name, Zone::Hand);
        let veil = put(&mut game, player, "Veil of Summer", Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, incoming, Some(Target::Card(creature)));
        act(&mut game, Action::Pass);
        cast(&mut game, veil, None);
        settle(&mut game);
        assert_eq!(game.on_battlefield(creature), protected);
        assert_eq!(game.hand_count(player), usize::from(protected));
        let shield = game.observe(player);
        let player_view = &shield.players[player.index()];
        let colors = (1 << ChoiceColor::Blue.index()) | (1 << ChoiceColor::Black.index());
        assert_eq!(player_view.hexproof_colors_until_end_turn, colors);

        let creature = put(&mut game, player, "Grizzly Bears", Zone::Hand);
        let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
        cast(&mut game, creature, None);
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(creature)));
        settle(&mut game);
        assert_eq!(game.object_view(counter).zone, Zone::Graveyard);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert!(
            !game.keywords(creature).intersects(
                Keywords::hexproof_from_color(ChoiceColor::Blue)
                    .union(Keywords::hexproof_from_color(ChoiceColor::Black))
            )
        );
    }
}

#[test]
fn yarok_doubles_reefs_private_look_without_turning_the_fallback_into_a_draw() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cards = replace_library(&mut game, player, &["Island", "Opt", "Forest"]);
    let (land, spell, untouched) = (cards[0], cards[1], cards[2]);
    put(
        &mut game,
        player,
        "Yarok, the Desecrated",
        Zone::Battlefield,
    );
    let reef = put(&mut game, player, "Risen Reef", Zone::Hand);
    let looks = |game: &Game| game.observe(player).library_selection.is_some();
    cast(&mut game, reef, None);
    advance(&mut game, looks);
    assert_eq!(
        game.observe(player).library_selection.unwrap().remaining[0].id,
        land
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::SelectLibrary { card: land });
    assert!(game.observe(player.other()).library_selection.is_none());
    act(&mut game, Action::FinishLibrarySelection);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(game.object_view(land).tapped);
    advance(&mut game, looks);
    let second = game.observe(player).library_selection.unwrap();
    assert_eq!(second.remaining[0].id, spell);
    assert!(second.candidates.is_empty());
    reject(&mut game, Action::SelectLibrary { card: spell });
    act(&mut game, Action::FinishLibrarySelection);
    resolve(&mut game);
    assert_eq!(game.object_view(spell).zone, Zone::Hand);
    assert_eq!(game.top_library_card(player), Some(untouched));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn vivien_arkbow_ranger_distributes_counters_uses_creature_damage_and_finds_a_creature() {
    let player = Player::P0;
    let opponent = player.other();
    let bear = named("Bear Cub");
    let opt = named("Opt");
    let outside = Game::new_with_outside(
        Config {
            decks: [vec![Card::Forest; 7], vec![Card::Island; 7]],
            seed: 44791,
            starting_player: player,
            deck_rules: DeckRules::Freeform,
        },
        OutsideGameConfig {
            mode: OutsideGameMode::CasualCollection,
            pools: [vec![opt, bear, Card::Island], vec![]],
        },
    )
    .unwrap();
    let mut game = scenario(player);
    game.state.outside_game = outside.state.outside_game;
    let first = put(
        &mut game,
        player,
        "Vampire of the Dire Moon",
        Zone::Battlefield,
    );
    let second = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let vivien = put(&mut game, player, "Vivien, Arkbow Ranger", Zone::Hand);
    cast(&mut game, vivien, None);
    settle(&mut game);
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 4);

    let mut no_targets = game.clone();
    act(&mut no_targets, announce_ability(vivien, 0));
    act(&mut no_targets, Action::FinishTargets);
    pay_if_needed(&mut no_targets);
    settle(&mut no_targets);
    assert_eq!(no_targets.counter_count(vivien, CounterKind::Loyalty), 5);
    assert_eq!(no_targets.counter_count(first, CounterKind::PlusOne), 0);
    assert!(!no_targets.keywords(first).contains(Keywords::TRAMPLE));

    let mut divided = game.clone();
    act(&mut divided, announce_ability(vivien, 0));
    act(&mut divided, target(first));
    act(&mut divided, target(second));
    if divided.legal_actions().contains(&Action::FinishTargets) {
        act(&mut divided, Action::FinishTargets);
    }
    for _ in 0..2 {
        if matches!(divided.state.pending, Pending::TargetAmount { .. }) {
            act(&mut divided, Action::AllocateTargetAmount { amount: 1 });
        }
    }
    pay_if_needed(&mut divided);
    settle(&mut divided);
    for creature in [first, second] {
        assert_eq!(divided.counter_count(creature, CounterKind::PlusOne), 1);
        assert!(divided.keywords(creature).contains(Keywords::TRAMPLE));
    }

    let mut fight = game.clone();
    act(&mut fight, announce_ability(vivien, 1));
    reject(&mut fight, target(second));
    act(&mut fight, target(first));
    act(&mut fight, target(second));
    if fight.legal_actions().contains(&Action::FinishTargets) {
        act(&mut fight, Action::FinishTargets);
    }
    pay_if_needed(&mut fight);
    let mut absent = fight.clone();
    absent.move_object(first, Zone::Hand);
    settle(&mut absent);
    assert_eq!(absent.object_view(second).zone, Zone::Battlefield);
    settle(&mut fight);
    assert_eq!(fight.counter_count(vivien, CounterKind::Loyalty), 1);
    assert_eq!(fight.object_view(second).zone, Zone::Graveyard);
    assert_eq!(fight.state.players[player.index()].life, 21);
    assert_eq!(fight.object_view(first).zone, Zone::Battlefield);

    game.add_counter(vivien, CounterKind::Loyalty, 1);
    act(&mut game, announce_ability(vivien, 2));
    pay_if_needed(&mut game);
    advance(&mut game, |game| {
        game.observe(player).outside_choice.is_some()
    });
    assert_eq!(game.object_view(vivien).zone, Zone::Graveyard);
    assert!(
        game.observe(opponent)
            .outside_choice
            .unwrap()
            .pool
            .is_none()
    );
    reject(&mut game, Action::ChooseOutsideCard { index: 0 });
    reject(&mut game, Action::ChooseOutsideCard { index: 2 });
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineOutsideCards);
    settle(&mut declined);
    assert_eq!(declined.hand_count(player), 0);
    act(&mut game, Action::ChooseOutsideCard { index: 1 });
    settle(&mut game);
    let revealed = game.observe(opponent).known_hand;
    assert_eq!(revealed.len(), 1);
    assert_eq!(game.object_view(revealed[0].card).card, bear);
    assert_eq!(game.object_view(revealed[0].card).zone, Zone::Hand);
}

#[test]
fn vivien_natures_avenger_reveals_the_first_creature_and_buffs_chosen_recipients() {
    let player = Player::P1;
    let mut game = scenario(player);
    let cards = replace_library(
        &mut game,
        player,
        &["Opt", "Island", "Hill Giant", "Grizzly Bears"],
    );
    let [instant, land, giant, next] = <[CardId; 4]>::try_from(cards).unwrap();
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let vivien = put(&mut game, player, "Vivien, Nature's Avenger", Zone::Hand);
    cast(&mut game, vivien, None);
    settle(&mut game);
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 3);

    let mut counters = game.clone();
    act(&mut counters, announce_ability(vivien, 0));
    act(&mut counters, target(ally));
    if counters.legal_actions().contains(&Action::FinishTargets) {
        act(&mut counters, Action::FinishTargets);
    }
    pay_if_needed(&mut counters);
    settle(&mut counters);
    assert_eq!(counters.counter_count(vivien, CounterKind::Loyalty), 4);
    assert_eq!(counters.counter_count(ally, CounterKind::PlusOne), 3);

    let mut ultimate = game.clone();
    ultimate.add_counter(vivien, CounterKind::Loyalty, 3);
    act(&mut ultimate, announce_ability(vivien, 2));
    act(&mut ultimate, target(ally));
    if ultimate.legal_actions().contains(&Action::FinishTargets) {
        act(&mut ultimate, Action::FinishTargets);
    }
    pay_if_needed(&mut ultimate);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(vivien).zone, Zone::Graveyard);
    assert_eq!(stats(&ultimate, ally), (12, 12));
    assert!(ultimate.keywords(ally).contains(Keywords::TRAMPLE));

    act(&mut game, announce_ability(vivien, 1));
    pay_if_needed(&mut game);
    for _ in 0..12 {
        if game.state.resolving.is_none()
            && game.state.stack.is_empty()
            && matches!(game.state.pending, Pending::Priority)
        {
            break;
        }
        choose(&mut game, |action| {
            matches!(
                action,
                Action::Pass | Action::SelectLibrary { .. } | Action::FinishLibrarySelection
            )
        });
    }
    assert!(game.state.resolving.is_none());
    assert_eq!(game.counter_count(vivien, CounterKind::Loyalty), 2);
    assert_eq!(game.object_view(giant).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(giant))
    );
    assert_eq!(game.top_library_card(player), Some(next));
    for missed in [instant, land] {
        assert_eq!(game.object_view(missed).zone, Zone::Library);
    }
}

#[test]
fn wakeroot_animation_thicket_crasher_and_trailblazer_follow_live_elementals() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let trail = put(&mut game, player, "Creeping Trailblazer", Zone::Battlefield);
    let crasher = put(&mut game, player, "Thicket Crasher", Zone::Battlefield);
    let root = put(&mut game, player, "Wakeroot Elemental", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    act(&mut game, announce_ability(root, 0));
    reject(&mut game, target(foreign));
    act(&mut game, target(land));
    pay_if_needed(&mut game);
    settle(&mut game);

    let animate = game.object_view(land);
    assert!(animate.is_creature() && animate.kinds & 2 != 0);
    assert!(animate.has_subtype("Elemental") && !animate.tapped);
    assert_eq!(stats(&game, land), (6, 5));
    assert!(
        game.keywords(land)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    assert!(game.keywords(crasher).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, trail), (2, 2));

    game.state.players[player.index()].mana = [0, 0, 0, 1, 1, 2];
    act(&mut game, announce_ability(trail, 0));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(stats(&game, trail), (6, 6));
    game.move_object(root, Zone::Graveyard);
    assert!(game.has_subtype(land, "Elemental"));
    assert_eq!(stats(&game, trail), (6, 6));
    game.move_object(crasher, Zone::Graveyard);
    assert!(!game.keywords(land).contains(Keywords::TRAMPLE));
}

#[test]
fn ironroot_warlord_counts_creatures_in_hand_and_on_the_board_then_creates_one_soldier() {
    let player = Player::P1;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Ironroot Warlord", Zone::Hand);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    put(&mut game, player, "Short Bow", Zone::Battlefield);
    assert_eq!(stats(&game, source), (1, 5));
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (2, 5));
    act(&mut game, announce_ability(source, 0));
    pay_if_needed(&mut game);
    settle(&mut game);
    let soldiers: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.is_token()
                && object.has_subtype("Soldier")
        })
        .collect();
    assert_eq!(soldiers.len(), 1);
    assert_eq!(
        (soldiers[0].power, soldiers[0].toughness, soldiers[0].colors),
        (1, 1, 1)
    );
    assert_eq!(stats(&game, source), (3, 5));
}

#[test]
fn omnath_counts_elementals_for_entry_damage_and_landfall_draws_at_eight() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let elemental = put(&mut game, player, "Healer of the Glade", Zone::Battlefield);
    let enemy = put(
        &mut game,
        opponent,
        "Healer of the Glade",
        Zone::Battlefield,
    );
    let non_elemental = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = put(&mut game, player, "Omnath, Locus of the Roil", Zone::Hand);
    cast(&mut game, source, None);
    let damage = Action::ChooseTarget {
        target: Target::Player(opponent),
    };
    advance(&mut game, |game| game.legal_actions().contains(&damage));
    act(&mut game, damage);
    resolve(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);

    for _ in 0..6 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    let land = put(&mut game, player, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    advance(&mut game, |game| {
        game.legal_actions().contains(&target(elemental))
    });
    reject(&mut game, target(enemy));
    reject(&mut game, target(non_elemental));
    act(&mut game, target(elemental));
    resolve(&mut game);
    assert_eq!(game.counter_count(elemental, CounterKind::PlusOne), 1);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);

    let eighth = put(&mut game, player, "Forest", Zone::Hand);
    game.move_object(eighth, Zone::Battlefield);
    game.prepare_triggers();
    advance(&mut game, |game| {
        game.legal_actions().contains(&target(elemental))
    });
    act(&mut game, target(elemental));
    resolve(&mut game);
    assert_eq!(game.counter_count(elemental, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn gargos_reduces_a_hydras_x_and_fights_when_an_opposing_spell_acquires_a_target() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let gargos = put(
        &mut game,
        player,
        "Gargos, Vicious Watcher",
        Zone::Battlefield,
    );
    let hydra = put(&mut game, player, "Voracious Hydra", Zone::Hand);
    let victim = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(gargos).contains(Keywords::VIGILANCE));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 0];
    act(&mut game, Action::AnnounceCast { card: hydra });
    act(&mut game, Action::ChooseX { value: 4 });
    let payment = [0, 0, 0, 0, 2, 0];
    act(&mut game, Action::PayCosts { payment });
    let double = Action::ChooseMode { mode: 0 };
    advance(&mut game, |game| game.legal_actions().contains(&double));
    let mut fight = game.clone();
    act(&mut fight, Action::ChooseMode { mode: 1 });
    act(&mut fight, target(victim));
    resolve(&mut fight);
    assert_eq!(fight.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(fight.counter_count(hydra, CounterKind::PlusOne), 4);

    act(&mut game, double);
    resolve(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 8);
    assert!(game.keywords(hydra).contains(Keywords::TRAMPLE));

    act(&mut game, Action::Pass);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(hydra)));
    advance(&mut game, |game| {
        game.legal_actions().contains(&target(victim))
    });
    reject(&mut game, target(hydra));
    act(&mut game, target(victim));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    resolve(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(game.object_view(hydra).damage, 2);
}

#[test]
fn leafkin_and_gift_of_paradise_mana_receive_only_the_printed_leyline_bonus() {
    let player = Player::P0;
    let mut game = scenario(player);
    let leafkin = put(&mut game, player, "Leafkin Druid", Zone::Battlefield);
    let leyline = put(&mut game, player, "Leyline of Abundance", Zone::Battlefield);
    let untap = |game: &mut Game| {
        game.state.objects[leafkin as usize].tapped = false;
        game.clear_step_mana(false, false);
        game.state.players[player.index()].mana = [0; 6];
    };
    for (additional, printed) in [(2, 1), (1, 2)] {
        for _ in 0..additional {
            put(&mut game, player, "Bear Cub", Zone::Battlefield);
        }
        untap(&mut game);
        choose(&mut game, |action| {
            matches!(action, Action::ActivateMana { card, production, .. }
                if *card == leafkin && (production[4] == printed || production[4] == printed + 1))
        });
        let expected = [0, 0, 0, 0, printed + 1, 0];
        assert_eq!(game.state.players[player.index()].mana, expected);
    }

    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let aura = put(&mut game, player, "Gift of Paradise", Zone::Hand);
    game.clear_step_mana(false, false);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 2];
    cast(&mut game, aura, Some(Target::Card(land)));
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(
        game.state.objects[aura as usize].attached_to,
        Some(game.object_ref(land))
    );
    game.clear_step_mana(false, false);
    game.state.players[player.index()].mana = [0; 6];
    let blue = [0, 2, 0, 0, 0, 0];
    let grant = game.object_ref(aura);
    choose(
        &mut game,
        |action| matches!(action, Action::TapGrantedMana { card, grantor, production } if *card == land && *grantor == grant && *production == blue),
    );
    assert_eq!(game.state.players[player.index()].mana, blue);

    game.clear_step_mana(false, false);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 2, 6];
    act(&mut game, announce_ability(leyline, 0));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(leafkin, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(land, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(leyline, CounterKind::PlusOne), 0);
}

#[test]
fn might_growth_cycle_and_overcome_sample_their_printed_counts_and_recipients() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let recipient = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let friend = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let might = put(&mut game, player, "Might of the Masses", Zone::Hand);
    cast(&mut game, might, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(stats(&game, recipient), (4, 4));

    for _ in 0..2 {
        put(&mut game, player, "Growth Cycle", Zone::Graveyard);
    }
    put(&mut game, opponent, "Growth Cycle", Zone::Graveyard);
    let growth = put(&mut game, player, "Growth Cycle", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(recipient)));
    settle(&mut game);
    assert_eq!(stats(&game, recipient), (11, 11));

    for (name, bonus) in [("Overcome", 2), ("Overrun", 3)] {
        let mut game = game.clone();
        let boost = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, boost, None);
        settle(&mut game);
        let entrant = put(&mut game, player, "Bear Cub", Zone::Hand);
        cast(&mut game, entrant, None);
        settle(&mut game);
        assert_eq!(stats(&game, recipient), (11 + bonus, 11 + bonus));
        assert_eq!(stats(&game, friend), (2 + bonus, 2 + bonus));
        for boosted in [recipient, friend] {
            assert!(game.keywords(boosted).contains(Keywords::TRAMPLE));
        }
        for excluded in [enemy, entrant] {
            assert_eq!(stats(&game, excluded), (2, 2));
            assert!(!game.keywords(excluded).contains(Keywords::TRAMPLE));
        }
    }
}

#[test]
fn nightpack_ambusher_boosts_other_wolves_and_checks_its_controllers_spell_history() {
    let player = Player::P1;
    let mut game = scenario(player);
    let ambusher = put(&mut game, player, "Nightpack Ambusher", Zone::Hand);
    let lonely = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let pup = put(&mut game, player, "Ferocious Pup", Zone::Hand);
    cast(&mut game, pup, None);
    settle(&mut game);
    cast(&mut game, ambusher, None);
    settle(&mut game);
    let wolves = |game: &Game| {
        game.observe(player)
            .objects
            .into_iter()
            .filter(|object| {
                object.zone == Zone::Battlefield
                    && object.controller == player
                    && object.is_token()
                    && object.has_subtype("Wolf")
            })
            .collect::<Vec<_>>()
    };
    let existing = wolves(&game);
    assert_eq!(existing.len(), 1);
    assert_eq!((existing[0].power, existing[0].toughness), (3, 3));
    assert_eq!(stats(&game, ambusher), (4, 4));
    assert_eq!(stats(&game, lonely), (2, 2));

    game.state.step = Step::Main2;
    let mut with_casts = game.clone();
    pass_pair(&mut with_casts);
    assert_eq!(with_casts.state.step, Step::End);
    assert_eq!(wolves(&with_casts).len(), 1);
    assert!(with_casts.state.stack.is_empty());

    game.state.players[player.index()].spells_cast_this_turn = 0;
    pass_pair(&mut game);
    settle(&mut game);
    assert_eq!(wolves(&game).len(), 2);
    assert!(
        wolves(&game)
            .iter()
            .all(|wolf| (wolf.power, wolf.toughness) == (3, 3))
    );
}

#[test]
fn ogre_requires_actual_damage_and_silverback_draws_when_destroyed() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let ogre = put(&mut game, player, "Ogre Siegebreaker", Zone::Battlefield);
    let shaman = put(&mut game, opponent, "Silverback Shaman", Zone::Battlefield);
    let other = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.add_counter(other, CounterKind::PlusOne, 1);
    reject(&mut game, announce_ability(ogre, 0));
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(shaman)));
    settle(&mut game);
    assert!(game.keywords(shaman).contains(Keywords::TRAMPLE));
    assert_eq!(game.object_view(shaman).damage, 2);
    act(&mut game, announce_ability(ogre, 0));
    reject(&mut game, target(other));
    act(&mut game, target(shaman));
    pay_if_needed(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(shaman).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(opponent), 1);
}

fn attack(game: &mut Game, card: CardId) {
    game.begin_step(Step::BeginCombat);
    pass_pair(game);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
}

#[test]
fn tracker_looks_at_four_and_shared_summons_searches_for_different_names() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cards = replace_library(
        &mut game,
        player,
        &["Opt", "Bear Cub", "Bear Cub", "Forest", "Hill Giant"],
    );
    let [instant, first, duplicate, land, giant] = <[CardId; 5]>::try_from(cards).unwrap();
    let tracker = put(&mut game, player, "Brightwood Tracker", Zone::Battlefield);
    act(&mut game, announce_ability(tracker, 0));
    pay_if_needed(&mut game);
    assert!(game.object_view(tracker).tapped);
    advance(&mut game, |game| {
        game.observe(player).library_selection.is_some()
    });
    let look = game.observe(player).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 4);
    assert!(look.reveal && !look.public);
    for excluded in [instant, land, giant] {
        reject(&mut game, Action::SelectLibrary { card: excluded });
    }
    act(&mut game, Action::SelectLibrary { card: first });
    act(&mut game, Action::FinishLibrarySelection);
    resolve(&mut game);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(first))
    );
    assert_eq!(game.top_library_card(player), Some(giant));

    let another = put(&mut game, player, "Bear Cub", Zone::Library);
    let summons = put(&mut game, player, "Shared Summons", Zone::Hand);
    cast(&mut game, summons, None);
    advance(&mut game, |game| {
        game.observe(player).search_choice.is_some()
    });
    act(&mut game, Action::ChooseSearch { card: duplicate });
    reject(&mut game, Action::ChooseSearch { card: another });
    act(&mut game, Action::ChooseSearch { card: giant });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    let seen = game.observe(player.other()).known_hand;
    for picked in [first, duplicate, giant] {
        assert_eq!(game.object_view(picked).zone, Zone::Hand);
        assert!(seen.contains(&game.object_ref(picked)));
    }
    assert_eq!(game.object_view(another).zone, Zone::Library);
}

#[test]
fn reclaimer_sacrifices_a_land_and_counts_it_toward_its_live_bonus() {
    let player = Player::P1;
    let mut game = scenario(player);
    let cards = replace_library(&mut game, player, &["Bear Cub", "Mountain", "Opt"]);
    let target_land = cards[1];
    let source = put(&mut game, player, "Elvish Reclaimer", Zone::Battlefield);
    let payment = put(&mut game, player, "Forest", Zone::Battlefield);
    let nonland = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for _ in 0..2 {
        put(&mut game, player, "Forest", Zone::Graveyard);
    }
    assert_eq!(stats(&game, source), (1, 2));
    act(&mut game, announce_ability(source, 0));
    let rejected = Action::ChooseAdditionalCost {
        object: game.object_ref(nonland),
    };
    reject(&mut game, rejected);
    let sacrifice = Action::ChooseAdditionalCost {
        object: game.object_ref(payment),
    };
    act(&mut game, sacrifice);
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(payment).zone, Zone::Graveyard);
    assert!(game.object_view(source).tapped);
    assert_eq!(stats(&game, source), (3, 4));

    advance(&mut game, |game| {
        game.observe(player).search_choice.is_some()
    });
    reject(&mut game, Action::ChooseSearch { card: cards[0] });
    act(&mut game, Action::ChooseSearch { card: target_land });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(target_land).zone, Zone::Battlefield);
    assert!(game.object_view(target_land).tapped);
    game.move_object(payment, Zone::Exile);
    assert_eq!(stats(&game, source), (1, 2));
}

#[test]
fn cavalier_puts_one_revealed_land_into_play_and_exiles_itself_to_recover_a_card() {
    let player = Player::P0;
    let mut game = scenario(player);
    let cards = replace_library(
        &mut game,
        player,
        &["Opt", "Forest", "Bear Cub", "Island", "Shock", "Mountain"],
    );
    let [spell, land, creature, other_land, shock, next] = <[CardId; 6]>::try_from(cards).unwrap();
    let cavalier = put(&mut game, player, "Cavalier of Thorns", Zone::Hand);
    cast(&mut game, cavalier, None);
    advance(&mut game, |game| {
        game.observe(player).library_selection.is_some()
    });
    let look = game.observe(player).library_selection.unwrap();
    assert_eq!(look.remaining.len(), 5);
    assert!(look.public);
    reject(&mut game, Action::SelectLibrary { card: creature });
    act(&mut game, Action::SelectLibrary { card: land });
    act(&mut game, Action::FinishLibrarySelection);
    resolve(&mut game);
    assert!(game.keywords(cavalier).contains(Keywords::REACH));
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert!(!game.object_view(land).tapped);
    for remainder in [spell, creature, other_land, shock] {
        assert_eq!(game.object_view(remainder).zone, Zone::Graveyard);
    }
    assert_eq!(game.top_library_card(player), Some(next));

    game.move_object(cavalier, Zone::Graveyard);
    game.prepare_triggers();
    advance(&mut game, |game| {
        game.legal_actions().contains(&target(creature))
    });
    reject(&mut game, target(cavalier));
    act(&mut game, target(creature));
    let accept = Action::ChooseOptional { accept: true };
    advance(&mut game, |game| game.legal_actions().contains(&accept));
    act(&mut game, accept);
    resolve(&mut game);
    assert_eq!(game.object_view(cavalier).zone, Zone::Exile);
    assert_eq!(game.top_library_card(player), Some(creature));
}

#[test]
fn shifting_ceratops_resists_counterspells_and_can_choose_each_temporary_keyword() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Shifting Ceratops", Zone::Hand);
    let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
    cast(&mut game, source, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(source)));
    settle(&mut game);
    let base = Keywords::protection_from_color(ChoiceColor::Blue);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert_eq!(game.keywords(source), base);
    for (mode, keyword) in [
        (0, Keywords::REACH),
        (1, Keywords::TRAMPLE),
        (2, Keywords::HASTE),
    ] {
        let mut branch = game.clone();
        act(&mut branch, announce_ability(source, 0));
        pay_if_needed(&mut branch);
        let choice = Action::ChooseKeyword { index: mode };
        advance(&mut branch, |game| game.legal_actions().contains(&choice));
        act(&mut branch, choice);
        settle(&mut branch);
        assert_eq!(branch.keywords(source), base.union(keyword));
    }
}

#[test]
fn loaming_shaman_shuffles_only_matching_owners_chosen_graveyard_cards() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Loaming Shaman", Zone::Hand);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);
    let chosen = put(&mut game, other, "Opt", Zone::Graveyard);
    let left = put(&mut game, other, "Forest", Zone::Graveyard);
    cast(&mut game, source, None);
    let select_player = Action::ChooseTarget {
        target: Target::Player(other),
    };
    advance(&mut game, |game| {
        game.legal_actions().contains(&select_player)
    });
    act(&mut game, select_player);
    reject(&mut game, target(own));
    act(&mut game, target(chosen));
    act(&mut game, Action::FinishTargets);
    resolve(&mut game);
    assert_eq!(game.object_view(chosen).zone, Zone::Library);
    assert!(game.state.players[other.index()].library.contains(&chosen));
    for unchosen in [own, left] {
        assert_eq!(game.object_view(unchosen).zone, Zone::Graveyard);
    }
}

#[test]
fn season_of_growth_scries_on_entry_and_draws_before_a_spell_targets_its_creature() {
    let player = Player::P1;
    let mut game = scenario(player);
    let cards = replace_library(&mut game, player, &["Forest", "Shock", "Opt"]);
    let enchantment = put(&mut game, player, "Season of Growth", Zone::Hand);
    cast(&mut game, enchantment, None);
    settle(&mut game);
    let creature = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, creature, None);
    let bottom = Action::ArrangeLibrary {
        card: cards[0],
        destination: LibraryDestination::Bottom,
    };
    advance(&mut game, |game| game.legal_actions().contains(&bottom));
    act(&mut game, bottom);
    settle(&mut game);
    assert_eq!(game.top_library_card(player), Some(cards[1]));

    let spell = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    advance(&mut game, |game| {
        game.object_view(cards[1]).zone == Zone::Hand
    });
    assert_eq!(game.object_view(spell).zone, Zone::Stack);
    assert_eq!(stats(&game, creature), (2, 2));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (5, 5));
    assert_eq!(game.top_library_card(player), Some(cards[2]));
}

#[test]
fn overgrowth_elemental_counts_another_elementals_death_for_its_counter() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elemental = put(&mut game, player, "Leafkin Druid", Zone::Battlefield);
    let non_elemental = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let source = put(&mut game, player, "Overgrowth Elemental", Zone::Hand);
    cast(&mut game, source, None);
    advance(&mut game, |game| {
        game.legal_actions().contains(&target(elemental))
    });
    reject(&mut game, target(source));
    reject(&mut game, target(non_elemental));
    act(&mut game, target(elemental));
    resolve(&mut game);
    assert_eq!(game.counter_count(elemental, CounterKind::PlusOne), 1);

    for (index, dead) in [non_elemental, elemental].into_iter().enumerate() {
        game.move_object(dead, Zone::Graveyard);
        game.prepare_triggers();
        resolve(&mut game);
        assert_eq!(game.state.players[player.index()].life, 21 + index as i128);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            index as u64
        );
    }
}

#[test]
fn kykar_creates_a_spirit_before_a_noncreature_spell_resolves_and_pays_red_for_a_spirit() {
    let player = Player::P0;
    let mut game = scenario(player);
    let kykar = put(&mut game, player, "Kykar, Wind's Fury", Zone::Hand);
    cast(&mut game, kykar, None);
    settle(&mut game);
    assert!(game.keywords(kykar).contains(Keywords::FLYING));
    let bear = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, bear, None);
    settle(&mut game);
    assert!(
        !game
            .observe(player)
            .objects
            .iter()
            .any(|object| object.is_token() && object.has_subtype("Spirit"))
    );

    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(bear)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(growth).zone, Zone::Stack);
    let spirits: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.is_token()
                && object.has_subtype("Spirit")
        })
        .collect();
    assert_eq!(spirits.len(), 1);
    let spirit = &spirits[0];
    assert_eq!((spirit.power, spirit.toughness, spirit.colors), (1, 1, 1));
    assert!(spirit.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, bear), (2, 2));

    let nontoken = put(&mut game, player, "Spectral Sailor", Zone::Battlefield);
    let before = game.state.players[player.index()].mana[3];
    let production = [0, 0, 0, 1, 0, 0];
    act(
        &mut game,
        Action::AnnounceMana {
            card: kykar,
            ability: 0,
            counter_payment: Counters::default(),
            production,
        },
    );
    let object = game.object_ref(nontoken);
    choose(&mut game, |action| {
        matches!(
            action,
            Action::ChooseAdditionalCost { object: chosen } | Action::Sacrifice { object: chosen }
                if *chosen == object
        )
    });
    if game
        .legal_actions()
        .contains(&Action::ChooseMana { production })
    {
        act(&mut game, Action::ChooseMana { production });
    }
    pay_if_needed(&mut game);
    assert_eq!(game.state.players[player.index()].mana[3], before + 1);
    assert_eq!(game.object_view(nontoken).zone, Zone::Graveyard);
    assert!(game.on_battlefield(spirit.id));
    assert_eq!(game.object_view(growth).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(stats(&game, bear), (5, 5));
}

#[test]
fn prized_unicorn_requires_all_available_blockers_and_netcaster_punishes_a_flyer() {
    let player = Player::P0;
    let opponent = player.other();
    let mut lure = scenario(player);
    let unicorn = put(&mut lure, player, "Prized Unicorn", Zone::Battlefield);
    let a = put(&mut lure, opponent, "Bear Cub", Zone::Battlefield);
    let b = put(&mut lure, opponent, "Hill Giant", Zone::Battlefield);
    let tapped = put(&mut lure, opponent, "Grizzly Bears", Zone::Battlefield);
    lure.state.objects[tapped as usize].tapped = true;
    attack(&mut lure, unicorn);
    pass_pair(&mut lure);
    for blocker in [a, b] {
        reject(&mut lure, Action::FinishBlockers);
        act(
            &mut lure,
            Action::Block {
                blocker,
                attacker: unicorn,
            },
        );
    }
    reject(
        &mut lure,
        Action::Block {
            blocker: tapped,
            attacker: unicorn,
        },
    );
    act(&mut lure, Action::FinishBlockers);
    assert_eq!(lure.observe(player).blocks.len(), 2);

    let mut spider_game = scenario(opponent);
    let spider = put(
        &mut spider_game,
        player,
        "Netcaster Spider",
        Zone::Battlefield,
    );
    let flyer = put(
        &mut spider_game,
        opponent,
        "Concordia Pegasus",
        Zone::Battlefield,
    );
    attack(&mut spider_game, flyer);
    pass_pair(&mut spider_game);
    act(
        &mut spider_game,
        Action::Block {
            blocker: spider,
            attacker: flyer,
        },
    );
    act(&mut spider_game, Action::FinishBlockers);
    settle(&mut spider_game);
    assert_eq!(stats(&spider_game, spider), (4, 3));
}

#[test]
fn skyknight_vanguard_creates_a_tapped_attacking_soldier_before_blockers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Skyknight Vanguard", Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::FLYING));
    attack(&mut game, source);
    resolve(&mut game);
    let view = game.observe(player);
    let soldiers: Vec<_> = view
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.is_token()
                && object.has_subtype("Soldier")
        })
        .collect();
    assert_eq!(soldiers.len(), 1);
    let soldier = soldiers[0];
    assert_eq!(
        (soldier.power, soldier.toughness, soldier.colors),
        (1, 1, 1)
    );
    assert!(soldier.tapped);
    assert!(view.attackers.contains(&soldier.id));
}

#[test]
fn tomebound_lich_draws_then_discards_on_entry_and_on_player_combat_damage() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let cards = replace_library(&mut game, player, &["Opt", "Shock"]);
    let discarded = put(&mut game, player, "Forest", Zone::Hand);
    let source = put(&mut game, player, "Tomebound Lich", Zone::Hand);
    cast(&mut game, source, None);
    let discard = Action::Discard { card: discarded };
    advance(&mut game, |game| game.legal_actions().contains(&discard));
    act(&mut game, discard);
    settle(&mut game);
    assert!(
        game.keywords(source)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );
    assert_eq!(game.object_view(cards[0]).zone, Zone::Hand);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);

    game.state.objects[source as usize].summoning_sick = false;
    attack(&mut game, source);
    pass_pair(&mut game);
    act(&mut game, Action::FinishBlockers);
    let discard = Action::Discard { card: cards[0] };
    advance(&mut game, |game| game.legal_actions().contains(&discard));
    act(&mut game, discard);
    settle(&mut game);
    assert_eq!(game.object_view(cards[0]).zone, Zone::Graveyard);
    assert_eq!(game.object_view(cards[1]).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 21);
    assert_eq!(game.state.players[opponent.index()].life, 19);
}

#[test]
fn cavalier_cannot_choose_a_revealed_creature_land_prohibited_by_grafdiggers_cage() {
    let player = Player::P0;
    for ordinary_land in [false, true] {
        let mut game = scenario(player);
        let fourth = if ordinary_land {
            "Island"
        } else {
            "Giant Growth"
        };
        let cards = replace_library(
            &mut game,
            player,
            &["Opt", "Forest", "Bear Cub", fourth, "Shock", "Mountain"],
        );
        let [first, creature_land, creature, alternative, fifth, next] =
            <[CardId; 6]>::try_from(cards).unwrap();
        // Dryad Arbor is a creature land in the library. Give this test card
        // those same two card types before the reveal.
        game.set_copy_recipe(
            game.object_ref(creature_land),
            CopyRecipe::new(Card::Forest).with_exceptions(CopyExceptions {
                add_card_types: 1,
                ..CopyExceptions::NONE
            }),
        );
        assert_eq!(game.current_kinds(creature_land) & 3, 3);
        put(
            &mut game,
            player.other(),
            "Grafdigger's Cage",
            Zone::Battlefield,
        );
        let cavalier = put(&mut game, player, "Cavalier of Thorns", Zone::Hand);
        cast(&mut game, cavalier, None);
        if ordinary_land {
            advance(&mut game, |game| {
                game.observe(player).library_selection.is_some()
            });
            let look = game.observe(player).library_selection.unwrap();
            assert!(look.public);
            assert_eq!(look.remaining.len(), 5);
            reject(
                &mut game,
                Action::SelectLibrary {
                    card: creature_land,
                },
            );
            act(&mut game, Action::SelectLibrary { card: alternative });
            act(&mut game, Action::FinishLibrarySelection);
        }
        resolve(&mut game);
        for card in [first, creature_land, creature, fifth] {
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(
            game.object_view(alternative).zone,
            if ordinary_land {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
        assert_eq!(game.top_library_card(player), Some(next));
    }
}
