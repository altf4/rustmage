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

fn declare_attackers(game: &mut Game, attackers: &[CardId]) {
    begin_attacks(game);
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    passes(game);
}

fn finish_queued_triggers(game: &mut Game) {
    for _ in 0..24 {
        if let Some(order) = game
            .legal_actions()
            .into_iter()
            .find(|action| matches!(action, Action::PutTrigger { .. }))
        {
            act(game, order);
        } else if !game.state.stack.is_empty() {
            act(game, Action::Pass);
        } else {
            return;
        }
    }
    panic!("queued triggers did not finish");
}

#[test]
fn origins_renown_creatures_receive_their_printed_counters_once() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, amount, vigilance) in [
        ("Citadel Castellan", 2, true),
        ("Honored Hierarch", 1, false),
        ("Outland Colossus", 6, false),
        ("Pharika's Disciple", 1, false),
        ("Rhox Maulers", 2, false),
        ("Undercity Troll", 1, false),
        ("Valeron Wardens", 2, false),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Battlefield);
        put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let mana_actions = |game: &Game| {
            game.legal_actions()
                .into_iter()
                .filter(|action| matches!(action, Action::TapGrantedMana { card, grantor, .. } if *card == creature && grantor.card == creature))
                .collect::<Vec<_>>()
        };
        assert!(mana_actions(&game).is_empty());
        assert!(!game.object_view(creature).renowned);
        let power = stats(&game, creature).0;
        declare_attackers(&mut game, &[creature]);
        assert_eq!(game.object_view(creature).tapped, !vigilance, "{name}");
        act(&mut game, Action::FinishBlockers);
        passes(&mut game);
        finish_queued_triggers(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 20 - power);
        assert_eq!(
            game.counter_count(creature, CounterKind::PlusOne),
            amount,
            "{name}"
        );
        assert!(game.object_view(creature).renowned, "{name}");
        passes(&mut game);
        passes(&mut game);
        // A later combat in the fixture starts with this creature untapped.
        game.state.objects[creature as usize].tapped = false;
        if name == "Honored Hierarch" {
            assert!(game.keywords(creature).contains(Keywords::VIGILANCE));
            let mut no_counters = game.clone();
            no_counters.pay_counters(creature, &Counters::of(CounterKind::PlusOne, 1));
            let actions = mana_actions(&no_counters);
            assert_eq!(actions.len(), 5);
            for action in actions {
                let mut funded = no_counters.clone();
                funded.state.players[player.index()].mana = [0; 6];
                act(&mut funded, action);
                assert_eq!(
                    funded.state.players[player.index()]
                        .mana
                        .iter()
                        .sum::<u32>(),
                    1
                );
                assert_eq!(funded.state.players[player.index()].mana[5], 0);
                assert!(funded.object_view(creature).tapped);
            }
            no_counters.move_object(creature, Zone::Exile);
            no_counters.move_object(creature, Zone::Battlefield);
            assert!(!no_counters.object_view(creature).renowned);
            assert!(!no_counters.keywords(creature).contains(Keywords::VIGILANCE));
        }
        declare_attackers(&mut game, &[creature]);
        assert_eq!(
            game.object_view(creature).tapped,
            !(vigilance || name == "Honored Hierarch")
        );
        act(&mut game, Action::FinishBlockers);
        passes(&mut game);
        finish_queued_triggers(&mut game);
        assert_eq!(
            game.counter_count(creature, CounterKind::PlusOne),
            amount,
            "{name}"
        );
    }
}

#[test]
fn renown_combat_respects_colossus_block_cap_deathtouch_and_trample() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, blocker_name, excess, counters) in [
        ("Outland Colossus", "Bear Cub", 0, 0),
        ("Pharika's Disciple", "Giant Spider", 0, 0),
        ("Rhox Maulers", "Bear Cub", 2, 2),
    ] {
        let mut game = scenario(player);
        let attacker = put(&mut game, player, name, Zone::Battlefield);
        let blocker = put(&mut game, opponent, blocker_name, Zone::Battlefield);
        let spare = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        declare_attackers(&mut game, &[attacker]);
        act(&mut game, Action::Block { blocker, attacker });
        if name == "Outland Colossus" {
            reject(
                &mut game,
                Action::Block {
                    blocker: spare,
                    attacker,
                },
            );
        }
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
        finish_queued_triggers(&mut game);
        assert_eq!(game.object_view(blocker).zone, Zone::Graveyard, "{name}");
        assert_eq!(
            game.state.players[opponent.index()].life,
            20 - excess,
            "{name}"
        );
        assert_eq!(game.counter_count(attacker, CounterKind::PlusOne), counters);
        assert_eq!(game.object_view(attacker).renowned, counters != 0);
    }
}

