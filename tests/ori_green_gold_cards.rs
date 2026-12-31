use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn begin_attacks(game: &mut Game) {
    game.begin_step(Step::BeginCombat);
    game.prepare_triggers();
    passes(game);
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
}

#[test]
fn iroas_champion_deals_two_damage_in_both_combat_damage_steps() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let champion = put(&mut game, player, "Iroas's Champion", Zone::Hand);
    put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    cast(&mut game, champion, None);
    settle(&mut game);
    assert_eq!(stats(&game, champion), (2, 2));
    game.state.objects[champion as usize].summoning_sick = false;
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: champion });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 18);
    passes(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 16);
}

#[test]
fn terra_stomper_survives_cancel_and_tramples_through_a_real_blocker() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let stomper = put(&mut game, player, "Terra Stomper", Zone::Hand);
    let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
    let blocker = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    cast(&mut game, stomper, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(stomper)));
    settle(&mut game);
    assert_eq!(game.object_view(stomper).zone, Zone::Battlefield);
    assert_eq!(stats(&game, stomper), (8, 8));
    game.state.objects[stomper as usize].summoning_sick = false;
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: stomper });
    act(&mut game, Action::FinishAttackers);
    passes(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: stomper,
        },
    );
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    if matches!(game.state.pending, Pending::Damage) {
        act(
            &mut game,
            Action::AssignDamage {
                target: Target::Card(blocker),
                amount: 2,
            },
        );
    }
    assert_eq!(game.state.players[opponent.index()].life, 14);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn timberpack_wolf_counts_other_controlled_wolves_of_its_exact_name() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let first = put(&mut game, player, "Timberpack Wolf", Zone::Battlefield);
    let second = put(&mut game, player, "Timberpack Wolf", Zone::Hand);
    let enemy = put(&mut game, opponent, "Timberpack Wolf", Zone::Battlefield);
    put(&mut game, player, "Wicked Wolf", Zone::Battlefield);
    assert_eq!(stats(&game, first), (2, 2));
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(stats(&game, first), (3, 3));
    assert_eq!(stats(&game, second), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
    game.change_controller(game.object_ref(enemy), player);
    assert_eq!(stats(&game, first), (4, 4));
    assert_eq!(stats(&game, enemy), (4, 4));
}

#[test]
fn thunderclap_wyvern_flashes_in_and_boosts_only_its_other_flyers() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    let wyvern = put(&mut game, player, "Thunderclap Wyvern", Zone::Hand);
    let flyer = put(&mut game, player, "Wind Drake", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Wind Drake", Zone::Battlefield);
    let ground = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, flyer), (2, 2));
    act(&mut game, Action::Pass);
    cast(&mut game, wyvern, None);
    settle(&mut game);
    assert!(game.keywords(wyvern).contains(Keywords::FLYING));
    assert_eq!(stats(&game, wyvern), (2, 3));
    assert_eq!(stats(&game, flyer), (3, 3));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(stats(&game, ground), (2, 2));
    game.change_controller(game.object_ref(wyvern), opponent);
    assert_eq!(stats(&game, flyer), (2, 2));
    assert_eq!(stats(&game, enemy), (3, 3));
}

#[test]
fn zendikar_incarnate_recomputes_only_power_from_its_controllers_lands() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let elemental = put(&mut game, player, "Zendikar Incarnate", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    put(&mut game, opponent, "Forest", Zone::Battlefield);
    put(&mut game, opponent, "Mountain", Zone::Battlefield);
    put(&mut game, opponent, "Island", Zone::Battlefield);
    cast(&mut game, elemental, None);
    settle(&mut game);
    assert_eq!(stats(&game, elemental), (0, 4));
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(stats(&game, elemental), (1, 4));
    game.change_controller(game.object_ref(elemental), opponent);
    assert_eq!(stats(&game, elemental), (3, 4));
}

#[test]
fn elemental_bond_draws_for_entry_power_even_if_the_entrant_shrinks() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let bond = put(&mut game, player, "Elemental Bond", Zone::Hand);
    let anthem = put(&mut game, player, "Glorious Anthem", Zone::Battlefield);
    let first = put(&mut game, player, "Bear Cub", Zone::Hand);
    let second = put(&mut game, player, "Bear Cub", Zone::Hand);
    let removal = put(&mut game, opponent, "Disenchant", Zone::Hand);
    cast(&mut game, bond, None);
    settle(&mut game);
    cast(&mut game, first, None);
    passes(&mut game);
    assert_eq!(stats(&game, first), (3, 3));
    assert!(!game.state.stack.is_empty());
    act(&mut game, Action::Pass);
    cast(&mut game, removal, Some(Target::Card(anthem)));
    let hand_before = game.hand_count(player);
    settle(&mut game);
    assert_eq!(stats(&game, first), (2, 2));
    assert_eq!(game.hand_count(player), hand_before + 1);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(game.hand_count(player), hand_before);
}

#[test]
fn managorger_hydra_grows_once_for_each_players_cast_even_when_countered() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hydra = put(&mut game, player, "Managorger Hydra", Zone::Hand);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
    let land = put(&mut game, player, "Forest", Zone::Hand);
    cast(&mut game, hydra, None);
    settle(&mut game);
    assert_eq!(stats(&game, hydra), (1, 1));
    assert!(game.keywords(hydra).contains(Keywords::TRAMPLE));
    act(&mut game, Action::PlayLand { card: land });
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 0);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(shock)));
    settle(&mut game);
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[opponent.index()].life, 20);
}

#[test]
fn bounding_krasis_flashes_and_may_toggle_the_chosen_creature() {
    let opponent = Player::P0;
    let player = opponent.other();
    for initially_tapped in [false, true] {
        let mut game = scenario(opponent);
        let krasis = put(&mut game, player, "Bounding Krasis", Zone::Hand);
        let bear = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
        game.state.objects[bear as usize].tapped = initially_tapped;
        act(&mut game, Action::Pass);
        cast(&mut game, krasis, None);
        passes(&mut game);
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(land),
            },
        );
        choose_target(&mut game, Target::Card(bear));
        passes(&mut game);
        let mut decline = game.clone();
        act(&mut decline, Action::ChooseOptional { accept: false });
        assert_eq!(decline.object_view(bear).tapped, initially_tapped);
        act(&mut game, Action::ChooseOptional { accept: true });
        assert_eq!(game.object_view(bear).tapped, !initially_tapped);
    }
}
