//! Actual Magic Origins black and red definitions and rules outcomes.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass(game: &mut Game) {
    act(game, Action::Pass);
}

fn order_trigger(game: &mut Game) {
    choose(game, |action| matches!(action, Action::PutTrigger { .. }));
}

fn until(game: &mut Game, reached: impl Fn(&Game) -> bool) {
    for _ in 0..80 {
        if reached(game) {
            return;
        }
        match &game.state.pending {
            Pending::Priority => pass(game),
            Pending::Blockers => act(game, Action::FinishBlockers),
            Pending::OrderTriggers { .. } => order_trigger(game),
            other => panic!("unexpected Origins scenario choice {other:?}"),
        }
    }
    panic!("Origins scenario did not reach its expected action");
}

fn declare(game: &mut Game, card: CardId) {
    until(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card });
    act(game, Action::FinishAttackers);
    until(game, |game| game.state.pending == Pending::Blockers);
}

fn fund(game: &mut Game, player: Player) {
    game.state.players[player.index()].mana = [8; 6];
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

#[test]
fn red_renown_uses_player_combat_and_each_card_keeps_its_additional_ability() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, power, keyword) in [
        ("Acolyte of the Inferno", 3, Keywords::NONE),
        ("Akroan Sergeant", 2, Keywords::FIRST_STRIKE),
        ("Goblin Glory Chaser", 1, Keywords::NONE),
        ("Scab-Clan Berserker", 2, Keywords::HASTE),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        assert_eq!(game.object_view(source).power, power);
        assert!(game.keywords(source).contains(keyword));
        assert!(!game.object_view(source).renowned);
        assert!(!game.keywords(source).contains(Keywords::MENACE));
        declare(&mut game, source);
        act(&mut game, Action::FinishBlockers);
        until(&mut game, |game| game.object_view(source).renowned);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            1,
            "{name}"
        );
        assert_eq!(life(&game, opponent), 20 - power);
        if name == "Akroan Sergeant" {
            assert_eq!(game.state.step, Step::FirstStrikeDamage);
        }
        if name == "Goblin Glory Chaser" {
            game.pay_counters(source, &Counters::of(CounterKind::PlusOne, 1));
            assert!(game.keywords(source).contains(Keywords::MENACE));
            game.move_object(source, Zone::Exile);
            game.move_object(source, Zone::Battlefield);
            assert!(!game.keywords(source).contains(Keywords::MENACE));
        }
    }
}

#[test]
fn acolyte_damages_each_exact_blocker_before_combat_damage() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Acolyte of the Inferno",
        Zone::Battlefield,
    );
    let left = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let right = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    declare(&mut game, source);
    for blocker in [left, right] {
        act(
            &mut game,
            Action::Block {
                attacker: source,
                blocker,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| game.state.pending == Pending::Priority);
    assert_eq!(game.state.stack.len(), 2);
    assert!(game.state.stack.iter().all(|item| item.targets.is_empty()));
    settle(&mut game);
    assert_eq!(game.object_view(left).zone, Zone::Graveyard);
    assert_eq!(game.object_view(right).damage, 2);
    assert!(!game.object_view(source).renowned);
}

#[test]
fn the_renowned_berserker_damages_the_opposing_caster_after_leaving() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Scab-Clan Berserker", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    declare(&mut game, source);
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| game.object_view(source).renowned);
    until(&mut game, |game| {
        game.actor() == Some(opponent) && game.state.pending == Pending::Priority
    });
    fund(&mut game, opponent);
    let murder = put(&mut game, opponent, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(source)));
    assert_eq!(game.state.stack.len(), 2);
    fund(&mut game, opponent);
    let second = put(&mut game, opponent, "Unsummon", Zone::Hand);
    cast(&mut game, second, Some(Target::Card(source)));
    // The second opposing spell triggers too. Once it bounces the source,
    // the first trigger still deals damage from the original permanent.
    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Hand);
    assert_eq!(life(&game, opponent), 14);
}

#[test]
fn ignition_deals_one_batch_from_the_creature_to_other_creatures_and_opponents() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let dealer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let friendly = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Chandra's Ignition", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(dealer)));
    let pump = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, pump, Some(Target::Card(dealer)));
    settle(&mut game);
    assert_eq!(game.object_view(dealer).damage, 0);
    for victim in [friendly, enemy] {
        assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
    }
    assert_eq!(life(&game, opponent), 16);
    assert_eq!(life(&game, player), 32);
    assert_eq!(
        game.state.players[player.index()].life_gain_events_this_turn,
        1
    );
}

