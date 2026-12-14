use super::*;
use crate::support::*;

#[test]
fn adherent_requires_a_basri_planeswalker_both_at_combat_start_and_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = candidate(&mut game, player, "Adherent of Hope", Zone::Battlefield);
    let mut no_basri = game.clone();
    pass_pair(&mut no_basri);
    assert!(no_basri.state.stack.is_empty());
    let basri = candidate(&mut game, player, "Basri Ket", Zone::Battlefield);
    game.add_counter(basri, CounterKind::Loyalty, 3);
    let mut opposing = game.clone();
    opposing.change_controller(opposing.object_ref(basri), player.other());
    pass_pair(&mut opposing);
    assert!(opposing.state.stack.is_empty());

    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::BeginCombat);
    assert_eq!(game.state.stack.len(), 1);
    let mut removed = game.clone();
    removed.move_object(basri, Zone::Exile);
    settle(&mut removed);
    assert_eq!(removed.counter_count(creature, CounterKind::PlusOne), 0);
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
}

#[test]
fn alchemists_gift_and_feat_choose_at_resolution_after_their_stat_changes() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ours = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let gift = candidate(&mut game, player, "Alchemist's Gift", Zone::Hand);
    cast(&mut game, gift, Some(Target::Card(theirs)));
    assert!(game.observe(player.other()).keyword_choice.is_none());
    pass_pair(&mut game);
    assert_eq!(stats(&game, theirs), (3, 3));
    assert_eq!(game.actor(), Some(player));
    let mut lifelink = game.clone();
    act(&mut lifelink, Action::ChooseKeyword { index: 1 });
    settle(&mut lifelink);
    assert!(lifelink.keywords(theirs).contains(Keywords::LIFELINK));
    assert!(!lifelink.keywords(theirs).contains(Keywords::DEATHTOUCH));
    act(&mut game, Action::ChooseKeyword { index: 0 });
    settle(&mut game);
    assert!(game.keywords(theirs).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(theirs).contains(Keywords::LIFELINK));

    let feat = candidate(&mut game, player, "Feat of Resistance", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: feat });
    reject(&mut game, target(theirs));
    act(&mut game, target(ours));
    finish_announcement(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
    assert!(
        !game
            .keywords(ours)
            .contains(Keywords::protection_from_color(ChoiceColor::Red))
    );
    act(&mut game, Action::ChooseKeyword { index: 3 });
    settle(&mut game);
    assert!(
        game.keywords(ours)
            .contains(Keywords::protection_from_color(ChoiceColor::Red))
    );
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(&mut game, target(ours));
    act(&mut game, target(theirs));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(theirs).damage, 2);
    advance_to(&mut game, |g| {
        g.state.active == player.other() && g.state.step == Step::Main1
    });
    assert_eq!(stats(&game, theirs), (2, 2));
    assert!(!game.keywords(theirs).contains(Keywords::DEATHTOUCH));
    assert!(
        !game
            .keywords(ours)
            .contains(Keywords::protection_from_color(ChoiceColor::Red))
    );
    assert_eq!(game.counter_count(ours, CounterKind::PlusOne), 1);
}

#[test]
fn angelic_ascension_gives_the_white_flying_token_to_the_last_target_controller() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let walker = put(&mut game, player, "The Eternal Wanderer", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let spell = candidate(&mut game, player, "Angelic Ascension", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(walker)));
    game.change_controller(game.object_ref(walker), other);
    let count = game.state.objects.len();
    let mut illegal = game.clone();
    illegal.move_object(walker, Zone::Graveyard);
    settle(&mut illegal);
    assert_eq!(illegal.state.objects.len(), count);

    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Exile);
    assert_eq!(game.state.objects.len(), count + 1);
    let token = game.object_view(count as CardId);
    assert!(token.is_token() && token.has_subtype("Angel"));
    assert_eq!(
        (token.controller, token.power, token.toughness, token.colors),
        (other, 4, 4, 1)
    );
    assert!(token.keywords.contains(Keywords::FLYING));
}

#[test]
fn aven_gagglemaster_counts_its_own_flying_and_the_live_controlled_flock() {
    let player = Player::P0;
    let mut game = scenario(player);
    let flyer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    put(
        &mut game,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let bird = candidate(&mut game, player, "Aven Gagglemaster", Zone::Hand);
    cast(&mut game, bird, None);
    pass_pair(&mut game);
    assert_eq!(game.state.stack.len(), 1);
    let mut transferred = game.clone();
    transferred.change_controller(transferred.object_ref(flyer), player.other());
    settle(&mut transferred);
    assert_eq!(
        transferred.state.players[player.index()].life,
        STARTING_LIFE + 2
    );
    settle(&mut game);
    assert_eq!(stats(&game, bird), (4, 3));
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 4);
}

