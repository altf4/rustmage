//! Played battlefield, targeting, and mana interactions on Ixalan.
use super::*;

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    settle(game);
}

fn declare_attack(game: &mut Game, cards: &[CardId]) {
    for &card in cards {
        game.state.objects[card as usize].summoning_sick = false;
    }
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_to(game, Step::Attackers);
    for &card in cards {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn brontodon_uses_toughness_for_combat_and_sky_terror_needs_two_legal_blockers() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let brontodon = cast_named(&mut game, player, "Belligerent Brontodon", None);
    settle(&mut game);
    let sky = cast_named(&mut game, player, "Sky Terror", None);
    settle(&mut game);
    let reach_one = put(&mut game, opponent, "Atzocan Archer", Zone::Battlefield);
    let reach_two = put(&mut game, opponent, "Grazing Whiptail", Zone::Battlefield);
    let ground = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    declare_attack(&mut game, &[brontodon, sky]);
    advance_to(&mut game, Step::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: ground,
            attacker: sky,
        },
    );

    let mut blocked = game.clone();
    act(
        &mut blocked,
        Action::Block {
            blocker: reach_one,
            attacker: sky,
        },
    );
    reject(&mut blocked, Action::FinishBlockers);
    act(
        &mut blocked,
        Action::Block {
            blocker: reach_two,
            attacker: sky,
        },
    );
    act(&mut blocked, Action::FinishBlockers);
    advance_to(&mut blocked, Step::Main2);
    assert_eq!(blocked.state.players[opponent.index()].life, 14);
    assert_eq!(blocked.object_view(sky).zone, Zone::Graveyard);

    act(&mut game, Action::FinishBlockers);
    advance_to(&mut game, Step::Main2);
    assert_eq!(game.state.players[opponent.index()].life, 12);
    assert_eq!(stats(&game, brontodon), (4, 6));
}

#[test]
fn plunderers_create_and_count_only_live_controlled_artifacts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = cast_named(&mut game, player, "Deadeye Plunderers", None);
    settle(&mut game);
    put(
        &mut game,
        player.other(),
        "Prophetic Prism",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, source), (3, 3));
    activate(&mut game, source);
    let token = game
        .observe(player)
        .objects
        .into_iter()
        .find(|row| row.is_token() && row.has_subtype("Treasure"))
        .unwrap();
    assert_eq!(token.controller, player);
    assert_eq!(stats(&game, source), (4, 4));
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == token.id && production[0] == 1),
    );
    assert_eq!(game.object_view(token.id).zone, Zone::Outside);
    assert_eq!(stats(&game, source), (3, 3));
}

#[test]
fn drover_and_speaker_read_live_subtypes_and_drover_taps_for_colored_mana() {
    let player = Player::P0;
    let mut game = scenario(player);
    let drover = cast_named(&mut game, player, "Drover of the Mighty", None);
    settle(&mut game);
    let speaker = cast_named(&mut game, player, "Kumena's Speaker", None);
    settle(&mut game);
    put(&mut game, player.other(), "Island", Zone::Battlefield);
    put(&mut game, player.other(), "Firdoch Core", Zone::Battlefield);
    assert_eq!(stats(&game, drover), (1, 1));
    assert_eq!(stats(&game, speaker), (1, 1));
    put(&mut game, player, "Island", Zone::Battlefield);
    assert_eq!(stats(&game, speaker), (2, 2));
    assert_eq!(stats(&game, drover), (1, 1));
    let kindred = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    assert!(!game.is_creature(kindred));
    assert_eq!(stats(&game, drover), (3, 3));
    assert_eq!(stats(&game, speaker), (2, 2));
    reject(
        &mut game,
        Action::ActivateMana {
            card: drover,
            ability: 0,
            counter_payment: Counters::default(),
            payment: [0; 6],
            production: [1, 0, 0, 0, 0, 0],
        },
    );
    game.state.objects[drover as usize].summoning_sick = false;
    let before = game.state.players[player.index()].mana[2];
    choose(
        &mut game,
        |action| matches!(action, Action::ActivateMana { card, production, .. } if *card == drover && production[2] == 1),
    );
    assert_eq!(game.state.players[player.index()].mana[2], before + 1);
    let disperse = put(&mut game, player, "Disperse", Zone::Hand);
    cast(&mut game, disperse, Some(Target::Card(kindred)));
    settle(&mut game);
    assert_eq!(stats(&game, drover), (1, 1));
    assert_eq!(stats(&game, speaker), (2, 2));
}

#[test]
fn emergent_growth_pumps_and_requires_an_able_blocker_for_its_recipient() {
    let player = Player::P0;
    let mut game = scenario(player);
    let attacker = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast_named(
        &mut game,
        player,
        "Emergent Growth",
        Some(Target::Card(attacker)),
    );
    settle(&mut game);
    assert_eq!(stats(&game, attacker), (7, 7));
    declare_attack(&mut game, &[attacker]);
    advance_to(&mut game, Step::Blockers);
    reject(&mut game, Action::FinishBlockers);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    advance_to(&mut game, Step::Main2);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn marauding_looter_uses_actual_raid_and_draws_before_its_optional_discard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = cast_named(&mut game, player, "Marauding Looter", None);
    settle(&mut game);
    let drawn = put(&mut game, player, "Forest", Zone::Library);

    let mut no_attack = game.clone();
    declare_attack(&mut no_attack, &[]);
    advance_to(&mut no_attack, Step::End);
    assert!(no_attack.state.stack.is_empty());
    assert_eq!(no_attack.object_view(drawn).zone, Zone::Library);

    declare_attack(&mut game, &[source]);
    advance_to(&mut game, Step::End);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(drawn).zone, Zone::Library);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    act(&mut game, Action::Discard { card: drawn });
    settle(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Graveyard);
}