#[test]
fn kothophed_counts_opposing_ownership_and_also_sees_lands_die() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let kothophed = put(
        &mut game,
        player,
        "Kothophed, Soul Hoarder",
        Zone::Battlefield,
    );
    assert!(game.keywords(kothophed).contains(Keywords::FLYING));
    let stolen = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let donated = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(stolen), player, None);
    game.record_control(game.object_ref(donated), opponent, None);
    for (name, target, expected) in [
        ("Murder", donated, 20),
        ("Murder", stolen, 19),
        ("Demolish", land, 18),
    ] {
        fund(&mut game, player);
        let before = game.hand_count(player);
        let removal = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, removal, Some(Target::Card(target)));
        let previous_life = life(&game, player);
        settle(&mut game);
        assert_eq!(life(&game, player), expected);
        assert_eq!(
            game.hand_count(player),
            before + (previous_life - expected) as usize
        );
    }
}

#[test]
fn tainted_remedy_turns_only_opposing_life_gain_into_actual_loss() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let enchantment = put(&mut game, player, "Tainted Remedy", Zone::Hand);
    cast(&mut game, enchantment, None);
    settle(&mut game);
    let own = put(&mut game, player, "Revitalize", Zone::Hand);
    cast(&mut game, own, None);
    settle(&mut game);
    pass(&mut game);
    let theirs = put(&mut game, opponent, "Revitalize", Zone::Hand);
    cast(&mut game, theirs, None);
    settle(&mut game);
    assert_eq!(life(&game, player), 23);
    assert_eq!(life(&game, opponent), 17);
    assert_eq!(
        game.state.players[opponent.index()].life_gain_events_this_turn,
        0
    );
    assert_eq!(game.state.players[opponent.index()].life_lost_this_turn, 3);
}

#[test]
fn exquisite_firecraft_checks_live_spell_mastery_when_countered() {
    let player = Player::P0;
    let opponent = player.other();
    for reach_mastery in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Shock", Zone::Graveyard);
        put(&mut game, player, "Forest", Zone::Graveyard);
        put(&mut game, opponent, "Divination", Zone::Graveyard);
        let spell = put(&mut game, player, "Exquisite Firecraft", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(opponent)));
        pass(&mut game);
        let counter = put(&mut game, opponent, "Counterspell", Zone::Hand);
        cast(&mut game, counter, Some(Target::Spell(spell)));
        if reach_mastery {
            pass(&mut game);
            let instant = put(&mut game, player, "Revitalize", Zone::Hand);
            cast(&mut game, instant, None);
        }
        settle(&mut game);
        assert_eq!(life(&game, opponent), if reach_mastery { 16 } else { 20 });
    }
}

fn activate(game: &mut Game, card: CardId, ability: u16, target: Option<Target>) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if let Some(target) = target {
        act(game, Action::ChooseTarget { target });
    }
    finish_activation(game);
}

fn finish_activation(game: &mut Game) {
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn chandra_uses_combat_damage_then_transforms_on_a_ping_and_keeps_all_loyalty_modes() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Chandra, Fire of Kaladesh",
        Zone::Battlefield,
    );
    let exact_front = game.object_ref(source);
    let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    declare(&mut game, source);
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| {
        game.state.step == Step::Main2 && game.actor() == Some(player)
    });
    assert_eq!(life(&game, opponent), 18);
    assert!(game.object_view(source).tapped);
    fund(&mut game, player);
    let nonred = put(&mut game, player, "Revitalize", Zone::Hand);
    cast(&mut game, nonred, None);
    settle(&mut game);
    assert!(game.object_view(source).tapped);
    let red = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, red, Some(Target::Player(opponent)));
    pass(&mut game);
    pass(&mut game);
    assert!(!game.object_view(source).tapped);
    assert_eq!(game.object_view(red).zone, Zone::Stack);
    settle(&mut game);
    activate(&mut game, source, 0, Some(Target::Player(opponent)));
    settle(&mut game);
    assert_eq!(game.object_view(source).name, "Chandra, Roaring Flame");
    assert_ne!(game.object_ref(source), exact_front);
    assert_eq!(game.counter_count(source, CounterKind::Loyalty), 4);
    assert_eq!(life(&game, opponent), 15);

    let mut plus = game.clone();
    activate(&mut plus, source, 0, Some(Target::Player(opponent)));
    settle(&mut plus);
    assert_eq!(life(&plus, opponent), 13);
    assert_eq!(plus.counter_count(source, CounterKind::Loyalty), 5);
    let mut minus = game.clone();
    activate(&mut minus, source, 1, Some(Target::Card(enemy)));
    settle(&mut minus);
    assert_eq!(minus.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(minus.counter_count(source, CounterKind::Loyalty), 2);

    game.add_counter(source, CounterKind::Loyalty, 3);
    activate(&mut game, source, 2, None);
    settle(&mut game);
    assert_eq!(life(&game, opponent), 9);
    let emblem = game
        .observe(opponent)
        .objects
        .into_iter()
        .find(|object| {
            object.zone == Zone::Command
                && object.card.name() == "@emblem/ori-chandra-roaring-flame"
        })
        .unwrap();
    assert_eq!(emblem.controller, opponent);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.state.active = opponent;
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(life(&game, opponent), 6);
}