#[test]
fn valerons_wardens_draws_for_itself_and_another_creature_even_with_solemnity() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let wardens = put(&mut game, player, "Valeron Wardens", Zone::Battlefield);
    let scout = put(&mut game, player, "Citadel Castellan", Zone::Battlefield);
    put(&mut game, opponent, "Solemnity", Zone::Battlefield);
    put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let first = put(&mut game, player, "Island", Zone::Library);
    let second = put(&mut game, player, "Mountain", Zone::Library);
    declare_attackers(&mut game, &[wardens, scout]);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    finish_queued_triggers(&mut game);
    for card in [wardens, scout] {
        assert!(game.object_view(card).renowned);
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 0);
    }
    assert_eq!(game.hand_count(player), 2);
    for card in [first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn undercity_troll_regenerates_in_response_without_losing_renown() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let troll = put(&mut game, player, "Undercity Troll", Zone::Battlefield);
    put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let destroy = put(&mut game, opponent, "Murder", Zone::Hand);
    declare_attackers(&mut game, &[troll]);
    act(&mut game, Action::FinishBlockers);
    passes(&mut game);
    finish_queued_triggers(&mut game);
    assert!(game.object_view(troll).renowned);
    game.state.objects[troll as usize].tapped = false;
    game.state.objects[troll as usize].damage = 1;
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 2];
    game.state.players[opponent.index()].mana = [0, 0, 3, 0, 0, 0];
    act(&mut game, Action::Pass);
    cast(&mut game, destroy, Some(Target::Card(troll)));
    act(&mut game, Action::Pass);
    let activate = Action::AnnounceActivate {
        card: troll,
        ability: 0,
        counter_payment: Counters::default(),
    };
    act(&mut game, activate);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(stats(&game, troll), (3, 3));
    assert!(game.object_view(troll).renowned && game.object_view(troll).tapped);
    assert_eq!(game.object_view(troll).damage, 0);
}

fn clear_library(game: &mut Game, player: Player) {
    for card in game.state.players[player.index()]
        .library
        .clone()
        .iter()
        .copied()
    {
        game.move_object(card, Zone::Exile);
    }
}

#[test]
fn animists_awakening_reveals_the_paid_x_and_untaps_only_with_spell_mastery() {
    let player = Player::P1;
    let opponent = player.other();
    for (mastery, value) in [(false, 4), (true, 4), (true, 0)] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        let existing = put(&mut game, player, "Island", Zone::Battlefield);
        game.state.objects[existing as usize].tapped = true;
        put(&mut game, player, "Opt", Zone::Graveyard);
        put(&mut game, opponent, "Opt", Zone::Graveyard);
        if mastery {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }
        let [below, forest, beast, mountain, spell] =
            ["Swamp", "Forest", "Bear Cub", "Mountain", "Giant Growth"]
                .map(|name| put(&mut game, player, name, Zone::Library));
        let awakening = put(&mut game, player, "Animist's Awakening", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: awakening });
        act(&mut game, Action::ChooseX { value });
        pay(&mut game);
        let raw = game.snapshot();
        settle(&mut game);
        let expected = game.snapshot();
        game.restore(&raw).unwrap();
        settle(&mut game);
        assert_eq!(game.snapshot(), expected);
        assert!(game.object_view(existing).tapped);
        let reveals = game.observe(opponent).zone_reveals;
        let library = &game.state.players[player.index()].library;
        if value == 0 {
            assert!(reveals.is_empty());
            assert_eq!(library.as_slice(), &[below, forest, beast, mountain, spell]);
        } else {
            assert_eq!(reveals.len(), 4);
            for card in [forest, mountain] {
                assert_eq!(game.object_view(card).zone, Zone::Battlefield);
                assert_eq!(game.object_view(card).tapped, !mastery);
            }
            assert_eq!(library.last(), Some(&below));
            assert!(library.contains(&beast) && library.contains(&spell));
            assert_eq!(library.len(), 3);
        }
    }
}

#[test]
fn gaeas_revenge_survives_cancel_and_rejects_both_players_nongreen_sources() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let elemental = put(&mut game, player, "Gaea's Revenge", Zone::Hand);
    let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Battlefield);
    let bear = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, elemental, None);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(elemental)));
    settle(&mut game);
    assert_eq!(stats(&game, elemental), (8, 5));
    let choice = Action::ChooseTarget {
        target: Target::Card(elemental),
    };
    let mut own = game.clone();
    act(
        &mut own,
        Action::AnnounceActivate {
            card: boots,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(&mut own, choice.clone());
    choose_target(&mut own, Target::Card(bear));
    let mut enemy = game.clone();
    act(&mut enemy, Action::Pass);
    act(&mut enemy, Action::AnnounceCast { card: shock });
    reject(&mut enemy, choice);
    cast(&mut game, growth, Some(Target::Card(elemental)));
    settle(&mut game);
    assert_eq!(stats(&game, elemental), (11, 8));
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: elemental });
}