#[test]
fn old_growth_dryads_offers_the_opponent_a_private_optional_basic_search() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let land = put(&mut game, opponent, "Island", Zone::Library);
    let own_land = put(&mut game, player, "Forest", Zone::Library);
    let dryads = cast_named(&mut game, player, "Old-Growth Dryads", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(stats(&game, dryads), (3, 3));
    assert_eq!(game.actor(), Some(opponent));
    let mut decline = game.clone();
    let deck = decline.state.players[opponent.index()].library.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.players[opponent.index()].library, deck);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(player).search_choice.is_none());
    assert!(game.observe(opponent).search_choice.is_some());
    reject(&mut game, Action::ChooseSearch { card: own_land });
    act(&mut game, Action::ChooseSearch { card: land });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(&mut game, Action::FinishSearch);
    }
    settle(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    assert_eq!(game.object_view(land).controller, opponent);
    assert!(game.object_view(land).tapped);
}

#[test]
fn swordtooth_deals_one_to_each_other_creature_and_triggers_real_enrage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let ripjaw = put(&mut game, player, "Ripjaw Raptor", Zone::Battlefield);
    let daggertooth = put(
        &mut game,
        opponent,
        "Ravenous Daggertooth",
        Zone::Battlefield,
    );
    let artifact = put(&mut game, opponent, "Prophetic Prism", Zone::Battlefield);
    let source = cast_named(&mut game, player, "Raging Swordtooth", None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    for _ in 0..8 {
        if game.state.stack.is_empty() && game.state.pending == Pending::Priority {
            break;
        }
        choose(&mut game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    assert_eq!(game.object_view(ripjaw).damage, 1);
    assert_eq!(game.object_view(daggertooth).damage, 1);
    assert_eq!(game.object_view(source).damage, 0);
    assert_eq!(game.object_view(artifact).damage, 0);
    assert!(game.keywords(source).contains(Keywords::TRAMPLE));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[opponent.index()].life, 22);
}

#[test]
fn regisaur_and_spineback_buff_their_other_dinosaurs_including_new_tokens() {
    let player = Player::P0;
    let mut game = scenario(player);
    let regisaur = cast_named(&mut game, player, "Regisaur Alpha", None);
    settle(&mut game);
    let rival = put(
        &mut game,
        player.other(),
        "Grazing Whiptail",
        Zone::Battlefield,
    );
    let spineback = cast_named(&mut game, player, "Thundering Spineback", None);
    settle(&mut game);
    activate(&mut game, spineback);
    assert!(!game.keywords(regisaur).contains(Keywords::HASTE));
    assert_eq!(stats(&game, regisaur), (5, 5));
    assert_eq!(stats(&game, spineback), (5, 5));
    assert!(game.keywords(spineback).contains(Keywords::HASTE));
    assert!(!game.keywords(rival).contains(Keywords::HASTE));
    assert_eq!(stats(&game, rival), (3, 4));
    let tokens: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|row| row.is_token() && row.has_subtype("Dinosaur"))
        .collect();
    assert_eq!(tokens.len(), 2);
    assert!(tokens.iter().all(|row| {
        row.controller == player
            && row.power == 4
            && row.toughness == 4
            && row
                .keywords
                .contains(Keywords::TRAMPLE.union(Keywords::HASTE))
    }));
}

#[test]
fn slice_in_twain_draws_after_a_legal_target_even_when_destruction_is_prevented() {
    let player = Player::P0;
    let mut start = scenario(player);
    let durable = put(
        &mut start,
        player.other(),
        "Darksteel Citadel",
        Zone::Battlefield,
    );
    let enchantment = put(
        &mut start,
        player.other(),
        "Glorious Anthem",
        Zone::Battlefield,
    );
    let spell = put(&mut start, player, "Slice in Twain", Zone::Hand);
    for (victim, destination) in [(durable, Zone::Battlefield), (enchantment, Zone::Graveyard)] {
        let mut game = start.clone();
        cast(&mut game, spell, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.object_view(victim).zone, destination);
        assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    }
    cast(&mut start, spell, Some(Target::Card(enchantment)));
    cast_named(
        &mut start,
        player,
        "Disperse",
        Some(Target::Card(enchantment)),
    );
    settle(&mut start);
    assert_eq!(start.object_view(enchantment).zone, Zone::Hand);
    assert_eq!(start.state.players[player.index()].cards_drawn_this_turn, 0);
}

#[test]
fn vineshaper_targets_two_distinct_merfolk_permanents_including_itself() {
    let player = Player::P0;
    let mut game = scenario(player);
    let kindred = put(&mut game, player, "Firdoch Core", Zone::Battlefield);
    let rival = put(
        &mut game,
        player.other(),
        "Jungle Delver",
        Zone::Battlefield,
    );
    let mystic = cast_named(&mut game, player, "Vineshaper Mystic", None);
    pass_pair(&mut game);
    let choice = |card| Action::ChooseTarget {
        target: Target::Card(card),
    };
    reject(&mut game, choice(rival));
    let mut no_targets = game.clone();
    act(&mut no_targets, Action::FinishTargets);
    settle(&mut no_targets);
    assert_eq!(no_targets.counter_count(mystic, CounterKind::PlusOne), 0);
    act(&mut game, choice(mystic));
    reject(&mut game, choice(mystic));
    target(&mut game, Target::Card(kindred));
    settle(&mut game);
    assert_eq!(stats(&game, mystic), (2, 4));
    assert_eq!(game.counter_count(kindred, CounterKind::PlusOne), 1);
}