#[test]
fn liliana_transforms_on_another_nontoken_death_and_her_back_modes_work() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let liliana = put(
        &mut game,
        player,
        "Liliana, Heretical Healer",
        Zone::Battlefield,
    );
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(liliana).contains(Keywords::LIFELINK));
    game.move_object(foe, Zone::Graveyard);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    game.move_object(ally, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(
        game.object_view(liliana).name,
        "Liliana, Defiant Necromancer"
    );
    assert_eq!(game.counter_count(liliana, CounterKind::Loyalty), 3);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let zombie = game.object_view(tokens[0]);
    assert_eq!((zombie.power, zombie.toughness, zombie.colors), (2, 2, 4));
    assert!(game.has_subtype(tokens[0], "Zombie"));

    let mut discard = game.clone();
    let own = put(&mut discard, player, "Forest", Zone::Hand);
    let theirs = put(&mut discard, opponent, "Island", Zone::Hand);
    activate(&mut discard, liliana, 0, None);
    pass(&mut discard);
    pass(&mut discard);
    act(&mut discard, Action::Discard { card: own });
    act(&mut discard, Action::Discard { card: theirs });
    settle(&mut discard);
    assert_eq!(discard.object_view(own).zone, Zone::Graveyard);
    assert_eq!(discard.object_view(theirs).zone, Zone::Graveyard);
    assert_eq!(discard.counter_count(liliana, CounterKind::Loyalty), 5);

    let mut reanimate = game.clone();
    act(
        &mut reanimate,
        Action::AnnounceActivate {
            card: liliana,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut reanimate,
        Action::ChooseSourceCounterAmount { amount: 1 },
    );
    act(
        &mut reanimate,
        Action::ChooseSourceCounterAmount { amount: 2 },
    );
    reject(
        &mut reanimate,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    act(
        &mut reanimate,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    finish_activation(&mut reanimate);
    settle(&mut reanimate);
    assert_eq!(reanimate.object_view(ally).zone, Zone::Battlefield);
    assert_eq!(reanimate.counter_count(liliana, CounterKind::Loyalty), 1);

    game.add_counter(liliana, CounterKind::Loyalty, 5);
    activate(&mut game, liliana, 2, None);
    settle(&mut game);
    assert!(game.observe(player).objects.iter().any(|object| {
        object.zone == Zone::Command
            && object.card.name() == "@emblem/ori-liliana-defiant-necromancer"
    }));
    let stolen = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.move_object(stolen, Zone::Graveyard);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(stolen).zone, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    let returned = game.object_view(stolen);
    assert_eq!(
        (returned.zone, returned.owner, returned.controller),
        (Zone::Battlefield, opponent, player)
    );
}

#[test]
fn erebos_remains_indestructible_until_an_opponent_has_a_creature_and_can_recur() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let titan = put(&mut game, player, "Erebos's Titan", Zone::Battlefield);
    put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert!(game.keywords(titan).contains(Keywords::INDESTRUCTIBLE));
    let rival = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert!(!game.keywords(titan).contains(Keywords::INDESTRUCTIBLE));
    game.move_object(titan, Zone::Graveyard);
    game.move_object(rival, Zone::Graveyard);
    let own = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    game.move_object(own, Zone::Exile);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    let discard = put(&mut game, player, "Swamp", Zone::Hand);
    let spell = put(&mut game, player, "Necromantic Summons", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(rival)));
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.object_view(rival).controller, player);
    pass(&mut game);
    pass(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    settle(&mut decline);
    assert_eq!(decline.object_view(titan).zone, Zone::Graveyard);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(titan).zone, Zone::Hand);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
}

#[test]
fn flameshadow_copies_a_departed_nontoken_and_exiles_the_copy_at_the_next_end_step() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Flameshadow Conjuring", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    let entrant = put(&mut game, player, "Bear Cub", Zone::Hand);
    fund(&mut game, player);
    cast(&mut game, entrant, None);
    pass(&mut game);
    pass(&mut game);
    let bounce = put(&mut game, player, "Unsummon", Zone::Hand);
    if game.actor() != Some(player) {
        pass(&mut game);
    }
    cast(&mut game, bounce, Some(Target::Card(entrant)));
    for _ in 0..4 {
        pass(&mut game);
    }
    assert_eq!(game.object_view(entrant).zone, Zone::Hand);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.controlled_token_ids(player).count(), 0);
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 1, 0, 0],
        },
    );
    settle(&mut game);
    let copies: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(copies.len(), 1);
    assert_eq!(game.object_view(copies[0]).name, "Bear Cub");
    assert!(game.keywords(copies[0]).contains(Keywords::HASTE));
    game.move_object(source, Zone::Graveyard);
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert!(!game.on_battlefield(copies[0]));
}