#[test]
fn nissas_revelation_scries_five_and_uses_the_revealed_incarnates_exact_stats() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, draw, life) in [
        ("Zendikar Incarnate", 3, 24),
        ("Ornithopter", 0, 22),
        ("Forest", 0, 20),
    ] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        for _ in 0..3 {
            put(&mut game, player, "Forest", Zone::Battlefield);
        }
        let chosen = put(&mut game, player, name, Zone::Library);
        let rest = ["Forest", "Island", "Mountain", "Swamp"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        let revelation = put(&mut game, player, "Nissa's Revelation", Zone::Hand);
        cast(&mut game, revelation, None);
        passes(&mut game);
        assert!(game.observe(opponent).zone_reveals.is_empty());
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: chosen,
                destination: LibraryDestination::Top,
            },
        );
        for card in rest {
            act(
                &mut game,
                Action::ArrangeLibrary {
                    card,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        settle(&mut game);
        let public = game.observe(opponent);
        assert_eq!(public.zone_reveals.len(), 1);
        assert_eq!(public.zone_reveals[0].card, game.object_view(chosen).card);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            draw
        );
        assert_eq!(game.state.players[player.index()].life, life);
        assert_eq!(
            game.object_view(chosen).zone,
            if draw == 0 { Zone::Library } else { Zone::Hand }
        );
    }
}

#[test]
fn the_great_aurora_returns_stolen_property_and_stages_both_private_land_choices() {
    let active = Player::P0;
    let other = active.other();
    let mut game = scenario(active);
    for player in [active, other] {
        clear_library(&mut game, player);
    }
    let stolen = put(&mut game, active, "Forest", Zone::Battlefield);
    let token = spawn(&mut game, active, Card::DrakeToken, Zone::Battlefield);
    let mountain = put(&mut game, active, "Mountain", Zone::Hand);
    let extra = put(&mut game, active, "Swamp", Zone::Library);
    let grave = put(&mut game, active, "Bear Cub", Zone::Graveyard);
    let island = put(&mut game, other, "Island", Zone::Battlefield);
    let shock = put(&mut game, other, "Shock", Zone::Hand);
    let aurora = put(&mut game, active, "The Great Aurora", Zone::Hand);
    game.change_controller(game.object_ref(stolen), other);
    cast(&mut game, aurora, None);
    passes(&mut game);
    assert_eq!(game.actor(), Some(active));
    assert_eq!(game.hand_count(active), 3);
    assert_eq!(game.hand_count(other), 2);
    assert_eq!(game.object_view(grave).zone, Zone::Graveyard);
    assert_ne!(game.object_view(token).zone, Zone::Hand);
    assert_eq!(game.object_view(stolen).controller, active);
    for card in [stolen, mountain, extra, island, shock] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
    let stolen_ref = game.object_ref(stolen);
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(stolen_ref),
        },
    );
    act(&mut game, Action::ChooseHandCard { object: None });
    assert_eq!(game.actor(), Some(other));
    assert_eq!(game.object_view(stolen).zone, Zone::Hand);
    let island_ref = game.object_ref(island);
    let shock_ref = game.object_ref(shock);
    reject(
        &mut game,
        Action::ChooseHandCard {
            object: Some(shock_ref),
        },
    );
    act(
        &mut game,
        Action::ChooseHandCard {
            object: Some(island_ref),
        },
    );
    act(&mut game, Action::ChooseHandCard { object: None });
    settle(&mut game);
    assert_eq!(game.object_view(aurora).zone, Zone::Exile);
    assert_eq!(game.object_view(stolen).zone, Zone::Battlefield);
    assert_eq!(game.object_view(island).zone, Zone::Battlefield);
    assert_eq!(game.object_view(mountain).zone, Zone::Hand);
}

