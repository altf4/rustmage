use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activation(card: CardId) -> Action {
    Action::AnnounceActivate {
        card,
        ability: 0,
        counter_payment: Counters::default(),
    }
}

fn target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

fn pay_if_pending(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn bottom_top_card(game: &mut Game, player: Player) {
    let looked = game.top_library_card(player).unwrap();
    let object = game.object_ref(looked);
    act(
        game,
        Action::ChooseLibraryDestination {
            object,
            destination: LibraryDestination::Bottom,
        },
    );
    assert_eq!(game.state.players[player.index()].library[0], looked);
}

#[test]
fn creature_cards_commit_their_printed_base_stats_and_intrinsic_keywords() {
    let player = Player::P0;
    for (name, expected, abilities) in [
        ("Staunch Shieldmate", (1, 3), Keywords::NONE),
        ("Walking Corpse", (2, 2), Keywords::NONE),
        ("Wishcoin Crab", (2, 5), Keywords::NONE),
        ("Wildwood Patrol", (4, 2), Keywords::TRAMPLE),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, creature, None);
        settle(&mut game);
        let view = game.object_view(creature);
        assert_eq!(view.zone, Zone::Battlefield);
        assert_eq!(stats(&game, creature), expected);
        assert_eq!(view.keywords, abilities);
    }
}

#[test]
fn skyscanner_draws_on_entry_and_storm_caller_deals_entry_damage_to_the_opponent() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let top = game.top_library_card(player).unwrap();
    let skyscanner = put(&mut game, player, "Skyscanner", Zone::Hand);
    cast(&mut game, skyscanner, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(game.object_view(skyscanner).kinds, 17);
    assert!(game.keywords(skyscanner).contains(Keywords::FLYING));
    let caller = put(&mut game, player, "Storm Caller", Zone::Hand);
    cast(&mut game, caller, None);
    settle(&mut game);
    assert_eq!(game.state.players[enemy.index()].life, STARTING_LIFE - 2);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE);
}

#[test]
fn the_wall_scries_on_entry_and_the_megalodon_scries_when_declared_attacking() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wall = put(&mut game, player, "Wall of Runes", Zone::Hand);
    cast(&mut game, wall, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    bottom_top_card(&mut game, player);
    assert!(game.keywords(wall).contains(Keywords::DEFENDER));
    game.state.objects[wall as usize].summoning_sick = false;

    let megalodon = put(&mut game, player, "Spined Megalodon", Zone::Battlefield);
    assert!(game.keywords(megalodon).contains(Keywords::HEXPROOF));
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    reject(&mut game, Action::Attack { card: wall });
    act(&mut game, Action::Attack { card: megalodon });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    bottom_top_card(&mut game, player);
}

#[test]
fn spellgorger_counts_its_controllers_noncreature_casts_and_the_spirit_drains_on_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    let weird = put(&mut game, player, "Spellgorger Weird", Zone::Battlefield);
    let spirit = put(&mut game, player, "Spirit of Malevolence", Zone::Hand);
    cast(&mut game, spirit, None);
    settle(&mut game);
    assert_eq!(game.counter_count(weird, CounterKind::PlusOne), 0);

    let removal = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, removal, Some(Target::Card(spirit)));
    settle(&mut game);
    assert_eq!(game.counter_count(weird, CounterKind::PlusOne), 1);
    assert_eq!(game.object_view(spirit).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 1);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 1
    );
}

#[test]
fn skyway_sniper_can_only_choose_fliers_and_charges_no_tap_cost() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Skyway Sniper", Zone::Battlefield);
    let ground = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let flying = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::REACH));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 3, 0];
    act(&mut game, activation(source));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    target(&mut game, Target::Card(flying));
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(!game.object_view(source).tapped);
    settle(&mut game);
    assert_eq!(game.object_view(flying).damage, 1);
}

#[test]
fn speaker_requires_seven_extra_life_and_sorcery_timing_to_make_the_angel() {
    let player = Player::P0;
    let mut game = scenario(player);
    let speaker = put(
        &mut game,
        player,
        "Speaker of the Heavens",
        Zone::Battlefield,
    );
    assert!(
        game.keywords(speaker)
            .contains(Keywords::VIGILANCE.union(Keywords::LIFELINK))
    );
    game.state.players[player.index()].life = STARTING_LIFE + 6;
    reject(&mut game, activation(speaker));
    game.state.players[player.index()].life += 1;
    let mut during_combat = game.clone();
    during_combat.begin_step(Step::BeginCombat);
    reject(&mut during_combat, activation(speaker));
    act(&mut game, activation(speaker));
    pay_if_pending(&mut game);
    assert!(game.object_view(speaker).tapped);
    assert_eq!(game.controlled_token_ids(player).count(), 0);
    settle(&mut game);
    let angel = game.controlled_token_ids(player).next().unwrap();
    let view = game.object_view(angel);
    assert!(view.has_subtype("Angel") && view.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&game, angel), (4, 4));
}