#[test]
fn moonglove_gives_deathtouch_and_the_dying_creatures_controller_loses_life() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    let trick = put(&mut game, player, "Touch of Moonglove", Zone::Hand);
    declare(&mut game, source);
    act(
        &mut game,
        Action::Block {
            attacker: source,
            blocker,
        },
    );
    act(&mut game, Action::FinishBlockers);
    assert_eq!(game.actor(), Some(player));
    fund(&mut game, player);
    cast(&mut game, trick, Some(Target::Card(source)));
    settle(&mut game);
    assert_eq!(game.object_view(source).power, 3);
    assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
    until(&mut game, |game| life(game, opponent) == 18);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn black_spell_mastery_regenerates_other_creatures_and_adds_counters_during_entry() {
    let player = Player::P0;
    let opponent = player.other();
    for mastery in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Shock", Zone::Graveyard);
        if mastery {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }
        let dead = put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
        let summons = put(&mut game, player, "Necromantic Summons", Zone::Hand);
        cast(&mut game, summons, Some(Target::Card(dead)));
        settle(&mut game);
        assert_eq!(game.object_view(dead).controller, player);
        assert_eq!(
            game.counter_count(dead, CounterKind::PlusOne),
            if mastery { 2 } else { 0 }
        );

        // The resolved Summons is a second card now. Remove it to restore
        // the original mastery boundary for the independent regeneration test.
        game.move_object(summons, Zone::Exile);
        let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        fund(&mut game, player);
        let dabbling = put(&mut game, player, "Dark Dabbling", Zone::Hand);
        cast(&mut game, dabbling, Some(Target::Card(target)));
        settle(&mut game);
        assert_eq!(game.hand_count(player), 1);
        let batch = [target, other, dead].map(|id| game.object_ref(id));
        game.destroy_objects_outcome(batch);
        assert!(game.on_battlefield(target));
        for own in [other, dead] {
            assert_eq!(game.on_battlefield(own), mastery);
        }
    }
}

#[test]
fn abbot_keeps_its_exact_exile_permission_after_departure_and_triggers_prowess() {
    let player = Player::P0;
    let mut game = scenario(player);
    let abbot = put(&mut game, player, "Abbot of Keral Keep", Zone::Hand);
    let top = put(&mut game, player, "Mountain", Zone::Library);
    let unrelated = put(&mut game, player, "Mountain", Zone::Exile);
    cast(&mut game, abbot, None);
    settle(&mut game);
    assert_eq!(game.object_view(top).zone, Zone::Exile);
    let burn = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, burn, Some(Target::Player(player.other())));
    settle(&mut game);
    assert_eq!(
        (
            game.object_view(abbot).power,
            game.object_view(abbot).toughness
        ),
        (3, 2)
    );
    game.move_object(abbot, Zone::Graveyard);
    reject(&mut game, Action::PlayLand { card: unrelated });
    let mut expired = game.clone();
    expired.finish_cleanup();
    assert!(expired.observe(player).exile_permissions.is_empty());
    act(&mut game, Action::PlayLand { card: top });
    assert_eq!(game.object_view(top).zone, Zone::Battlefield);
}

#[test]
fn blightcaster_offers_an_optional_debuff_before_an_enchantment_resolves() {
    let player = Player::P0;
    let mut game = scenario(player);
    let foe = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    put(&mut game, player, "Blightcaster", Zone::Battlefield);
    let enchantment = put(&mut game, player, "Glorious Anthem", Zone::Hand);
    cast(&mut game, enchantment, None);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(foe),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pass(&mut game);
    pass(&mut game);
    for accept in [false, true] {
        let mut branch = game.clone();
        act(&mut branch, Action::ChooseOptional { accept });
        assert_eq!(branch.object_view(enchantment).zone, Zone::Stack);
        settle(&mut branch);
        assert_eq!(
            branch.object_view(foe).zone,
            if accept {
                Zone::Graveyard
            } else {
                Zone::Battlefield
            }
        );
    }
}

fn choose_cost(game: &mut Game, id: CardId) {
    let object = game.object_ref(id);
    act(game, Action::ChooseAdditionalCost { object });
}

#[test]
fn insight_and_vortex_pay_a_land_discard_in_their_own_announcement() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let insight = put(&mut game, player, "Magmatic Insight", Zone::Hand);
    let nonland = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: insight });
    let land = put(&mut game, player, "Mountain", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: insight });
    let object = game.object_ref(nonland);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    choose_cost(&mut game, land);
    finish_activation(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.hand_count(player), 3);

    let vortex = put(&mut game, player, "Molten Vortex", Zone::Battlefield);
    let land = put(&mut game, player, "Island", Zone::Hand);
    activate(&mut game, vortex, 0, Some(Target::Player(opponent)));
    let object = game.object_ref(nonland);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    choose_cost(&mut game, land);
    finish_activation(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(life(&game, opponent), 18);
}