#[test]
fn baneslayer_is_protected_from_dragon_and_demon_sources() {
    let player = Player::P0;
    let mut game = scenario(player);
    let angel = candidate(&mut game, player, "Baneslayer Angel", Zone::Battlefield);
    let demon = put(
        &mut game,
        player.other(),
        "Archfiend of the Dross",
        Zone::Battlefield,
    );
    let dragon = put(
        &mut game,
        player.other(),
        "Shivan Dragon",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, angel), (5, 5));
    assert!(
        game.keywords(angel).contains(
            Keywords::FLYING
                .union(Keywords::FIRST_STRIKE)
                .union(Keywords::LIFELINK)
        )
    );
    let damage = [demon, dragon, bear].map(|source| DamageEvent {
        source: game.damage_source(source),
        target: Target::Card(angel),
        amount: 1,
        combat: false,
        preventable: true,
    });
    game.apply_damage_batch(&damage);
    game.advance_replacements(true);
    assert_eq!(game.object_view(angel).damage, 1);
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: angel });
    act(&mut game, Action::FinishAttackers);
    advance_to(&mut game, |g| g.state.pending == Pending::Blockers);
    for blocker in [demon, dragon, bear] {
        reject(
            &mut game,
            Action::Block {
                blocker,
                attacker: angel,
            },
        );
    }
}

#[test]
fn barrin_bounces_to_the_owner_and_draws_only_for_his_controllers_returned_permanent() {
    let player = Player::P0;
    for owner in [player, player.other()] {
        let mut game = scenario(player);
        let old_permanent = put(&mut game, owner, "Bear Cub", Zone::Battlefield);
        game.change_controller(game.object_ref(old_permanent), owner.other());
        let top = put(&mut game, player, "Island", Zone::Library);
        let barrin = candidate(&mut game, player, "Barrin, Tolarian Archmage", Zone::Hand);
        cast(&mut game, barrin, None);
        pass_pair(&mut game);
        reject(&mut game, target(barrin));
        let mut no_target = game.clone();
        act(&mut no_target, Action::FinishTargets);
        settle(&mut no_target);
        assert_eq!(no_target.object_view(old_permanent).zone, Zone::Battlefield);
        act(&mut game, target(old_permanent));
        finish_announcement(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(old_permanent).zone, Zone::Hand);
        assert_eq!(game.object_view(old_permanent).owner, owner);
        advance_to(&mut game, |g| g.state.step == Step::End);
        settle(&mut game);
        assert_eq!(
            game.object_view(top).zone,
            if owner == player {
                Zone::Hand
            } else {
                Zone::Library
            }
        );
    }
}

#[test]
fn acolyte_checks_other_controlled_targets_and_lieutenant_sees_simultaneous_deaths() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(other, CounterKind::PlusOne, 1);
    let acolyte = candidate(&mut game, player, "Basri's Acolyte", Zone::Hand);
    cast(&mut game, acolyte, None);
    pass_pair(&mut game);
    assert!(game.keywords(acolyte).contains(Keywords::LIFELINK));
    reject(&mut game, target(acolyte));
    reject(&mut game, target(other));
    let mut zero = game.clone();
    act(&mut zero, Action::FinishTargets);
    settle(&mut zero);
    assert_eq!(zero.counter_count(first, CounterKind::PlusOne), 0);
    act(&mut game, target(first));
    act(&mut game, target(second));
    finish_announcement(&mut game);
    settle(&mut game);
    for creature in [first, second] {
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    }

    let lieutenant = candidate(&mut game, player, "Basri's Lieutenant", Zone::Hand);
    cast(&mut game, lieutenant, None);
    pass_pair(&mut game);
    reject(&mut game, target(other));
    act(&mut game, target(lieutenant));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(lieutenant, CounterKind::PlusOne), 1);
    assert!(
        game.keywords(lieutenant)
            .contains(Keywords::VIGILANCE.union(Keywords::PROTECTION_MULTICOLORED))
    );
    let multicolored = put(&mut game, player.other(), "Boros Charm", Zone::Hand);
    let damage = DamageEvent {
        source: game.damage_source(multicolored),
        target: Target::Card(lieutenant),
        amount: 1,
        combat: false,
        preventable: true,
    };
    game.apply_damage_batch(&[damage]);
    game.advance_replacements(true);
    assert_eq!(game.object_view(lieutenant).damage, 0);

    let sweeper = put(&mut game, player, "Day of Judgment", Zone::Hand);
    cast(&mut game, sweeper, None);
    advance_to(&mut game, |g| {
        g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending == Pending::Priority
    });
    let knights: Vec<_> = (0..game.state.objects.len() as CardId)
        .map(|id| game.object_view(id))
        .filter(|o| o.zone == Zone::Battlefield && o.is_token())
        .collect();
    assert_eq!(knights.len(), 3);
    for knight in knights {
        assert_eq!(
            (
                knight.controller,
                knight.power,
                knight.toughness,
                knight.colors
            ),
            (player, 2, 2, 1)
        );
        assert!(knight.has_subtype("Knight") && knight.keywords.contains(Keywords::VIGILANCE));
    }
}