#[test]
fn woodland_bellower_may_decline_or_search_only_private_nonlegendary_green_creatures() {
    let player = Player::P1;
    let mut game = scenario(player);
    let [elf, x_creature, legendary, pricey, wrong_color, wrong_kind] = [
        "Llanowar Elves",
        "Wildwood Scourge",
        "Kinnan, Bonder Prodigy",
        "Colossal Dreadmaw",
        "Goblin Piker",
        "Giant Growth",
    ]
    .map(|name| put(&mut game, player, name, Zone::Library));
    let bellower = put(&mut game, player, "Woodland Bellower", Zone::Hand);
    cast(&mut game, bellower, None);
    passes(&mut game);
    passes(&mut game);
    let mut decline = game.clone();
    let unsearched = decline.state.players[player.index()].library.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert_eq!(decline.state.players[player.index()].library, unsearched);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert!(game.observe(player).search_choice.is_some());
    assert!(game.observe(player.other()).search_choice.is_none());
    assert!(
        game.legal_actions()
            .contains(&Action::ChooseSearch { card: x_creature })
    );
    for card in [legendary, pricey, wrong_color, wrong_kind] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: elf });
    act(&mut game, Action::FinishSearch);
    settle(&mut game);
    assert_eq!(game.object_view(elf).zone, Zone::Battlefield);
    assert!(!game.object_view(elf).tapped);
}

fn activate_ability(game: &mut Game, card: CardId, ability: u16) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn nissa_searches_basic_forest_and_checks_seven_lands_at_entry_and_resolution() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let nissa = put(&mut game, player, "Nissa, Vastwood Seer", Zone::Hand);
    let forest = put(&mut game, player, "Forest", Zone::Library);
    let nonbasic = put(&mut game, player, "Breeding Pool", Zone::Library);
    let island = put(&mut game, player, "Island", Zone::Library);
    let lands = [
        "Forest", "Forest", "Forest", "Forest", "Mountain", "Mountain",
    ]
    .map(|name| put(&mut game, player, name, Zone::Battlefield));
    cast(&mut game, nissa, None);
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    for card in [nonbasic, island] {
        reject(&mut game, Action::ChooseSearch { card });
    }
    act(&mut game, Action::ChooseSearch { card: forest });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(forest).zone, Zone::Hand);
    assert!(
        game.observe(opponent)
            .known_hand
            .contains(&game.object_ref(forest))
    );
    let front = game.object_ref(nissa);
    let mut six = game.clone();
    six.move_object(lands[0], Zone::Exile);
    act(&mut six, Action::PlayLand { card: forest });
    assert!(six.state.stack.is_empty());
    assert_eq!(six.object_ref(nissa), front);
    act(&mut game, Action::PlayLand { card: forest });
    let mut loses_seventh = game.clone();
    loses_seventh.move_object(lands[0], Zone::Exile);
    settle(&mut loses_seventh);
    assert_eq!(loses_seventh.object_ref(nissa), front);
    settle(&mut game);
    assert_ne!(game.object_ref(nissa), front);
    assert_eq!(game.object_view(nissa).name, "Nissa, Sage Animist");
    assert_eq!(game.counter_count(nissa, CounterKind::Loyalty), 3);

    let mut stolen = scenario(player);
    let front = put(
        &mut stolen,
        opponent,
        "Nissa, Vastwood Seer",
        Zone::Battlefield,
    );
    stolen.change_controller(stolen.object_ref(front), player);
    for _ in 0..6 {
        put(&mut stolen, player, "Forest", Zone::Battlefield);
    }
    let seventh = put(&mut stolen, player, "Mountain", Zone::Hand);
    act(&mut stolen, Action::PlayLand { card: seventh });
    settle(&mut stolen);
    assert_eq!(stolen.object_view(front).controller, opponent);
    assert_eq!(stolen.object_view(front).name, "Nissa, Sage Animist");
}