#[test]
fn pia_and_grid_use_exact_artifact_sacrifice_and_tap_costs() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let pia = put(&mut game, player, "Pia and Kiran Nalaar", Zone::Hand);
    let grid = put(&mut game, player, "Ghirapur Aether Grid", Zone::Battlefield);
    let gift = put(&mut game, player, "Mind Stone", Zone::Battlefield);
    let other = put(&mut game, opponent, "Mind Stone", Zone::Battlefield);
    cast(&mut game, pia, None);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 2);
    for &token in &tokens {
        let view = game.object_view(token);
        assert_eq!((view.power, view.toughness, view.colors), (1, 1, 0));
        assert!(game.keywords(token).contains(Keywords::FLYING));
        assert_eq!(
            game.current_kinds(token) & (ARTIFACT_KIND | CREATURE_KIND),
            ARTIFACT_KIND | CREATURE_KIND
        );
    }
    activate(&mut game, grid, 0, Some(Target::Player(opponent)));
    for wrong in [other, pia] {
        let object = game.object_ref(wrong);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    choose_cost(&mut game, tokens[0]);
    let object = game.object_ref(tokens[0]);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    choose_cost(&mut game, tokens[1]);
    finish_activation(&mut game);
    assert!(tokens.iter().all(|&token| game.object_view(token).tapped));
    settle(&mut game);
    assert_eq!(life(&game, opponent), 19);

    activate(&mut game, pia, 0, Some(Target::Player(opponent)));
    choose_cost(&mut game, gift);
    finish_activation(&mut game);
    assert_eq!(game.object_view(gift).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(life(&game, opponent), 17);
}

#[test]
fn removal_mastery_distinguishes_damage_amount_controller_damage_and_life_gain() {
    let player = Player::P0;
    let opponent = player.other();
    for mastery in [false, true] {
        for name in ["Fiery Impulse", "Ravaging Blaze", "Unholy Hunger"] {
            let mut game = scenario(player);
            put(&mut game, player, "Shock", Zone::Graveyard);
            if mastery {
                put(&mut game, player, "Divination", Zone::Graveyard);
            }
            let spell = put(&mut game, player, name, Zone::Hand);
            let threat = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
            if name == "Ravaging Blaze" {
                act(&mut game, Action::AnnounceCast { card: spell });
                act(&mut game, Action::ChooseX { value: 2 });
                act(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(threat),
                    },
                );
                pay(&mut game);
            } else {
                cast(&mut game, spell, Some(Target::Card(threat)));
            }
            settle(&mut game);
            if name == "Unholy Hunger" {
                assert_eq!(game.object_view(threat).zone, Zone::Graveyard);
                assert_eq!(life(&game, player), if mastery { 22 } else { 20 });
            } else if name == "Fiery Impulse" {
                assert_eq!(
                    game.object_view(threat).zone,
                    if mastery {
                        Zone::Graveyard
                    } else {
                        Zone::Battlefield
                    }
                );
                if !mastery {
                    assert_eq!(game.object_view(threat).damage, 2);
                }
            } else {
                assert_eq!(game.object_view(threat).damage, 2);
                assert_eq!(life(&game, opponent), if mastery { 18 } else { 20 });
            }
        }
    }
}

#[test]
fn enthralling_victor_untaps_its_legal_target_and_returns_control_in_cleanup() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let victor = put(&mut game, player, "Enthralling Victor", Zone::Hand);
    let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.state.objects[target as usize].tapped = true;
    let wrong = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast(&mut game, victor, None);
    pass(&mut game);
    pass(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wrong),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    finish_activation(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(target).controller, player);
    assert!(!game.object_view(target).tapped);
    assert!(game.keywords(target).contains(Keywords::HASTE));
    game.finish_cleanup();
    assert_eq!(game.object_view(target).controller, opponent);
    assert!(!game.keywords(target).contains(Keywords::HASTE));
}

#[test]
fn embermaw_adds_one_to_another_friendly_red_source_and_keeps_trample() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hellion = put(&mut game, player, "Embermaw Hellion", Zone::Battlefield);
    assert!(game.keywords(hellion).contains(Keywords::TRAMPLE));
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(opponent)));
    settle(&mut game);
    assert_eq!(life(&game, opponent), 17);
    declare(&mut game, hellion);
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| game.state.step == Step::EndCombat);
    assert_eq!(life(&game, opponent), 13);
}

