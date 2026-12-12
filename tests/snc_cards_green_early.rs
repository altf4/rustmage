//! Actual card scenarios for Streets of New Capenna collector numbers 131–147.
use crate::support::*;
use rustmage_core::cards::*;
use rustmage_core::engine::*;

fn advance(game: &mut Game, ready: impl Fn(&Action) -> bool) {
    for _ in 0..24 {
        game.prepare_triggers();
        if game.legal_actions().iter().any(&ready) {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("missing action in {:?}", game.state.pending);
}

fn finish(game: &mut Game) {
    for _ in 0..28 {
        game.prepare_triggers();
        if game.state.pending == Pending::Priority
            && game.state.pending_triggers.is_empty()
            && game.state.stack.is_empty()
            && game.state.resolving.is_none()
        {
            return;
        }
        choose(game, |action| {
            matches!(action, Action::Pass | Action::PutTrigger { .. })
        });
    }
    panic!("resolution exceeded its action budget");
}

fn activate(card: CardId, ability: u16) -> Action {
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

fn pay_if_needed(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn choose_target(game: &mut Game, card: CardId) {
    let action = target(card);
    advance(game, |candidate| *candidate == action);
    act(game, action);
}

fn start_combat(game: &mut Game, attacker: CardId) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
}

fn token_count(game: &Game, player: Player, subtype: &str) -> usize {
    game.observe(player)
        .objects
        .iter()
        .filter(|object| {
            object.zone == Zone::Battlefield
                && object.controller == player
                && object.is_token()
                && game.has_subtype(object.id, subtype)
        })
        .count()
}

#[test]
fn alliance_observers_react_to_the_briefcase_citizen_with_distinct_effects() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let socialite = put(&mut game, player, "Attended Socialite", Zone::Battlefield);
    let entourage = put(&mut game, player, "Elegant Entourage", Zone::Battlefield);
    put(&mut game, player, "Witty Roastmaster", Zone::Battlefield);
    let case = put(&mut game, player, "Courier's Briefcase", Zone::Hand);
    let rival = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    cast(&mut game, case, None);
    advance(&mut game, |action| *action == target(rival));
    reject(&mut game, target(entourage));
    act(&mut game, target(rival));
    finish(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 19);
    assert_eq!(stats(&game, socialite), (3, 2));
    assert_eq!(stats(&game, rival), (3, 3));
    assert!(game.keywords(rival).contains(Keywords::TRAMPLE));
    assert_eq!(token_count(&game, player, "Citizen"), 1);

    let mut mana = game.clone();
    let blue = [0, 1, 0, 0, 0, 0];
    mana.clear_step_mana(false, false);
    act(
        &mut mana,
        Action::ActivateMana {
            card: case,
            ability: 0,
            production: blue,
            payment: [0; 6],
            counter_payment: Counters::default(),
        },
    );
    assert_eq!(mana.state.players[player.index()].mana, blue);
    assert_eq!(mana.object_view(case).zone, Zone::Graveyard);

    game.clear_step_mana(false, false);
    game.state.players[player.index()].mana = [1, 1, 1, 1, 1, 0];
    act(&mut game, activate(case, 1));
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(case).zone, Zone::Graveyard);
    finish(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    game.finish_cleanup();
    assert_eq!(stats(&game, socialite), (2, 1));
    assert!(!game.keywords(rival).contains(Keywords::TRAMPLE));
}

#[test]
fn stash_only_grants_controlled_lands_nonmana_abilities_that_survive_the_grantor() {
    let player = Player::P1;
    let mut game = scenario(player);
    let stash = put(&mut game, player, "Bootleggers' Stash", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let second = put(&mut game, player, "Plains", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Mountain", Zone::Battlefield);
    cast(&mut game, stash, None);
    finish(&mut game);
    let grantor = game.object_ref(stash);
    let granted = |game: &Game, card| Action::AnnounceLandGrant {
        source: game.object_ref(card),
        grantor,
        ability: 0,
    };
    for invalid in [enemy, stash] {
        let action = granted(&game, invalid);
        reject(&mut game, action);
    }
    let activate_land = granted(&game, land);
    act(&mut game, activate_land);
    pay_if_needed(&mut game);
    assert!(game.object_view(land).tapped);
    assert!(!game.object_view(stash).tapped);
    assert_eq!(
        game.state.stack.last().unwrap().source.unwrap().object,
        game.object_ref(land)
    );
    assert_eq!(token_count(&game, player, "Treasure"), 0);
    game.move_object(stash, Zone::Graveyard);
    finish(&mut game);
    assert_eq!(token_count(&game, player, "Treasure"), 1);
    let stale = granted(&game, second);
    reject(&mut game, stale);
}

#[test]
fn beatdown_discounts_black_targets_uses_live_power_and_exiles_the_exact_recipient() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let beatdown = put(&mut game, player, "Bouncer's Beatdown", Zone::Hand);
    let black = put(&mut game, opponent, "Sanguine Spy", Zone::Battlefield);
    let not_black = put(&mut game, opponent, "Wrecking Crew", Zone::Battlefield);
    let strongest = put(&mut game, player, "Wrecking Crew", Zone::Battlefield);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 0];
    act(&mut game, Action::AnnounceCast { card: beatdown });
    reject(&mut game, target(not_black));
    act(&mut game, target(black));
    pay_if_needed(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);

    let mut lethal = game.clone();
    finish(&mut lethal);
    assert_eq!(lethal.object_view(black).zone, Zone::Exile);

    game.move_object(strongest, Zone::Graveyard);
    finish(&mut game);
    assert_eq!(game.object_view(black).damage, 2);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, shock, Some(Target::Card(black)));
    finish(&mut game);
    assert_eq!(game.object_view(black).zone, Zone::Exile);
}

#[test]
fn evolving_door_uses_live_sacrifice_colors_and_offers_the_found_spell_at_normal_cost() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Evolving Door", Zone::Battlefield);
    let payment = put(&mut game, player, "Attended Socialite", Zone::Battlefield);
    let mask = put(&mut game, player, "Witness Protection", Zone::Hand);
    let two = put(
        &mut game,
        player,
        "Balmor, Battlemage Captain",
        Zone::Library,
    );
    let three = put(&mut game, player, "Raffine, Scheming Seer", Zone::Library);
    let spell = put(&mut game, player, "Antagonize", Zone::Library);
    cast(&mut game, mask, Some(Target::Card(payment)));
    finish(&mut game);
    game.state.step = Step::Upkeep;
    reject(&mut game, activate(source, 0));
    game.state.step = Step::Main1;
    act(&mut game, activate(source, 0));
    let object = game.object_ref(payment);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay_if_needed(&mut game);
    assert_eq!(game.object_view(payment).zone, Zone::Graveyard);
    assert!(game.object_view(source).tapped);
    let search = Action::ChooseSearch { card: three };
    advance(&mut game, |action| *action == search);
    for illegal in [two, spell] {
        reject(&mut game, Action::ChooseSearch { card: illegal });
    }
    act(&mut game, search);
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(three).zone, Zone::Exile);
    let cast_found = Action::CastExiledDuringResolution {
        object: game.object_ref(three),
        face: CastFace::Normal,
    };
    let mut decline = game.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    finish(&mut decline);
    assert_eq!(decline.object_view(three).zone, Zone::Exile);

    let mana_before = game.state.players[player.index()].mana;
    act(&mut game, cast_found);
    pay_if_needed(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    finish(&mut game);
    assert_eq!(game.object_view(three).zone, Zone::Battlefield);
    for color in [0, 1, 2] {
        assert_eq!(
            game.state.players[player.index()].mana[color],
            mana_before[color] - 1
        );
    }
}

