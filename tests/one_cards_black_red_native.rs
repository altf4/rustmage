use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn passes(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn activate(card: CardId, ability: u16, counter_payment: Counters) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment,
    }
}

fn finish_payment(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn cruel_grimnarch_has_deathtouch_and_gains_life_only_if_its_opponent_cannot_discard() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let grimnarch = put(&mut game, player, "Cruel Grimnarch", Zone::Hand);
    cast(&mut game, grimnarch, None);
    passes(&mut game);
    assert!(game.keywords(grimnarch).contains(Keywords::DEATHTOUCH));
    let mut empty = game.clone();
    settle(&mut empty);
    assert_eq!(empty.state.players[player.index()].life, 24);

    let discarded = put(&mut game, opponent, "Mountain", Zone::Hand);
    let retained = put(&mut game, opponent, "Shock", Zone::Hand);
    passes(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    act(&mut game, Action::Discard { card: discarded });
    settle(&mut game);
    assert_eq!(game.object_view(discarded).zone, Zone::Graveyard);
    assert_eq!(game.object_view(retained).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].life, 20);
}

#[test]
fn chittering_skitterling_draws_for_one_sacrifice_each_turn_when_corrupted() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let rat = put(&mut game, player, "Chittering Skitterling", Zone::Hand);
    cast(&mut game, rat, None);
    settle(&mut game);
    let land = put(&mut game, player, "Swamp", Zone::Battlefield);
    let artifact = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let foreign = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let activation = activate(rat, 0, Counters::default());
    game.state.players[opponent.index()].poison_counters = 2;
    reject(&mut game, activation.clone());
    game.state.players[opponent.index()].poison_counters = 3;
    act(&mut game, activation.clone());
    for card in [land, foreign] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }

    let mut self_sacrifice = game.clone();
    let object = self_sacrifice.object_ref(rat);
    act(&mut self_sacrifice, Action::ChooseAdditionalCost { object });
    finish_payment(&mut self_sacrifice);
    settle(&mut self_sacrifice);
    assert_eq!(self_sacrifice.object_view(rat).zone, Zone::Graveyard);
    assert_eq!(self_sacrifice.hand_count(player), 1);

    let object = game.object_ref(artifact);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_payment(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.hand_count(player), 0);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
    reject(&mut game, activation);
}

#[test]
fn cutthroat_centurion_sacrifices_another_permanent_and_grows_once_until_cleanup() {
    let player = Player::P1;
    let mut game = scenario(player);
    let centurion = put(&mut game, player, "Cutthroat Centurion", Zone::Hand);
    cast(&mut game, centurion, None);
    settle(&mut game);
    let fuel = put(&mut game, player, "Short Bow", Zone::Battlefield);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Short Bow", Zone::Battlefield);
    let activation = activate(centurion, 0, Counters::default());
    act(&mut game, activation.clone());
    for card in [centurion, foreign] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(fuel);
    act(&mut game, Action::ChooseAdditionalCost { object });
    finish_payment(&mut game);
    assert_eq!(game.object_view(fuel).zone, Zone::Graveyard);
    assert_eq!(stats(&game, centurion), (2, 2));
    settle(&mut game);
    assert_eq!(stats(&game, centurion), (4, 4));
    assert!(game.on_battlefield(creature));
    reject(&mut game, activation);
    game.finish_cleanup();
    assert_eq!(stats(&game, centurion), (2, 2));
}

#[test]
fn furnace_strider_spends_its_two_oil_counters_on_exact_controlled_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let strider = put(&mut game, player, "Furnace Strider", Zone::Hand);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, strider, None);
    settle(&mut game);
    assert_eq!(game.counter_count(strider, CounterKind::Oil), 2);
    let activation = activate(strider, 0, Counters::of(CounterKind::Oil, 1));
    for (remaining, card) in [(1, ally), (0, strider)] {
        act(&mut game, activation.clone());
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
        finish_payment(&mut game);
        assert_eq!(game.counter_count(strider, CounterKind::Oil), remaining);
        assert!(!game.keywords(card).contains(Keywords::HASTE));
        settle(&mut game);
        assert!(game.keywords(card).contains(Keywords::HASTE));
    }
    reject(&mut game, activation);
    game.finish_cleanup();
    assert!(!game.keywords(ally).contains(Keywords::HASTE));
    assert!(!game.keywords(strider).contains(Keywords::HASTE));
}

#[test]
fn koth_finds_a_basic_mountain_counts_nonbasic_mountains_and_creates_its_emblem() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let koth = put(&mut game, player, "Koth, Fire of Resistance", Zone::Hand);
    cast(&mut game, koth, None);
    settle(&mut game);
    assert_eq!(game.counter_count(koth, CounterKind::Loyalty), 4);

    let mut search = game.clone();
    let mountain = put(&mut search, player, "Mountain", Zone::Library);
    let nonbasic = put(&mut search, player, "Sacred Foundry", Zone::Library);
    act(&mut search, activate(koth, 0, Counters::default()));
    finish_payment(&mut search);
    assert_eq!(search.counter_count(koth, CounterKind::Loyalty), 6);
    passes(&mut search);
    reject(&mut search, Action::ChooseSearch { card: nonbasic });
    act(&mut search, Action::ChooseSearch { card: mountain });
    if search.legal_actions().contains(&Action::FinishSearch) {
        act(&mut search, Action::FinishSearch);
    }
    settle(&mut search);
    assert_eq!(search.object_view(mountain).zone, Zone::Hand);
    assert_eq!(search.object_view(nonbasic).zone, Zone::Library);
    reject(&mut search, activate(koth, 0, Counters::default()));

    let mut damage = game.clone();
    put(&mut damage, player, "Mountain", Zone::Battlefield);
    put(&mut damage, player, "Sacred Foundry", Zone::Battlefield);
    put(&mut damage, player, "Forest", Zone::Battlefield);
    put(&mut damage, opponent, "Mountain", Zone::Battlefield);
    let giant = put(&mut damage, opponent, "Hill Giant", Zone::Battlefield);
    act(&mut damage, activate(koth, 1, Counters::default()));
    act(
        &mut damage,
        Action::ChooseTarget {
            target: Target::Card(giant),
        },
    );
    finish_payment(&mut damage);
    assert_eq!(damage.counter_count(koth, CounterKind::Loyalty), 1);
    settle(&mut damage);
    assert_eq!(damage.object_view(giant).damage, 2);

    reject(&mut game, activate(koth, 2, Counters::default()));
    game.add_counter(koth, CounterKind::Loyalty, 4);
    act(&mut game, activate(koth, 2, Counters::default()));
    finish_payment(&mut game);
    assert_eq!(game.counter_count(koth, CounterKind::Loyalty), 1);
    settle(&mut game);
    let mountain = put(&mut game, player, "Mountain", Zone::Hand);
    act(&mut game, Action::PlayLand { card: mountain });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 16);
}