#[test]
fn sage_animist_reveals_makes_legendary_ashaya_and_permanently_animates_lands() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let nissa = put(&mut game, player, "Nissa, Vastwood Seer", Zone::Battlefield);
    for _ in 0..6 {
        put(&mut game, player, "Forest", Zone::Battlefield);
    }
    let seventh = put(&mut game, player, "Mountain", Zone::Hand);
    act(&mut game, Action::PlayLand { card: seventh });
    settle(&mut game);
    assert_eq!(game.object_view(nissa).name, "Nissa, Sage Animist");

    for (name, destination) in [("Forest", Zone::Battlefield), ("Bear Cub", Zone::Hand)] {
        let mut branch = game.clone();
        let top = put(&mut branch, player, name, Zone::Library);
        activate_ability(&mut branch, nissa, 0);
        settle(&mut branch);
        assert_eq!(branch.counter_count(nissa, CounterKind::Loyalty), 4);
        assert_eq!(branch.object_view(top).zone, destination);
        assert!(
            branch
                .observe(opponent)
                .zone_reveals
                .iter()
                .any(|reveal| reveal.from == Zone::Library
                    && reveal.card == branch.object_view(top).card)
        );
        assert_eq!(
            branch.state.players[player.index()].cards_drawn_this_turn,
            0
        );
    }

    let mut token = game.clone();
    let factory = Card::from_catalogue_id(18868);
    let prior = spawn(&mut token, player, factory, Zone::Battlefield);
    let prior_ref = token.object_ref(prior);
    activate_ability(&mut token, nissa, 1);
    passes(&mut token);
    let ashaya = token
        .controlled_token_ids(player)
        .find(|&id| id != prior)
        .unwrap();
    let view = token.object_view(ashaya);
    assert_eq!(view.name, "Ashaya, the Awoken World");
    assert_eq!(view.card, factory);
    assert!(view.is_legendary() && view.has_subtype("Elemental"));
    assert_eq!(view.colors, colors::GREEN);
    assert_eq!(stats(&token, ashaya), (4, 4));
    act(&mut token, Action::KeepLegend { object: prior_ref });
    assert_eq!(
        token.controlled_token_ids(player).collect::<Vec<_>>(),
        vec![prior]
    );
    assert_eq!(token.counter_count(nissa, CounterKind::Loyalty), 1);

    let island = put(&mut game, opponent, "Island", Zone::Battlefield);
    let nonland = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    for card in [seventh, island] {
        game.state.objects[card as usize].tapped = true;
    }
    game.add_counter(nissa, CounterKind::Loyalty, 4);
    activate_ability(&mut game, nissa, 2);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(nonland),
        },
    );
    for card in [seventh, island] {
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    act(&mut game, Action::FinishTargets);
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    game.finish_cleanup();
    for (card, subtype) in [(seventh, "Mountain"), (island, "Island")] {
        assert_eq!(stats(&game, card), (6, 6));
        assert!(game.has_subtype(card, "Elemental") && game.has_subtype(card, subtype));
        assert_eq!(
            game.object_view(card).kinds & (LAND_KIND | CREATURE_KIND),
            LAND_KIND | CREATURE_KIND
        );
        assert!(!game.object_view(card).tapped);
        assert!(!game.keywords(card).contains(Keywords::HASTE));
    }
}

#[test]
fn zendikars_roil_creates_one_exact_elemental_for_each_land_in_a_batch() {
    let player = Player::P0;
    let mut game = scenario(player);
    clear_library(&mut game, player);
    put(&mut game, player, "Mountain", Zone::Library);
    put(&mut game, player, "Forest", Zone::Library);
    let roil = put(&mut game, player, "Zendikar's Roil", Zone::Hand);
    let awakening = put(&mut game, player, "Animist's Awakening", Zone::Hand);
    cast(&mut game, roil, None);
    settle(&mut game);
    act(&mut game, Action::AnnounceCast { card: awakening });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    passes(&mut game);
    finish_queued_triggers(&mut game);
    let tokens = game.controlled_token_ids(player).collect::<Vec<_>>();
    assert_eq!(tokens.len(), 2);
    for card in tokens {
        let token = game.object_view(card);
        assert_eq!(token.card, Card::from_catalogue_id(18869));
        assert_eq!(token.colors, colors::GREEN);
        assert!(token.has_subtype("Elemental") && !token.is_legendary());
        assert_eq!(stats(&game, card), (2, 2));
    }
}

#[test]
fn evolutionary_leap_pays_one_creature_and_reveals_through_the_first_creature_or_all() {
    let player = Player::P0;
    for has_creature in [false, true] {
        let mut game = scenario(player);
        clear_library(&mut game, player);
        let below = has_creature.then(|| put(&mut game, player, "Swamp", Zone::Library));
        let creature = has_creature.then(|| put(&mut game, player, "Bear Cub", Zone::Library));
        let spells =
            ["Giant Growth", "Mountain"].map(|name| put(&mut game, player, name, Zone::Library));
        let enchantment = put(&mut game, player, "Evolutionary Leap", Zone::Battlefield);
        let sacrifice = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let cost = Action::AnnounceActivate {
            card: enchantment,
            ability: 0,
            counter_payment: Counters::default(),
        };
        act(&mut game, cost);
        let wrong = game.object_ref(enemy);
        reject(&mut game, Action::ChooseAdditionalCost { object: wrong });
        let sacrifice_ref = game.object_ref(sacrifice);
        act(
            &mut game,
            Action::ChooseAdditionalCost {
                object: sacrifice_ref,
            },
        );
        pay(&mut game);
        assert_eq!(game.object_view(sacrifice).zone, Zone::Graveyard);
        passes(&mut game);
        if let Some(card) = creature {
            let pick = Action::SelectLibrary { card };
            if game.legal_actions().contains(&pick) {
                act(&mut game, pick);
            }
        }
        if game
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut game, Action::FinishLibrarySelection);
        }
        settle(&mut game);
        assert_eq!(
            game.observe(player.other()).zone_reveals.len(),
            2 + usize::from(has_creature)
        );
        if let Some(card) = creature {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
            assert_eq!(game.top_library_card(player), below);
        }
        for card in spells {
            assert_eq!(game.object_view(card).zone, Zone::Library);
        }
    }
}