#[test]
fn fight_rigging_applies_its_counter_before_checking_whether_a_creature_has_seven_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let rigging = put(&mut game, player, "Fight Rigging", Zone::Hand);
    let hidden = put(&mut game, player, "Wrecking Crew", Zone::Library);
    let creature = put(&mut game, player, "Freelance Muscle", Zone::Battlefield);
    let hostile = put(
        &mut game,
        player.other(),
        "Shadow of Mortality",
        Zone::Battlefield,
    );
    cast(&mut game, rigging, None);
    let select = Action::SelectLibrary { card: hidden };
    advance(&mut game, |action| *action == select);
    act(&mut game, select);
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    finish(&mut game);
    assert!(game.can_view_hideaway(player, game.object_ref(hidden)));
    assert!(!game.can_view_hideaway(player.other(), game.object_ref(hidden)));
    game.add_counter(creature, CounterKind::PlusOne, 1);

    let mut below = game.clone();
    below.begin_step(Step::BeginCombat);
    advance(&mut below, |action| *action == target(creature));
    reject(&mut below, target(hostile));
    act(&mut below, target(creature));
    finish(&mut below);
    assert_eq!(stats(&below, creature), (6, 6));
    assert_eq!(below.object_view(hidden).zone, Zone::Exile);

    game.add_counter(creature, CounterKind::PlusOne, 1);
    game.begin_step(Step::BeginCombat);
    choose_target(&mut game, creature);
    let free = Action::CastExiledDuringResolution {
        object: game.object_ref(hidden),
        face: CastFace::Normal,
    };
    advance(&mut game, |action| *action == free);
    assert_eq!(stats(&game, creature), (7, 7));
    let mana_before = game.state.players[player.index()].mana;
    act(&mut game, free);
    pay_if_needed(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    finish(&mut game);
    assert_eq!(game.object_view(hidden).zone, Zone::Battlefield);
    assert!(
        game.keywords(hidden)
            .contains(Keywords::REACH.union(Keywords::TRAMPLE))
    );
    assert_eq!(game.state.players[player.index()].mana, mana_before);
}

