use super::*;
use crate::support::*;

#[test]
fn vigilance_haste_and_a_declared_attack_boost_only_other_present_allies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let dog = candidate(&mut game, player, "Alpine Watchdog", Zone::Battlefield);
    let hound = candidate(&mut game, player, "Bolt Hound", Zone::Hand);
    let pegasus = candidate(&mut game, player, "Concordia Pegasus", Zone::Battlefield);
    let dreadmaw = candidate(&mut game, player, "Colossal Dreadmaw", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, dog), (2, 2));
    assert_eq!(stats(&game, pegasus), (1, 3));
    assert_eq!(stats(&game, dreadmaw), (6, 6));
    assert!(game.keywords(pegasus).contains(Keywords::FLYING));
    assert!(game.keywords(dreadmaw).contains(Keywords::TRAMPLE));
    cast(&mut game, hound, None);
    settle(&mut game);
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: hound });
    act(&mut game, Action::Attack { card: dog });
    act(&mut game, Action::FinishAttackers);
    assert!(!game.object_view(dog).tapped);
    assert!(game.object_view(hound).tapped);
    settle(&mut game);
    assert_eq!(stats(&game, dog), (3, 2));
    assert_eq!(stats(&game, pegasus), (2, 3));
    assert_eq!(stats(&game, dreadmaw), (7, 6));
    assert_eq!(stats(&game, hound), (2, 2));
    assert_eq!(stats(&game, enemy), (2, 2));
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    advance_to(&mut game, |g| {
        g.state.active == player.other() && g.state.step == Step::Main1
    });
    assert_eq!(stats(&game, dog), (2, 2));
    assert_eq!(stats(&game, pegasus), (1, 3));
    assert_eq!(stats(&game, dreadmaw), (6, 6));
}

#[test]
fn chorister_can_pay_twice_and_lifelink_uses_each_sources_actual_damage() {
    let player = Player::P0;
    let mut game = scenario(player);
    let chorister = candidate(&mut game, player, "Anointed Chorister", Zone::Battlefield);
    let vampire = candidate(&mut game, player, "Blood Glutton", Zone::Battlefield);
    assert_eq!(stats(&game, vampire), (4, 3));
    for expected in [4, 7] {
        act(&mut game, announce_activation(chorister, 0));
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, chorister), (expected, expected));
        assert!(!game.object_view(chorister).tapped);
    }
    let packets = [(chorister, 7), (vampire, 4)].map(|(source, amount)| DamageEvent {
        source: game.damage_source(source),
        target: Target::Player(player.other()),
        amount,
        combat: false,
        preventable: true,
    });
    game.apply_damage_batch(&packets);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 11);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 11
    );
    advance_to(&mut game, |g| {
        g.state.active == player.other() && g.state.step == Step::Main1
    });
    assert_eq!(stats(&game, chorister), (1, 1));
}

#[test]
fn solidarity_counters_the_current_creatures_and_burn_bright_boosts_only_its_cohort() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let spell = candidate(&mut game, player, "Basri's Solidarity", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    for (card, expected) in [(first, 1), (second, 1), (foreign, 0), (land, 0)] {
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), expected);
    }
    let spell = candidate(&mut game, player, "Burn Bright", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, first), (5, 3));
    assert_eq!(stats(&game, second), (6, 4));
    assert_eq!(stats(&game, foreign), (2, 2));
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    advance_to(&mut game, |g| {
        g.state.active == player.other() && g.state.step == Step::Main1
    });
    assert_eq!(stats(&game, first), (3, 3));
    assert_eq!(stats(&game, second), (4, 4));
}

#[test]
fn the_charger_and_brute_each_pump_an_opposing_target_then_expire() {
    let player = Player::P0;
    for (name, printed, boost) in [
        ("Daybreak Charger", (3, 1), 2),
        ("Bone Pit Brute", (4, 5), 4),
    ] {
        let mut game = scenario(player);
        let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        let creature = candidate(&mut game, player, name, Zone::Hand);
        cast(&mut game, creature, None);
        pass_pair(&mut game);
        assert_eq!(stats(&game, creature), printed);
        if name == "Bone Pit Brute" {
            assert!(game.keywords(creature).contains(Keywords::MENACE));
        }
        reject(&mut game, target(land));
        act(&mut game, target(victim));
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(stats(&game, victim), (2 + boost, 2));
        advance_to(&mut game, |g| {
            g.state.active == player.other() && g.state.step == Step::Main1
        });
        assert_eq!(stats(&game, victim), (2, 2));
    }
}