#[test]
fn gather_the_pack_takes_up_to_one_or_two_creatures_and_mills_the_revealed_remainder() {
    let player = Player::P0;
    for (mastery, picks) in [(false, 1), (true, 2), (true, 0)] {
        let mut game = scenario(player);
        put(&mut game, player, "Opt", Zone::Graveyard);
        if mastery {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }
        let bears =
            ["Bear Cub", "Grizzly Bears"].map(|name| put(&mut game, player, name, Zone::Library));
        let others = ["Forest", "Giant Growth", "Island"]
            .map(|name| put(&mut game, player, name, Zone::Library));
        let gather = put(&mut game, player, "Gather the Pack", Zone::Hand);
        cast(&mut game, gather, None);
        passes(&mut game);
        assert_eq!(
            game.observe(player.other())
                .library_selection
                .unwrap()
                .remaining
                .len(),
            5
        );
        reject(&mut game, Action::SelectLibrary { card: others[0] });
        for &card in &bears[..picks] {
            act(&mut game, Action::SelectLibrary { card });
        }
        if !mastery {
            reject(&mut game, Action::SelectLibrary { card: bears[1] });
        }
        act(&mut game, Action::FinishLibrarySelection);
        settle(&mut game);
        for &card in &bears[..picks] {
            assert_eq!(game.object_view(card).zone, Zone::Hand);
        }
        for card in bears[picks..].iter().copied().chain(others) {
            assert_eq!(game.object_view(card).zone, Zone::Graveyard);
        }
        assert_eq!(game.observe(player.other()).zone_reveals.len(), 5);
    }
}

#[test]
fn llanowar_empath_scries_privately_and_reveals_the_new_top_even_when_not_a_creature() {
    let player = Player::P1;
    for (name, destination) in [("Bear Cub", Zone::Hand), ("Island", Zone::Library)] {
        let mut game = scenario(player);
        let chosen = put(&mut game, player, name, Zone::Library);
        let top = put(&mut game, player, "Swamp", Zone::Library);
        let empath = put(&mut game, player, "Llanowar Empath", Zone::Hand);
        cast(&mut game, empath, None);
        passes(&mut game);
        passes(&mut game);
        assert!(game.observe(player.other()).last_library_reveal.is_none());
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: chosen,
                destination: LibraryDestination::Top,
            },
        );
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: top,
                destination: LibraryDestination::Bottom,
            },
        );
        settle(&mut game);
        assert_eq!(game.object_view(chosen).zone, destination);
        let opponent = game.observe(player.other());
        let reveal = opponent.last_library_reveal.unwrap();
        assert_eq!(reveal.revealed.card, game.object_view(chosen).card);
        assert_eq!(reveal.revealed.object, RevealedLibraryCard::FACE_ONLY);
        if destination == Zone::Hand {
            assert!(opponent.known_hand.contains(&game.object_ref(chosen)));
        } else {
            assert_eq!(game.top_library_card(player), Some(chosen));
            assert_eq!(
                opponent.known_library_top[player.index()],
                Some(reveal.revealed)
            );
        }
    }
}

#[test]
fn nissas_pilgrimage_selects_only_basic_forests_and_increases_its_search_limit_at_mastery() {
    let player = Player::P0;
    for maximum in [2, 3] {
        let mut game = scenario(player);
        let forests = [(); 3].map(|_| put(&mut game, player, "Forest", Zone::Library));
        let nonbasic = put(&mut game, player, "Breeding Pool", Zone::Library);
        put(&mut game, player, "Opt", Zone::Graveyard);
        if maximum == 3 {
            put(&mut game, player, "Divination", Zone::Graveyard);
        }
        let spell = put(&mut game, player, "Nissa's Pilgrimage", Zone::Hand);
        cast(&mut game, spell, None);
        passes(&mut game);
        reject(&mut game, Action::ChooseSearch { card: nonbasic });
        for &card in &forests[..maximum] {
            act(&mut game, Action::ChooseSearch { card });
        }
        if maximum == 2 {
            reject(&mut game, Action::ChooseSearch { card: forests[2] });
        }
        act(&mut game, Action::FinishSearch);
        act(
            &mut game,
            Action::ChooseSearchBattlefield { card: forests[1] },
        );
        settle(&mut game);
        assert_eq!(game.object_view(forests[1]).zone, Zone::Battlefield);
        assert!(game.object_view(forests[1]).tapped);
        for &card in &forests[..maximum] {
            if card != forests[1] {
                assert_eq!(game.object_view(card).zone, Zone::Hand);
                assert!(
                    game.observe(player.other())
                        .known_hand
                        .contains(&game.object_ref(card))
                );
            }
        }
    }
}

