use crate::flows::{announce_activation, apply_raw_and_index, attack, choose_targets, resolve};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn cast_named(game: &mut Game, name: &str, target: Option<Target>) -> CardId {
    let card = put(game, game.actor().unwrap(), name, Zone::Hand);
    cast(game, card, target);
    card
}

fn activate(game: &mut Game, card: CardId, targets: &[Target]) {
    announce_activation(game, card, 0);
    choose_targets(game, targets);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
    resolve(game);
}

fn next_turn(game: &mut Game) {
    game.state.step = Step::End;
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn fetid_imp_and_the_repeatable_pumps_grant_exact_temporary_changes() {
    let player = Player::P0;
    let mut game = scenario(player);
    let imp = put(&mut game, player, "Fetid Imp", Zone::Battlefield);
    assert!(game.object_view(imp).keywords.contains(Keywords::FLYING));
    assert!(
        !game
            .object_view(imp)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    activate(&mut game, imp, &[]);
    assert!(
        game.object_view(imp)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );

    let hellkite = put(&mut game, player, "Hellkite Punisher", Zone::Battlefield);
    assert!(
        game.object_view(hellkite)
            .keywords
            .contains(Keywords::FLYING)
    );
    let dog = put(&mut game, player, "Igneous Cur", Zone::Battlefield);
    let card = put(&mut game, player, "Masked Blackguard", Zone::Hand);
    game.state.step = Step::BeginCombat;
    cast(&mut game, card, None);
    resolve(&mut game);
    assert!(game.object_view(card).keywords.contains(Keywords::FLASH));

    for (creature, grown) in [(hellkite, (8, 6)), (dog, (5, 2)), (card, (4, 3))] {
        activate(&mut game, creature, &[]);
        activate(&mut game, creature, &[]);
        assert_eq!(stats(&game, creature), grown);
    }
    assert!(game.object_view(dog).has_subtype("Dog"));
    next_turn(&mut game);
    assert!(
        !game
            .object_view(imp)
            .keywords
            .contains(Keywords::DEATHTOUCH)
    );
    assert_eq!(stats(&game, hellkite), (6, 6));
    assert_eq!(stats(&game, dog), (1, 2));
    assert_eq!(stats(&game, card), (2, 1));
}

#[test]
fn swooper_and_glidemaster_can_grant_flying_across_controllers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let second = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let glidemaster = put(&mut game, player, "Keen Glidemaster", Zone::Battlefield);
    activate(&mut game, glidemaster, &[Target::Card(first)]);
    assert!(game.object_view(first).keywords.contains(Keywords::FLYING));

    let swooper = cast_named(&mut game, "Gale Swooper", None);
    act(&mut game, Action::Pass);
    act(&mut game, Action::Pass);
    assert!(
        game.object_view(swooper)
            .keywords
            .contains(Keywords::FLYING)
    );
    apply_raw_and_index(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(second),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    game.move_object(swooper, Zone::Graveyard);
    resolve(&mut game);
    assert!(game.object_view(second).keywords.contains(Keywords::FLYING));
    next_turn(&mut game);
    for creature in [first, second] {
        assert!(
            !game
                .object_view(creature)
                .keywords
                .contains(Keywords::FLYING)
        );
    }
}

#[test]
fn finishing_blow_and_legions_judgment_use_distinct_live_target_limits() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        player.other(),
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let giant = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(giant, CounterKind::PlusOne, 1);
    let land = put(&mut game, player.other(), "Mountain", Zone::Battlefield);

    let blow = put(&mut game, player, "Finishing Blow", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: blow });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    let mut creature_branch = game.clone();
    choose_targets(&mut creature_branch, &[Target::Card(bear)]);
    pay(&mut creature_branch);
    resolve(&mut creature_branch);
    assert_eq!(creature_branch.object_view(bear).zone, Zone::Graveyard);
    choose_targets(&mut game, &[Target::Card(walker)]);
    pay(&mut game);
    resolve(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);

    let judgment = put(&mut game, player, "Legion's Judgment", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: judgment });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    choose_targets(&mut game, &[Target::Card(giant)]);
    pay(&mut game);
    let mut no_longer_large = game.clone();
    no_longer_large.remove_all_counters(giant);
    resolve(&mut no_longer_large);
    assert_eq!(no_longer_large.object_view(giant).zone, Zone::Battlefield);
    resolve(&mut game);
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
}

#[test]
fn grasp_of_darkness_reduces_both_stats_and_indestructible_cannot_save_zero_toughness() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[creature as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    cast_named(&mut game, "Grasp of Darkness", Some(Target::Card(creature)));
    resolve(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);

    let creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(creature, CounterKind::PlusOne, 3);
    cast_named(&mut game, "Grasp of Darkness", Some(Target::Card(creature)));
    resolve(&mut game);
    assert_eq!(stats(&game, creature), (2, 2));
    next_turn(&mut game);
    assert_eq!(stats(&game, creature), (6, 6));
}