#[test]
fn priest_creates_its_flying_demon_and_only_its_controller_loses_life_on_upkeep() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let priest = put(&mut game, player, "Priest of the Blood Rite", Zone::Hand);
    cast(&mut game, priest, None);
    settle(&mut game);
    let token = game.controlled_token_ids(player).next().unwrap();
    let demon = game.object_view(token);
    assert_eq!((demon.power, demon.toughness, demon.colors), (5, 5, 4));
    assert!(game.has_subtype(token, "Demon"));
    assert!(game.keywords(token).contains(Keywords::FLYING));
    for active in [opponent, player] {
        game.state.active = active;
        game.begin_step(Step::Upkeep);
        game.prepare_triggers();
        settle(&mut game);
        assert_eq!(life(&game, player), if active == player { 18 } else { 20 });
        assert_eq!(life(&game, opponent), 20);
    }
    game.move_object(priest, Zone::Graveyard);
    game.begin_step(Step::Upkeep);
    game.prepare_triggers();
    assert!(game.state.stack.is_empty());
    assert!(game.on_battlefield(token));
}

#[test]
fn consecrated_creature_can_sacrifice_two_others_and_regenerate_once() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bearer = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let aura = put(&mut game, player, "Consecrated by Blood", Zone::Hand);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    cast(&mut game, aura, Some(Target::Card(bearer)));
    settle(&mut game);
    let view = game.object_view(bearer);
    assert_eq!((view.power, view.toughness), (4, 4));
    assert!(game.keywords(bearer).contains(Keywords::FLYING));
    let grantor = game.object_ref(aura);
    act(
        &mut game,
        Action::AnnounceAttachedAbility {
            grantor,
            ability: 0,
        },
    );
    let object = game.object_ref(bearer);
    reject(&mut game, Action::ChooseAdditionalCost { object });
    choose_cost(&mut game, first);
    choose_cost(&mut game, second);
    finish_activation(&mut game);
    settle(&mut game);
    for cost in [first, second] {
        assert_eq!(game.object_view(cost).zone, Zone::Graveyard);
    }
    let target = game.object_ref(bearer);
    game.destroy_objects_outcome([target]);
    assert!(game.object_view(bearer).tapped);
    assert!(game.on_battlefield(bearer));
    game.destroy_objects_outcome([target]);
    assert_eq!(game.object_view(bearer).zone, Zone::Graveyard);
}

#[test]
fn dark_petition_finds_any_card_and_adds_black_mana_only_at_mastery() {
    let player = Player::P0;
    for mastery in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player, "Shock", Zone::Graveyard);
        if mastery {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }
        let prize = put(&mut game, player, "Hill Giant", Zone::Library);
        let spell = put(&mut game, player, "Dark Petition", Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 2, 0, 0, 3];
        cast(&mut game, spell, None);
        pass(&mut game);
        pass(&mut game);
        assert!(game.observe(player.other()).search_choice.is_none());
        act(&mut game, Action::ChooseSearch { card: prize });
        if game.legal_actions().contains(&Action::FinishSearch) {
            act(&mut game, Action::FinishSearch);
        }
        settle(&mut game);
        assert_eq!(game.object_view(prize).zone, Zone::Hand);
        assert_eq!(
            game.state.players[player.index()].mana[2],
            if mastery { 3 } else { 0 }
        );
    }
}

#[test]
fn despoiler_only_exiles_other_creature_cards_and_cannot_block_after_returning() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(&mut game, player, "Despoiler of Souls", Zone::Graveyard);
    let reference = game.object_ref(source);
    let opponent = player.other();
    let favor = put(&mut game, opponent, "Return the Favor", Zone::Hand);
    let first = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    let noncreature = put(&mut game, player, "Swamp", Zone::Graveyard);
    let announce = Action::AnnounceActivate {
        card: source,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce.clone());
    let second = put(&mut game, player, "Bear Cub", Zone::Graveyard);
    act(&mut game, announce);
    for wrong in [source, noncreature] {
        let object = game.object_ref(wrong);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    choose_cost(&mut game, first);
    choose_cost(&mut game, second);
    finish_activation(&mut game);
    for cost in [first, second] {
        assert_eq!(game.object_view(cost).zone, Zone::Exile);
    }
    let ability = game.state.stack.last().unwrap().id;
    pass(&mut game);
    act(&mut game, Action::AnnounceCast { card: favor });
    act(&mut game, Action::ChooseMode { mode: 0 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Stack(ability),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    pass(&mut game);
    pass(&mut game);
    let copy = game.state.stack.last().unwrap();
    assert!(copy.is_copy);
    assert_eq!(copy.controller, opponent);
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Graveyard);
    assert_eq!(game.object_ref(source), reference);
    assert_eq!(game.state.stack.last().unwrap().id, ability);

    settle(&mut game);
    assert_eq!(game.object_view(source).zone, Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::CANT_BLOCK));
}