#[test]
fn sylvan_messenger_reveals_four_and_takes_creature_and_kindred_elves() {
    let player = Player::P1;
    let mut game = scenario(player);
    let [land, elf, instant, kindred] = ["Forest", "Llanowar Elves", "Opt", "Eyeblight's Ending"]
        .map(|name| put(&mut game, player, name, Zone::Library));
    let messenger = put(&mut game, player, "Sylvan Messenger", Zone::Hand);
    cast(&mut game, messenger, None);
    passes(&mut game);
    passes(&mut game);
    assert!(game.keywords(messenger).contains(Keywords::TRAMPLE));
    for card in [elf, kindred] {
        let pick = Action::SelectLibrary { card };
        if game.legal_actions().contains(&pick) {
            act(&mut game, pick);
        }
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for card in [instant, land] {
        act(&mut game, Action::OrderLibraryBottom { card });
    }
    settle(&mut game);
    assert_eq!(game.observe(player.other()).zone_reveals.len(), 4);
    assert_eq!(
        &game.state.players[player.index()].library.as_slice()[..2],
        &[land, instant]
    );
    for card in [elf, kindred] {
        assert_eq!(game.object_view(card).zone, Zone::Hand);
    }
}

#[test]
fn blazing_hellhound_sacrifices_only_another_creature_and_its_damage_survives_removal() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let hound = put(&mut game, player, "Blazing Hellhound", Zone::Battlefield);
    let donor = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let other = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let removal = put(&mut game, opponent, "Murder", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 1];
    activate_ability(&mut game, hound, 0);
    choose_target(&mut game, Target::Player(opponent));
    for card in [hound, other] {
        let object = game.object_ref(card);
        reject(&mut game, Action::ChooseAdditionalCost { object });
    }
    let object = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object });
    pay(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    act(&mut game, Action::Pass);
    cast(&mut game, removal, Some(Target::Card(hound)));
    settle(&mut game);
    assert_eq!(game.object_view(hound).zone, Zone::Graveyard);
    assert_eq!(game.state.players[opponent.index()].life, 19);
}

#[test]
fn blood_cursed_knight_has_one_bonus_and_lifelink_only_with_a_controlled_enchantment() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let knight = put(&mut game, player, "Blood-Cursed Knight", Zone::Battlefield);
    let first = put(&mut game, opponent, "Elemental Bond", Zone::Battlefield);
    let second = put(&mut game, opponent, "Zendikar's Roil", Zone::Battlefield);
    put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, knight), (3, 2));
    assert!(!game.keywords(knight).contains(Keywords::LIFELINK));
    game.change_controller(game.object_ref(first), player);
    assert_eq!(stats(&game, knight), (4, 3));
    game.change_controller(game.object_ref(second), player);
    assert_eq!(stats(&game, knight), (4, 3));
    game.move_object(second, Zone::Graveyard);
    let mut without = game.clone();
    without.move_object(first, Zone::Graveyard);
    for (mut branch, damage, gained) in [(game, 4, 4), (without, 3, 0)] {
        declare_attackers(&mut branch, &[knight]);
        act(&mut branch, Action::FinishBlockers);
        passes(&mut branch);
        assert_eq!(branch.state.players[opponent.index()].life, 20 - damage);
        assert_eq!(branch.state.players[player.index()].life, 20 + gained);
    }
}

#[test]
fn herald_of_the_pantheon_discounts_only_enchantments_and_gains_life_on_a_countered_cast() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Herald of the Pantheon",
        Zone::Battlefield,
    );
    let enchantment = put(&mut game, player, "Elemental Bond", Zone::Hand);
    let creature = put(&mut game, player, "Managorger Hydra", Zone::Hand);
    let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
    let payment = [0, 0, 0, 0, 1, 1];
    game.state.players[player.index()].mana = payment;
    reject(&mut game, Action::AnnounceCast { card: creature });
    act(&mut game, Action::AnnounceCast { card: enchantment });
    act(&mut game, Action::PayCosts { payment });
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    act(&mut game, Action::Pass);
    cast(&mut game, cancel, Some(Target::Spell(enchantment)));
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].life, 21);
}