#[test]
fn deathbloom_thallid_mints_a_green_saproling_only_after_death() {
    let player = Player::P0;
    let mut game = scenario(player);
    let thallid = candidate(&mut game, player, "Deathbloom Thallid", Zone::Battlefield);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    let count = game.state.objects.len();
    let mut exile = game.clone();
    exile.move_object(thallid, Zone::Exile);
    exile.prepare_triggers();
    settle(&mut exile);
    assert_eq!(exile.state.objects.len(), count);
    cast(&mut game, shock, Some(Target::Card(thallid)));
    settle(&mut game);
    assert_eq!(game.state.objects.len(), count + 1);
    let token = game.object_view(count as CardId);
    assert_eq!(token.controller, player);
    assert!(token.is_token() && token.has_subtype("Saproling"));
    assert_eq!((token.power, token.toughness, token.colors), (1, 1, 16));
}

#[test]
fn defiant_strike_draws_only_if_its_target_survives() {
    let player = Player::P0;
    let mut game = scenario(player);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let top = put(&mut game, player, "Island", Zone::Library);
    let spell = candidate(&mut game, player, "Defiant Strike", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    let mut stale = game.clone();
    stale.move_object(victim, Zone::Exile);
    settle(&mut stale);
    assert_eq!(stale.object_view(top).zone, Zone::Library);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert_eq!(stats(&game, victim), (3, 2));
}

#[test]
fn celestial_enforcer_requires_a_flyer_to_announce_and_magmutt_rejects_creatures() {
    let player = Player::P0;
    let mut game = scenario(player);
    let enforcer = candidate(&mut game, player, "Celestial Enforcer", Zone::Battlefield);
    let hound = candidate(&mut game, player, "Chandra's Magmutt", Zone::Battlefield);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(
        &mut game,
        player.other(),
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 3);
    reject(&mut game, announce_activation(enforcer, 0));
    let flyer = candidate(&mut game, player, "Concordia Pegasus", Zone::Battlefield);
    act(&mut game, announce_activation(enforcer, 0));
    act(&mut game, target(victim));
    finish_announcement(&mut game);
    assert!(game.object_view(enforcer).tapped);
    game.move_object(flyer, Zone::Graveyard);
    settle(&mut game);
    assert!(game.object_view(victim).tapped);

    act(&mut game, announce_activation(hound, 0));
    reject(&mut game, target(victim));
    let mut player_branch = game.clone();
    act(
        &mut player_branch,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    finish_announcement(&mut player_branch);
    settle(&mut player_branch);
    assert_eq!(
        player_branch.state.players[player.index()].life,
        STARTING_LIFE - 1
    );
    act(&mut game, target(walker));
    finish_announcement(&mut game);
    assert!(game.object_view(hound).tapped);
    settle(&mut game);
    assert_eq!(game.counter_count(walker, CounterKind::Loyalty), 2);
}

#[test]
fn azusa_adds_two_land_plays_only_while_available() {
    let player = Player::P0;
    let mut game = scenario(player);
    let lands = [Card::Forest, Card::Island, Card::Plains, Card::Mountain]
        .map(|card| spawn(&mut game, player, card, Zone::Hand));
    let azusa = candidate(&mut game, player, "Azusa, Lost but Seeking", Zone::Hand);
    act(&mut game, Action::PlayLand { card: lands[0] });
    reject(&mut game, Action::PlayLand { card: lands[1] });
    cast(&mut game, azusa, None);
    settle(&mut game);
    act(&mut game, Action::PlayLand { card: lands[1] });
    let mut removed = game.clone();
    removed.move_object(azusa, Zone::Exile);
    reject(&mut removed, Action::PlayLand { card: lands[2] });
    act(&mut game, Action::PlayLand { card: lands[2] });
    reject(&mut game, Action::PlayLand { card: lands[3] });
}