#[test]
fn strongarm_blitz_keeps_the_entry_counters_haste_and_death_draw_on_the_correct_objects() {
    let player = Player::P0;
    let mut game = scenario(player);
    let strongarm = put(&mut game, player, "Caldaia Strongarm", Zone::Hand);
    let recipient = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let mut ordinary = game.clone();
    cast(&mut ordinary, strongarm, None);
    choose_target(&mut ordinary, recipient);
    finish(&mut ordinary);
    assert_eq!(ordinary.counter_count(recipient, CounterKind::PlusOne), 2);
    assert!(!ordinary.keywords(strongarm).contains(Keywords::HASTE));

    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 3];
    let object = game.object_ref(strongarm);
    act(&mut game, Action::AnnounceBlitz { object });
    pay_if_needed(&mut game);
    choose_target(&mut game, recipient);
    finish(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);
    assert!(game.keywords(strongarm).contains(Keywords::HASTE));
    game.begin_step(Step::End);
    finish(&mut game);
    assert_eq!(game.object_view(strongarm).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert_eq!(stats(&game, recipient), (4, 4));
}

#[test]
fn express_has_distinct_treasure_and_crew_routes_for_the_same_vehicle() {
    let player = Player::P0;
    let mut game = scenario(player);
    let vehicle = put(&mut game, player, "Capenna Express", Zone::Battlefield);
    let treasure = put(&mut game, player, "Goldhound", Zone::Battlefield);
    let unrelated_artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let small = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let strong = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    assert!(!game.is_creature(vehicle));
    let mut own_ability = game.clone();
    act(&mut own_ability, activate(vehicle, 0));
    let object = own_ability.object_ref(unrelated_artifact);
    reject(&mut own_ability, Action::ChooseAdditionalCost { object });
    let object = own_ability.object_ref(treasure);
    act(&mut own_ability, Action::ChooseAdditionalCost { object });
    pay_if_needed(&mut own_ability);
    finish(&mut own_ability);
    assert_eq!(own_ability.object_view(treasure).zone, Zone::Graveyard);
    assert_eq!(stats(&own_ability, vehicle), (6, 6));
    assert!(own_ability.is_creature(vehicle));
    own_ability.finish_cleanup();
    assert!(!own_ability.is_creature(vehicle));

    act(&mut game, activate(vehicle, 1));
    let mut not_enough = game.clone();
    let object = not_enough.object_ref(small);
    act(&mut not_enough, Action::ChooseCrewer { object });
    reject(&mut not_enough, Action::FinishCrew);
    let object = game.object_ref(strong);
    act(&mut game, Action::ChooseCrewer { object });
    act(&mut game, Action::FinishCrew);
    finish(&mut game);
    assert!(game.object_view(strong).tapped);
    assert_eq!(game.object_view(treasure).zone, Zone::Battlefield);
    assert_eq!(stats(&game, vehicle), (6, 6));
    game.finish_cleanup();
    assert!(!game.is_creature(vehicle));
}