#[test]
fn soul_sear_removes_indestructible_before_lethal_damage_and_can_target_planeswalkers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let enemy = player.other();
    let victim = put(&mut game, enemy, "Hill Giant", Zone::Battlefield);
    game.state.objects[victim as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    assert!(game.keywords(victim).contains(Keywords::INDESTRUCTIBLE));
    let sear = put(&mut game, player, "Soul Sear", Zone::Hand);
    cast(&mut game, sear, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);

    let walker = put(&mut game, enemy, "The Eternal Wanderer", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 6);
    let sear = put(&mut game, player, "Soul Sear", Zone::Hand);
    cast(&mut game, sear, Some(Target::Card(walker)));
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 1);
}

#[test]
fn weaver_rejects_opposing_blue_targets_and_qualifies_even_after_lethal_damage() {
    let player = Player::P0;
    let enemy = player.other();
    let mut game = scenario(player);
    let weaver = put(&mut game, player, "Sporeweb Weaver", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(weaver).contains(Keywords::REACH));
    act(&mut game, Action::Pass);
    let bounce = put(&mut game, enemy, "Unsummon", Zone::Hand);
    let mut blue = game.clone();
    act(&mut blue, Action::AnnounceCast { card: bounce });
    reject(
        &mut blue,
        Action::ChooseTarget {
            target: Target::Card(weaver),
        },
    );
    assert!(blue.legal_actions().contains(&Action::ChooseTarget {
        target: Target::Card(bear)
    }));

    let sear = put(&mut game, enemy, "Soul Sear", Zone::Hand);
    cast(&mut game, sear, Some(Target::Card(weaver)));
    settle(&mut game);
    assert_eq!(game.object_view(weaver).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 1);
    let saproling = game.controlled_token_ids(player).next().unwrap();
    assert!(game.object_view(saproling).has_subtype("Saproling"));
    assert_eq!(stats(&game, saproling), (1, 1));
}

#[test]
fn swift_response_needs_its_target_to_remain_tapped() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ready = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let tapped = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[tapped as usize].tapped = true;
    let spell = put(&mut game, player, "Swift Response", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ready),
        },
    );
    target(&mut game, Target::Card(tapped));
    pay(&mut game);
    let mut untapped = game.clone();
    untapped.state.objects[tapped as usize].tapped = false;
    settle(&mut untapped);
    assert_eq!(untapped.object_view(tapped).zone, Zone::Battlefield);
    settle(&mut game);
    assert_eq!(game.object_view(tapped).zone, Zone::Graveyard);
}

#[test]
fn protege_taps_then_draws_before_the_mandatory_private_discard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let protege = put(&mut game, player, "Teferi's Protege", Zone::Battlefield);
    let kept = put(&mut game, player, "Shock", Zone::Hand);
    let drawn = game.top_library_card(player).unwrap();
    game.state.players[player.index()].mana = [0, 2, 0, 0, 0, 0];
    act(&mut game, activation(protege));
    pay(&mut game);
    assert!(game.object_view(protege).tapped);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(drawn).zone, Zone::Library);
    pass_pair(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    assert!(game.observe(player.other()).effect_discards.is_empty());
    let before = game.snapshot();
    let discard = Action::Discard { card: drawn };
    let index = game
        .legal_actions()
        .iter()
        .position(|action| *action == discard)
        .unwrap();
    let mut indexed = game.clone();
    indexed.apply_index(player, game.revision(), index).unwrap();
    act(&mut game, discard);
    assert_eq!(game.snapshot(), indexed.snapshot());
    indexed.restore(&before).unwrap();
    assert_eq!(indexed.snapshot(), before);
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
    assert_eq!(game.object_view(drawn).zone, Zone::Graveyard);
}

#[test]
fn crypt_sacrifices_before_resolving_and_exiles_only_the_chosen_graveyard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let crypt = put(&mut game, player, "Tormod's Crypt", Zone::Battlefield);
    let own = put(&mut game, player, "Shock", Zone::Graveyard);
    let first = put(&mut game, player.other(), "Bear Cub", Zone::Graveyard);
    let second = put(&mut game, player.other(), "Forest", Zone::Graveyard);
    game.state.players[player.index()].mana = [0; 6];
    act(&mut game, activation(crypt));
    target(&mut game, Target::Player(player.other()));
    pay_if_pending(&mut game);
    assert_eq!(game.object_view(crypt).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Exile);
}

#[test]
fn cauldron_requires_a_controlled_creature_as_a_paid_cost_then_gains_and_draws() {
    let player = Player::P0;
    let mut game = scenario(player);
    let pot = put(&mut game, player, "Witch's Cauldron", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let enemy = game.object_ref(enemy);
    reject(&mut game, activation(pot));
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let paid = game.object_ref(ally);
    let top = game.top_library_card(player).unwrap();
    game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 0];
    act(&mut game, activation(pot));
    reject(&mut game, Action::ChooseAdditionalCost { object: enemy });
    act(&mut game, Action::ChooseAdditionalCost { object: paid });
    pay(&mut game);
    assert!(game.object_view(pot).tapped);
    assert_eq!(game.object_view(ally).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(top).zone, Zone::Library);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 1);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
}