#[test]
fn winnower_rejects_elves_and_equal_stats_even_if_equality_arises_in_response() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Gilt-Leaf Winnower", Zone::Hand);
    let valid = put(
        &mut game,
        opponent,
        "Goblin Glory Chaser",
        Zone::Battlefield,
    );
    game.state.objects[valid as usize].growth.power = 1;
    let equal = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    let elf = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    game.state.objects[elf as usize].growth.power = 1;
    cast(&mut game, source, None);
    pass(&mut game);
    pass(&mut game);
    assert!(game.keywords(source).contains(Keywords::MENACE));
    for wrong in [equal, elf] {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(wrong),
            },
        );
    }
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(valid),
        },
    );
    finish_activation(&mut game);
    let mut equalized = game.clone();
    equalized.state.objects[valid as usize].growth.toughness = 1;
    settle(&mut equalized);
    assert!(equalized.on_battlefield(valid));
    pass(&mut game);
    pass(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.object_view(valid).zone, Zone::Graveyard);
}

#[test]
fn gnarlroot_mana_only_funds_an_elf_and_its_other_ability_targets_an_attacking_elf() {
    let player = Player::P0;
    let mut game = scenario(player);
    let trapper = put(&mut game, player, "Gnarlroot Trapper", Zone::Battlefield);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Hand);
    let bird = put(&mut game, player, "Gilded Goose", Zone::Hand);
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: trapper,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
    let mut mana = game.clone();
    mana.state.players[player.index()].mana = [0; 6];
    choose(
        &mut mana,
        |action| matches!(action, Action::ActivateMana { card, ability: 0, .. } if *card == trapper),
    );
    finish_activation(&mut mana);
    assert_eq!(life(&mana, player), 19);
    reject(&mut mana, Action::AnnounceCast { card: bird });
    cast(&mut mana, elf, None);
    settle(&mut mana);
    assert!(mana.on_battlefield(elf));

    let combat_elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    until(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: combat_elf });
    act(&mut game, Action::FinishAttackers);
    activate(&mut game, trapper, 1, Some(Target::Card(combat_elf)));
    settle(&mut game);
    assert!(game.keywords(combat_elf).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(trapper).contains(Keywords::DEATHTOUCH));
}

#[test]
fn piledriver_counts_only_other_attacking_goblins_and_blue_cannot_block_it() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Goblin Piledriver", Zone::Battlefield);
    let attacking = put(&mut game, player, "Goblin Glory Chaser", Zone::Battlefield);
    let off_combat = put(&mut game, player, "Goblin Piker", Zone::Battlefield);
    let not_goblin = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blue = put(&mut game, opponent, "Spectral Sailor", Zone::Battlefield);
    until(&mut game, |game| game.state.pending == Pending::Attackers);
    for card in [source, attacking, not_goblin] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    until(&mut game, |game| game.state.pending == Pending::Blockers);
    assert_eq!(game.object_view(source).power, 3);
    assert!(!game.object_view(off_combat).tapped);
    reject(
        &mut game,
        Action::Block {
            attacker: source,
            blocker: blue,
        },
    );
    act(
        &mut game,
        Action::Block {
            attacker: attacking,
            blocker: blue,
        },
    );
}

#[test]
fn graveblade_marauder_distinguishes_its_hit_from_the_graveyard_life_loss() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let source = put(&mut game, player, "Graveblade Marauder", Zone::Battlefield);
    assert!(game.keywords(source).contains(Keywords::DEATHTOUCH));
    put(&mut game, player, "Bear Cub", Zone::Graveyard);
    put(&mut game, player, "Hill Giant", Zone::Graveyard);
    put(&mut game, player, "Shock", Zone::Graveyard);
    put(&mut game, opponent, "Grizzly Bears", Zone::Graveyard);
    declare(&mut game, source);
    act(&mut game, Action::FinishBlockers);
    until(&mut game, |game| life(game, opponent) == 17);
    assert_eq!(game.damage_dealt_this_turn(game.object_ref(source)), 1);
    assert_eq!(game.state.players[opponent.index()].life_lost_this_turn, 3);
}