#[test]
fn possessed_skaab_recovers_three_card_kinds_and_exiles_only_from_death() {
    let player = Player::P0;
    let opponent = player.other();
    for recovered in ["Opt", "Divination", "Bear Cub"] {
        let mut game = scenario(player);
        let skaab = put(&mut game, player, "Possessed Skaab", Zone::Hand);
        let card = put(&mut game, player, recovered, Zone::Graveyard);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let enemy = put(&mut game, opponent, "Opt", Zone::Graveyard);
        let cancel = put(&mut game, opponent, "Cancel", Zone::Hand);
        let destroy = put(&mut game, opponent, "Murder", Zone::Hand);
        cast(&mut game, skaab, None);
        let mut countered = game.clone();
        act(&mut countered, Action::Pass);
        cast(&mut countered, cancel, Some(Target::Spell(skaab)));
        settle(&mut countered);
        assert_eq!(countered.object_view(skaab).zone, Zone::Graveyard);
        passes(&mut game);
        if matches!(game.state.pending, Pending::Targets { .. }) {
            for ineligible in [land, enemy] {
                reject(
                    &mut game,
                    Action::ChooseTarget {
                        target: Target::Card(ineligible),
                    },
                );
            }
            choose_target(&mut game, Target::Card(card));
        }
        settle(&mut game);
        assert_eq!(game.object_view(card).zone, Zone::Hand);
        act(&mut game, Action::Pass);
        cast(&mut game, destroy, Some(Target::Card(skaab)));
        settle(&mut game);
        assert_eq!(game.object_view(skaab).zone, Zone::Exile);
    }
}

#[test]
fn reclusive_artificer_has_haste_and_may_damage_for_live_controlled_artifacts() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let artificer = put(&mut game, player, "Reclusive Artificer", Zone::Hand);
    let remove_me = put(&mut game, player, "Bone Saw", Zone::Battlefield);
    put(&mut game, player, "Ornithopter", Zone::Battlefield);
    put(&mut game, opponent, "Manalith", Zone::Battlefield);
    let target = put(&mut game, opponent, "Giant Spider", Zone::Battlefield);
    let disenchant = put(&mut game, opponent, "Disenchant", Zone::Hand);
    cast(&mut game, artificer, None);
    passes(&mut game);
    choose_target(&mut game, Target::Card(target));
    let mut declined = game.clone();
    passes(&mut declined);
    act(&mut declined, Action::ChooseOptional { accept: false });
    assert_eq!(declined.object_view(target).damage, 0);
    act(&mut game, Action::Pass);
    cast(&mut game, disenchant, Some(Target::Card(remove_me)));
    passes(&mut game);
    passes(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(target).damage, 1);
    begin_attacks(&mut game);
    act(&mut game, Action::Attack { card: artificer });
}

#[test]
fn shaman_of_the_pack_targets_only_the_opponent_and_counts_live_creature_and_kindred_elves() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let shaman = put(&mut game, player, "Shaman of the Pack", Zone::Hand);
    let elf = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let kindred = put(&mut game, player, "Morcant's Eyes", Zone::Battlefield);
    put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    assert!(!game.is_creature(kindred));
    cast(&mut game, shaman, None);
    passes(&mut game);
    if matches!(game.state.pending, Pending::Targets { .. }) {
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Player(player),
            },
        );
        choose_target(&mut game, Target::Player(opponent));
    }
    let mut ceded = game.clone();
    ceded.change_controller(ceded.object_ref(elf), opponent);
    settle(&mut ceded);
    assert_eq!(ceded.state.players[opponent.index()].life, 18);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, 17);
    assert_eq!(game.state.players[player.index()].life, 20);
}

#[test]
fn somberwald_alpha_boosts_a_blocked_creature_once_and_grants_only_friendly_trample() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let alpha = put(&mut game, player, "Somberwald Alpha", Zone::Battlefield);
    let blocked = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let unblocked = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let blockers = [(); 2].map(|_| put(&mut game, opponent, "Bear Cub", Zone::Battlefield));
    declare_attackers(&mut game, &[blocked, unblocked]);
    for blocker in blockers {
        act(
            &mut game,
            Action::Block {
                blocker,
                attacker: blocked,
            },
        );
    }
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert_eq!(stats(&game, blocked), (3, 3));
    assert_eq!(stats(&game, unblocked), (2, 2));
    assert_eq!(stats(&game, alpha), (3, 2));
    game.state.players[player.index()].mana = [0, 0, 0, 0, 1, 1];
    activate_ability(&mut game, alpha, 0);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(blockers[0]),
        },
    );
    choose_target(&mut game, Target::Card(blocked));
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(blocked).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(unblocked).contains(Keywords::TRAMPLE));
    game.finish_cleanup();
    assert_eq!(stats(&game, blocked), (2, 2));
    assert!(!game.keywords(blocked).contains(Keywords::TRAMPLE));
}