#[test]
fn frost_breath_locks_both_legal_recipients_for_one_untap_and_accepts_zero() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Frost Breath", Zone::Hand);
    let mut no_targets = game.clone();
    announce(&mut no_targets, spell, &[]);
    resolve(&mut no_targets);
    assert!(
        no_targets
            .observe(player)
            .next_controller_untap_locks
            .is_empty()
    );
    assert!(!no_targets.object_view(own).tapped);
    assert!(!no_targets.object_view(other).tapped);

    announce(&mut game, spell, &[Target::Card(own), Target::Card(other)]);
    resolve(&mut game);
    assert!(game.object_view(own).tapped);
    assert!(game.object_view(other).tapped);
    assert_eq!(game.observe(player).next_controller_untap_locks.len(), 2);
    next_turn(&mut game);
    assert!(game.object_view(other).tapped);
    assert_eq!(
        game.observe(player).next_controller_untap_locks,
        [game.object_ref(own)]
    );
    next_turn(&mut game);
    assert!(game.object_view(own).tapped);
    assert!(game.observe(player).next_controller_untap_locks.is_empty());
    next_turn(&mut game);
    assert!(!game.object_view(other).tapped);
}

#[test]
fn inventory_draws_for_its_own_graveyard_copies_and_coatl_triggers_per_actual_draw() {
    let player = Player::P0;
    let mut game = scenario(player);
    let coatl = put(&mut game, player, "Lorescale Coatl", Zone::Battlefield);
    put(&mut game, player, "Frantic Inventory", Zone::Graveyard);
    put(&mut game, player, "Frantic Inventory", Zone::Graveyard);
    put(
        &mut game,
        player.other(),
        "Frantic Inventory",
        Zone::Graveyard,
    );
    put(&mut game, player, "Frantic Inventory", Zone::Exile);
    cast_named(&mut game, "Frantic Inventory", None);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.counter_count(coatl, CounterKind::PlusOne), 3);
}

#[test]
fn larcenist_draws_from_its_attack_trigger_after_it_leaves() {
    let player = Player::P0;
    let mut game = scenario(player);
    let larcenist = put(&mut game, player, "Library Larcenist", Zone::Battlefield);
    attack(&mut game, larcenist);
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(larcenist, Zone::Graveyard);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn anthem_applies_to_new_recipients_and_follows_control() {
    let player = Player::P0;
    let mut game = scenario(player);
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let anthem = cast_named(&mut game, "Glorious Anthem", None);
    resolve(&mut game);
    let late = cast_named(&mut game, "Grizzly Bears", None);
    resolve(&mut game);
    assert_eq!(stats(&game, own), (3, 3));
    assert_eq!(stats(&game, late), (3, 3));
    assert_eq!(stats(&game, other), (2, 2));
    game.change_controller(game.object_ref(anthem), player.other());
    assert_eq!(stats(&game, own), (2, 2));
    assert_eq!(stats(&game, other), (3, 3));
    game.move_object(anthem, Zone::Graveyard);
    assert_eq!(stats(&game, other), (2, 2));
}

#[test]
fn visionary_draws_on_entry_and_produces_green_only_once_able_to_tap() {
    let player = Player::P0;
    let mut game = scenario(player);
    let elf = cast_named(&mut game, "Llanowar Visionary", None);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    let mana = Action::ActivateMana {
        card: elf,
        ability: 0,
        payment: [0; 6],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 1, 0],
    };
    reject(&mut game, mana.clone());
    next_turn(&mut game);
    next_turn(&mut game);
    let mana_before = game.state.players[player.index()].mana;
    act(&mut game, mana);
    let mut expected = mana_before;
    expected[4] += 1;
    assert_eq!(game.state.players[player.index()].mana, expected);
    assert!(game.object_view(elf).tapped);
    assert!(game.state.stack.is_empty());
}

#[test]
fn goblin_wizardry_creates_two_distinct_prowess_recipients() {
    let player = Player::P0;
    let mut game = scenario(player);
    cast_named(&mut game, "Goblin Wizardry", None);
    resolve(&mut game);
    let token = Card::from_catalogue_id(9838);
    let goblins = crate::flows::tokens(&game, player, token);
    assert_eq!(goblins.len(), 2);
    for &goblin in &goblins {
        let view = game.object_view(goblin);
        assert!(view.has_subtype("Goblin") && view.has_subtype("Wizard"));
        assert_eq!(stats(&game, goblin), (1, 1));
    }
    cast_named(&mut game, "Shock", Some(Target::Player(player.other())));
    resolve(&mut game);
    for goblin in goblins {
        assert_eq!(stats(&game, goblin), (2, 2));
    }
}

#[test]
fn life_goes_on_gains_four_or_eight_based_on_an_actual_creature_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    cast_named(&mut game, "Life Goes On", None);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 4);
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast_named(&mut game, "Shock", Some(Target::Card(bear)));
    resolve(&mut game);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
    cast_named(&mut game, "Life Goes On", None);
    resolve(&mut game);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 12);
}

#[test]
fn sentinel_enters_tapped_and_gorehorn_enters_as_an_unmodified_beast() {
    let player = Player::P0;
    let mut game = scenario(player);
    let sentinel = cast_named(&mut game, "Forgotten Sentinel", None);
    resolve(&mut game);
    let gorehorn = cast_named(&mut game, "Garruk's Gorehorn", None);
    resolve(&mut game);
    assert_eq!(stats(&game, sentinel), (4, 3));
    assert!(game.object_view(sentinel).tapped);
    assert!(game.object_view(sentinel).has_subtype("Golem"));
    assert_eq!(stats(&game, gorehorn), (7, 3));
    assert!(!game.object_view(gorehorn).tapped);
    assert!(game.object_view(gorehorn).has_subtype("Beast"));
}