#[test]
fn infinite_obliteration_can_leave_a_match_in_the_library_without_refunding_hand() {
    use rustmage_core::CardName;
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let matches = [Zone::Hand, Zone::Graveyard, Zone::Library]
        .map(|zone| put(&mut game, opponent, "Bear Cub", zone));
    let noncreature = put(&mut game, opponent, "Shock", Zone::Hand);
    let spell = put(&mut game, player, "Infinite Obliteration", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    pass(&mut game);
    pass(&mut game);
    let name = |value| Action::ChooseEntryValue {
        value: EntryChoiceValue::CardName(CardName::from_name(value).unwrap()),
    };
    reject(&mut game, name("Shock"));
    act(&mut game, name("Bear Cub"));
    assert!(game.observe(opponent).effect_choice.is_none());
    for &card in &matches[..2] {
        let object = game.object_ref(card);
        act(&mut game, Action::SelectResolutionExile { object });
    }
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(
        matches.map(|id| game.object_view(id).zone),
        [Zone::Exile, Zone::Exile, Zone::Library]
    );
    assert_eq!(game.object_view(noncreature).zone, Zone::Hand);
    assert_eq!(game.hand_count(opponent), 1);
}

#[test]
fn nightmare_and_revenant_apply_their_distinct_characteristic_definitions_in_all_zones() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let nightmare = put(&mut game, player, "Nightmare", Zone::Hand);
    let revenant = put(&mut game, player, "Revenant", Zone::Hand);
    let swamp = put(&mut game, player, "Swamp", Zone::Battlefield);
    put(&mut game, player, "Blood Crypt", Zone::Battlefield);
    put(&mut game, opponent, "Swamp", Zone::Battlefield);
    let dead = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    put(&mut game, player, "Shock", Zone::Graveyard);
    put(&mut game, opponent, "Hill Giant", Zone::Graveyard);
    assert_eq!(
        (
            game.object_view(nightmare).power,
            game.object_view(revenant).power
        ),
        (2, 1)
    );
    cast(&mut game, nightmare, None);
    settle(&mut game);
    fund(&mut game, player);
    cast(&mut game, revenant, None);
    settle(&mut game);
    assert!(game.keywords(nightmare).contains(Keywords::FLYING));
    assert!(game.keywords(revenant).contains(Keywords::FLYING));
    assert_eq!(
        (
            game.object_view(nightmare).toughness,
            game.object_view(revenant).toughness
        ),
        (2, 1)
    );
    game.record_control(game.object_ref(swamp), opponent, None);
    assert_eq!(game.object_view(nightmare).power, 1);
    game.move_object(dead, Zone::Exile);
    game.state_based_actions();
    assert_eq!(game.object_view(revenant).zone, Zone::Graveyard);
    assert_eq!(game.object_view(revenant).power, 1);
}

#[test]
fn nightsnare_reveals_and_offers_one_nonland_or_two_opponent_chosen_discards() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Nightsnare", Zone::Hand);
    let nonland = put(&mut game, opponent, "Bear Cub", Zone::Hand);
    let lands = ["Forest", "Mountain"].map(|name| put(&mut game, opponent, name, Zone::Hand));
    cast(&mut game, spell, Some(Target::Player(opponent)));
    pass(&mut game);
    pass(&mut game);
    let object = game.object_ref(lands[0]);
    assert!(game.observe(player).known_hand.contains(&object));
    reject(
        &mut game,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    let mut choose_one = game.clone();
    let object = game.object_ref(nonland);
    act(
        &mut choose_one,
        Action::ChooseHandCard {
            object: Some(object),
        },
    );
    settle(&mut choose_one);
    assert_eq!(choose_one.hand_count(opponent), 2);
    assert_eq!(choose_one.object_view(nonland).zone, Zone::Graveyard);

    act(&mut game, Action::ChooseHandCard { object: None });
    assert_eq!(game.actor(), Some(opponent));
    for card in lands {
        act(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    assert_eq!(game.hand_count(opponent), 1);
    assert_eq!(game.object_view(nonland).zone, Zone::Hand);
}

#[test]
fn shadows_scries_for_any_creature_and_only_activates_with_four_creature_cards() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let shadows = put(&mut game, player, "Shadows of the Past", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut game, player, "Bear Cub", Zone::Graveyard);
    }
    let announce = Action::AnnounceActivate {
        card: shadows,
        ability: 0,
        counter_payment: Counters::default(),
    };
    reject(&mut game, announce);
    let victim = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let top = put(&mut game, player, "Swamp", Zone::Library);
    game.move_object(victim, Zone::Graveyard);
    game.prepare_triggers();
    pass(&mut game);
    pass(&mut game);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    let fourth = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
    activate(&mut game, shadows, 0, None);
    game.move_object(fourth, Zone::Exile);
    settle(&mut game);
    assert_eq!(life(&game, player), 22);
    assert_eq!(life(&game, opponent), 18);
}

#[test]
fn tormented_thoughts_uses_paid_sacrifice_power_including_a_temporary_pump() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Tormented Thoughts", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let pump = put(&mut game, player, "Giant Growth", Zone::Hand);
    let discarded: Vec<_> = (0..5)
        .map(|_| put(&mut game, opponent, "Forest", Zone::Hand))
        .collect();
    let kept = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, pump, Some(Target::Card(creature)));
    settle(&mut game);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    choose_cost(&mut game, creature);
    finish_activation(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    pass(&mut game);
    pass(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    for card in discarded {
        act(&mut game, Action::Discard { card });
    }
    settle(&mut game);
    assert_eq!(game.hand_count(opponent), 1);
    assert_eq!(game.object_view(kept).zone, Zone::Hand);
}