#[test]
fn broken_wings_and_cleanup_crew_enforce_distinct_targets_for_each_effect() {
    let player = Player::P0;
    let opponent = player.other();
    let mut base = scenario(player);
    let wings = put(&mut base, player, "Broken Wings", Zone::Hand);
    let cleanup = put(&mut base, player, "Cleanup Crew", Zone::Hand);
    let artifact = put(&mut base, opponent, "Candy Trail", Zone::Battlefield);
    let enchantment = put(&mut base, opponent, "Impact Tremors", Zone::Battlefield);
    let flying = put(&mut base, opponent, "Midnight Assassin", Zone::Battlefield);
    let grounded = put(&mut base, opponent, "Bear Cub", Zone::Battlefield);
    let grave = put(&mut base, opponent, "Forest", Zone::Graveyard);
    for legal in [artifact, enchantment, flying] {
        let mut game = base.clone();
        act(&mut game, Action::AnnounceCast { card: wings });
        reject(&mut game, target(grounded));
        act(&mut game, target(legal));
        pay_if_needed(&mut game);
        finish(&mut game);
        assert_eq!(game.object_view(legal).zone, Zone::Graveyard);
    }
    for (mode, recipient, destination) in [
        (0, Some(artifact), Zone::Graveyard),
        (1, Some(enchantment), Zone::Graveyard),
        (2, Some(grave), Zone::Exile),
        (3, None, Zone::Hand),
    ] {
        let mut game = base.clone();
        cast(&mut game, cleanup, None);
        let choose_mode = Action::ChooseMode { mode };
        advance(&mut game, |action| *action == choose_mode);
        act(&mut game, choose_mode);
        if let Some(card) = recipient {
            reject(&mut game, target(grounded));
            act(&mut game, target(card));
            finish(&mut game);
            assert_eq!(game.object_view(card).zone, destination);
            assert_eq!(game.state.players[player.index()].life, 20);
        } else {
            finish(&mut game);
            assert_eq!(game.state.players[player.index()].life, 24);
        }
    }
}

#[test]
fn cabaretti_initiate_can_pay_both_printed_hybrid_options() {
    let player = Player::P0;
    for white in [false, true] {
        let mut game = scenario(player);
        let card = put(&mut game, player, "Cabaretti Initiate", Zone::Battlefield);
        game.state.players[player.index()].mana = if white {
            [1, 0, 0, 0, 0, 2]
        } else {
            [0, 0, 0, 1, 0, 2]
        };
        act(&mut game, activate(card, 0));
        if matches!(game.state.pending, Pending::ActivationCost { .. }) {
            act(
                &mut game,
                Action::ChooseActivationCost {
                    cost: u16::from(white),
                },
            );
        }
        pay_if_needed(&mut game);
        finish(&mut game);
        assert!(game.keywords(card).contains(Keywords::DOUBLE_STRIKE));
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        game.finish_cleanup();
        assert!(!game.keywords(card).contains(Keywords::DOUBLE_STRIKE));
    }
}

#[test]
fn civic_gardener_can_untap_either_kind_and_works_on_the_opponents_permanents() {
    let player = Player::P0;
    let mut game = scenario(player);
    let gardener = put(&mut game, player, "Civic Gardener", Zone::Battlefield);
    let artifact = put(&mut game, player, "Candy Trail", Zone::Battlefield);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    let creature = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    for card in [artifact, land, creature] {
        game.state.objects[card as usize].tapped = true;
    }
    start_combat(&mut game, gardener);
    advance(&mut game, |action| *action == target(land));
    reject(&mut game, target(artifact));
    for card in [land, creature] {
        let mut branch = game.clone();
        act(&mut branch, target(card));
        finish(&mut branch);
        assert!(!branch.object_view(card).tapped);
        assert!(branch.object_view(artifact).tapped);
        assert!(branch.object_view(gardener).tapped);
    }
}

#[test]
fn for_the_family_counts_the_current_team_and_muscle_uses_the_largest_other_stat() {
    let player = Player::P0;
    let mut game = scenario(player);
    let family = put(&mut game, player, "For the Family", Zone::Hand);
    let muscle = put(&mut game, player, "Freelance Muscle", Zone::Battlefield);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let tough = put(&mut game, player, "Aegis Turtle", Zone::Battlefield);
    let other = put(&mut game, player, "Attended Socialite", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Shadow of Mortality",
        Zone::Battlefield,
    );
    cast(&mut game, family, Some(Target::Card(muscle)));
    let mut fewer = game.clone();
    fewer.move_object(other, Zone::Exile);
    finish(&mut fewer);
    assert_eq!(stats(&fewer, muscle), (6, 6));
    finish(&mut game);
    assert_eq!(stats(&game, muscle), (8, 8));

    start_combat(&mut game, muscle);
    let mut changed = game.clone();
    changed.move_object(tough, Zone::Exile);
    finish(&mut changed);
    assert_eq!(stats(&changed, muscle), (10, 10));
    finish(&mut game);
    assert_eq!(stats(&game, muscle), (13, 13));
    assert_eq!(stats(&game, ally), (2, 2));
    game.finish_cleanup();
    assert_eq!(stats(&game, muscle), (4, 4));
}