#[test]
fn burlfist_oak_only_grows_for_actual_own_draws_and_each_trigger_adds_two() {
    let player = Player::P0;
    let mut game = scenario(player);
    let oak = candidate(&mut game, player, "Burlfist Oak", Zone::Battlefield);
    let top = put(&mut game, player, "Island", Zone::Library);
    game.move_object(top, Zone::Hand);
    game.draw_many(player.other(), 1);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.draw_many(player, 2);
    game.prepare_triggers();
    advance_to(&mut game, |g| {
        g.state.stack.is_empty()
            && g.state.resolving.is_none()
            && g.state.pending == Pending::Priority
    });
    assert_eq!(stats(&game, oak), (6, 7));
    advance_to(&mut game, |g| {
        g.state.active == player.other() && g.state.step == Step::Main1
    });
    assert_eq!(stats(&game, oak), (2, 3));
}

#[test]
fn canopy_requires_a_block_and_its_real_combat_deaths_enable_caged_zombie() {
    let player = Player::P0;
    let mut game = scenario(player);
    let canopy = candidate(&mut game, player, "Canopy Stalker", Zone::Battlefield);
    let zombie = candidate(&mut game, player, "Caged Zombie", Zone::Battlefield);
    let blocker = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let swamps = [0, 1].map(|_| put(&mut game, player, "Swamp", Zone::Battlefield));
    let exiled = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.move_object(exiled, Zone::Exile);
    reject(&mut game, announce_activation(zombie, 0));
    advance_to(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: canopy });
    act(&mut game, Action::FinishAttackers);
    advance_to(&mut game, |g| g.state.pending == Pending::Blockers);
    reject(&mut game, Action::FinishBlockers);
    act(
        &mut game,
        Action::Block {
            blocker,
            attacker: canopy,
        },
    );
    act(&mut game, Action::FinishBlockers);
    advance_to(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.object_view(canopy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, STARTING_LIFE + 2);
    for card in swamps {
        act(&mut game, Action::TapMana { card });
    }
    act(&mut game, announce_activation(zombie, 0));
    finish_announcement(&mut game);
    assert!(game.object_view(zombie).tapped);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.other().index()].life,
        STARTING_LIFE - 2
    );
}

#[test]
fn eliminate_checks_permanent_mana_value_and_epitaph_golem_moves_only_own_exact_cards() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let walker = put(
        &mut game,
        other,
        "Kaito, Cunning Infiltrator",
        Zone::Battlefield,
    );
    let expensive = put(&mut game, other, "Hill Giant", Zone::Battlefield);
    game.add_counter(walker, CounterKind::Loyalty, 4);
    let spell = candidate(&mut game, player, "Eliminate", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(expensive));
    act(&mut game, target(walker));
    finish_announcement(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(walker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(expensive).zone, Zone::Battlefield);

    let golem = candidate(&mut game, player, "Epitaph Golem", Zone::Battlefield);
    let last_top = game.top_library_card(player).unwrap();
    act(&mut game, announce_activation(golem, 0));
    reject(&mut game, target(walker));
    act(&mut game, target(spell));
    finish_announcement(&mut game);
    let mut stale = game.clone();
    stale.move_object(spell, Zone::Exile);
    stale.move_object(spell, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.object_view(spell).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.first(),
        Some(&spell)
    );
    assert_eq!(game.top_library_card(player), Some(last_top));
}
