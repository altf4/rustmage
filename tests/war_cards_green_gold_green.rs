use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn choose_target(game: &mut Game, card: CardId) {
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(card),
        },
    );
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..36 {
        if ready(game) {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishAttackers
                    | Action::FinishBlockers
            )
        });
    }
    panic!("WAR scenario did not reach its expected continuation");
}

fn activate(game: &mut Game, card: CardId) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn tap_for(game: &mut Game, card: CardId, production: Mana) {
    choose(game, |action| {
        matches!(action, Action::ActivateMana {
        card: source, production: mana, ..
    } if *source == card && *mana == production)
    });
}

fn combat(game: &mut Game, attacker: CardId) {
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_until(game, |game| game.state.pending == Pending::Attackers);
    act(game, Action::Attack { card: attacker });
    act(game, Action::FinishAttackers);
    advance_until(game, |game| game.state.pending == Pending::Blockers);
}

fn finish_proliferating(game: &mut Game, card: CardId) {
    let object = game.object_ref(card);
    let action = Action::ProliferatePermanent { object };
    advance_until(game, |game| game.legal_actions().contains(&action));
    act(game, action);
    act(game, Action::FinishProliferate);
    settle(game);
}

#[test]
fn arboreal_grazer_offers_one_private_tapped_land_entry_or_decline() {
    let player = Player::P0;
    let mut game = scenario(player);
    let grazer = put(&mut game, player, "Arboreal Grazer", Zone::Hand);
    let chosen = put(&mut game, player, "Forest", Zone::Hand);
    let ordinary = put(&mut game, player, "Mountain", Zone::Hand);
    let ineligible = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, grazer, None);
    advance_until(&mut game, |game| {
        game.legal_actions().contains(&Action::DeclineHandEntry)
    });
    assert!(game.keywords(grazer).contains(Keywords::REACH));
    assert!(game.observe(player.other()).effect_choice.is_none());
    let mut declined = game.clone();
    act(&mut declined, Action::DeclineHandEntry);
    assert_eq!(declined.object_view(chosen).zone, Zone::Hand);
    let choose = |game: &Game, id| Action::PutHandLand {
        object: game.object_ref(id),
    };
    let incorrect = choose(&game, ineligible);
    reject(&mut game, incorrect);
    let correct = choose(&game, chosen);
    act(&mut game, correct);
    assert!(game.object_view(chosen).tapped);
    assert_eq!(game.object_view(chosen).zone, Zone::Battlefield);
    act(&mut game, Action::PlayLand { card: ordinary });
}

#[test]
fn arlinns_wolf_and_challenger_troll_check_live_blocker_and_attacker_power() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wolf = put(&mut game, player, "Arlinn's Wolf", Zone::Battlefield);
    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    assert!(!game.can_block_pair(small, wolf));
    assert!(game.can_block_pair(large, wolf));
    game.add_counter(small, CounterKind::PlusOne, 1);
    assert!(game.can_block_pair(small, wolf));

    let mut game = scenario(player);
    put(&mut game, player, "Challenger Troll", Zone::Battlefield);
    let attacker = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    game.add_counter(attacker, CounterKind::PlusOne, 1);
    let first = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let second = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    combat(&mut game, attacker);
    act(
        &mut game,
        Action::Block {
            blocker: first,
            attacker,
        },
    );
    reject(
        &mut game,
        Action::Block {
            blocker: second,
            attacker,
        },
    );
}

#[test]
fn green_proliferate_follows_creature_entry_landfall_and_earlier_target_counters() {
    let player = Player::P0;
    for name in ["Bloom Hulk", "Courage in Crisis", "Evolution Sage"] {
        let mut game = scenario(player);
        let recipient = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let card = put(&mut game, player, name, Zone::Hand);
        if name != "Courage in Crisis" {
            game.add_counter(recipient, CounterKind::PlusOne, 1);
        }
        cast(
            &mut game,
            card,
            (name == "Courage in Crisis").then_some(Target::Card(recipient)),
        );
        if name == "Evolution Sage" {
            settle(&mut game);
            assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
            let land = put(&mut game, player, "Forest", Zone::Hand);
            act(&mut game, Action::PlayLand { card: land });
        }
        finish_proliferating(&mut game, recipient);
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);
    }
}

#[test]
fn pollenbright_druid_selects_its_counter_target_only_for_the_first_mode() {
    for mode in [0, 1] {
        let player = Player::P1;
        let mut game = scenario(player);
        let recipient = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(recipient, CounterKind::PlusOne, 1);
        let card = put(&mut game, player, "Pollenbright Druid", Zone::Hand);
        cast(&mut game, card, None);
        pass_pair(&mut game);
        act(&mut game, Action::ChooseMode { mode });
        if mode == 0 {
            choose_target(&mut game, recipient);
            settle(&mut game);
        } else {
            finish_proliferating(&mut game, recipient);
        }
        assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 2);
    }
}

#[test]
fn bond_of_flourishing_selects_only_a_permanent_reveals_it_and_gains_life() {
    let player = Player::P0;
    let mut game = scenario(player);
    let first = put(&mut game, player, "Shock", Zone::Library);
    let selected = put(&mut game, player, "Bear Cub", Zone::Library);
    let last = put(&mut game, player, "Opt", Zone::Library);
    let spell = put(&mut game, player, "Bond of Flourishing", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: last });
    act(&mut game, Action::SelectLibrary { card: selected });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    for card in [last, first] {
        let order = Action::OrderLibraryBottom { card };
        if game.legal_actions().contains(&order) {
            act(&mut game, order);
        }
    }
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert_eq!(game.object_view(selected).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(selected))
    );
    let library = &game.state.players[player.index()].library;
    assert!(library[..2].contains(&first));
    assert!(library[..2].contains(&last));
}

#[test]
fn centaur_nurturer_gains_three_and_later_taps_for_one_mana_of_a_chosen_color() {
    let player = Player::P0;
    let mut game = scenario(player);
    let card = put(&mut game, player, "Centaur Nurturer", Zone::Hand);
    cast(&mut game, card, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 23);
    assert!(!game.legal_actions().iter().any(|action| matches!(
        action, Action::ActivateMana { card: source, .. } if *source == card
    )));
    game.state.objects[card as usize].summoning_sick = false;
    let blue = [0, 1, 0, 0, 0, 0];
    game.clear_step_mana(false, false);
    tap_for(&mut game, card, blue);
    assert_eq!(game.state.players[player.index()].mana, blue);
    assert!(game.object_view(card).tapped);
}

#[test]
fn forced_landing_bottoms_a_flyer_into_its_owners_library_and_rejects_ground_targets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let flyer = put(
        &mut game,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    let ground = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.record_control(game.object_ref(flyer), player, None);
    let spell = put(&mut game, player, "Forced Landing", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ground),
        },
    );
    choose_target(&mut game, flyer);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].library[0], flyer);
}

#[test]
fn rhonas_boosts_others_and_tucks_the_exact_departed_card_third() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(ally, CounterKind::PlusOne, 1);
    let rhonas = put(&mut game, player, "God-Eternal Rhonas", Zone::Hand);
    cast(&mut game, rhonas, None);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (6, 3));
    assert!(game.keywords(ally).contains(Keywords::VIGILANCE));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert_eq!(stats(&game, rhonas), (5, 5));
    assert!(game.keywords(rhonas).contains(Keywords::DEATHTOUCH));
    assert!(!game.keywords(rhonas).contains(Keywords::VIGILANCE));
    let murder = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, murder, Some(Target::Card(rhonas)));
    let accept = Action::ChooseOptional { accept: true };
    advance_until(&mut game, |game| game.legal_actions().contains(&accept));
    assert_eq!(game.object_view(rhonas).zone, Zone::Graveyard);
    act(&mut game, accept);
    let library = &game.state.players[player.index()].library;
    assert_eq!(library[library.len() - 3], rhonas);
}

#[test]
fn kronch_wrangler_only_triggers_for_qualifying_controlled_creature_entries() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wrangler = put(&mut game, player, "Kronch Wrangler", Zone::Battlefield);
    let small = put(&mut game, player, "Bear Cub", Zone::Hand);
    cast(&mut game, small, None);
    settle(&mut game);
    assert_eq!(stats(&game, wrangler), (2, 1));
    assert!(game.keywords(wrangler).contains(Keywords::TRAMPLE));
    let big = put(&mut game, player, "Thundering Ceratok", Zone::Hand);
    cast(&mut game, big, None);
    pass_pair(&mut game);
    while matches!(game.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut game, |action| {
            matches!(action, Action::PutTrigger { .. })
        });
    }
    settle(&mut game);
    assert_eq!(game.counter_count(wrangler, CounterKind::PlusOne), 1);
}

#[test]
fn mowu_adds_a_counter_and_the_controller_can_order_a_simultaneous_doubler() {
    let player = Player::P0;
    let mut game = scenario(player);
    let mowu = put(
        &mut game,
        player,
        "Mowu, Loyal Companion",
        Zone::Battlefield,
    );
    let doubler = put(&mut game, player, "Doubling Season", Zone::Battlefield);
    let spell = put(&mut game, player, "Snakeskin Veil", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(mowu)));
    pass_pair(&mut game);
    assert!(
        game.keywords(mowu)
            .contains(Keywords::VIGILANCE.union(Keywords::TRAMPLE))
    );
    let double = Action::ChooseReplacement {
        source: game.object_ref(doubler),
        ability: 1,
    };
    assert!(game.legal_actions().contains(&double));
    let own = Action::ChooseReplacement {
        source: game.object_ref(mowu),
        ability: 0,
    };
    act(&mut game, own);
    settle(&mut game);
    assert_eq!(game.counter_count(mowu, CounterKind::PlusOne), 4);
}

#[test]
fn paradise_druid_loses_hexproof_when_tapped_and_wardscale_keeps_it() {
    let player = Player::P1;
    let mut game = scenario(player);
    let druid = put(&mut game, player, "Paradise Druid", Zone::Battlefield);
    let hexproof = put(&mut game, player, "Wardscale Crocodile", Zone::Battlefield);
    let spell = put(&mut game, player.other(), "Shock", Zone::Hand);
    assert!(game.keywords(druid).contains(Keywords::HEXPROOF));
    tap_for(&mut game, druid, [0, 0, 1, 0, 0, 0]);
    assert!(!game.keywords(druid).contains(Keywords::HEXPROOF));
    assert!(game.keywords(hexproof).contains(Keywords::HEXPROOF));
    act(&mut game, Action::Pass);
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(hexproof),
        },
    );
    choose_target(&mut game, druid);
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(druid).zone, Zone::Graveyard);
}

#[test]
fn kraul_stinger_deals_lethal_deathtouch_damage_and_primordial_wurm_casts_as_a_seven_six() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wurm = put(&mut game, player, "Primordial Wurm", Zone::Hand);
    cast(&mut game, wurm, None);
    settle(&mut game);
    assert_eq!(stats(&game, wurm), (7, 6));
    let stinger = put(&mut game, player, "Kraul Stinger", Zone::Battlefield);
    assert!(game.keywords(stinger).contains(Keywords::DEATHTOUCH));
    let giant = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let bite = put(&mut game, player, "Rabid Bite", Zone::Hand);
    announce(
        &mut game,
        bite,
        &[Target::Card(stinger), Target::Card(giant)],
    );
    settle(&mut game);
    assert!(game.on_battlefield(stinger));
    assert_eq!(game.object_view(giant).zone, Zone::Graveyard);
}

#[test]
fn steady_aim_untaps_grows_and_grants_reach_through_cleanup() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.tap_objects_as(player, &[creature]);
    let spell = put(&mut game, player, "Steady Aim", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert!(!game.object_view(creature).tapped);
    assert_eq!(stats(&game, creature), (3, 6));
    assert!(game.keywords(creature).contains(Keywords::REACH));
    game.finish_cleanup();
    assert_eq!(stats(&game, creature), (2, 2));
    assert!(!game.keywords(creature).contains(Keywords::REACH));
}

#[test]
fn storm_the_citadel_grants_only_the_existing_cohort_a_defender_scoped_combat_trigger() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let their_artifact = put(
        &mut game,
        player.other(),
        "Mazemind Tome",
        Zone::Battlefield,
    );
    let our_artifact = put(&mut game, player, "Mazemind Tome", Zone::Battlefield);
    let spell = put(&mut game, player, "Storm the Citadel", Zone::Hand);
    cast(&mut game, spell, None);
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 4));
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    combat(&mut game, creature);
    act(&mut game, Action::FinishBlockers);
    advance_until(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(our_artifact),
        },
    );
    choose_target(&mut game, their_artifact);
    settle(&mut game);
    assert_eq!(game.object_view(their_artifact).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.other().index()].life, 16);
}

#[test]
fn thundering_ceratok_grants_trample_to_other_current_creatures_only() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let ceratok = put(&mut game, player, "Thundering Ceratok", Zone::Hand);
    cast(&mut game, ceratok, None);
    settle(&mut game);
    let late = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(ceratok).contains(Keywords::TRAMPLE));
    assert!(game.keywords(ally).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(enemy).contains(Keywords::TRAMPLE));
    assert!(!game.keywords(late).contains(Keywords::TRAMPLE));
    game.finish_cleanup();
    assert!(!game.keywords(ally).contains(Keywords::TRAMPLE));
    assert!(game.keywords(ceratok).contains(Keywords::TRAMPLE));
}

#[test]
fn viviens_grizzly_reveals_a_chosen_walker_and_bottoms_an_unselected_card() {
    let player = Player::P0;
    let mut game = scenario(player);
    let grizzly = put(&mut game, player, "Vivien's Grizzly", Zone::Battlefield);
    let candidate = put(
        &mut game,
        player,
        "Ajani, Caller of the Pride",
        Zone::Library,
    );
    activate(&mut game, grizzly);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    let order = Action::OrderLibraryBottom { card: candidate };
    if declined.legal_actions().contains(&order) {
        act(&mut declined, order);
    }
    settle(&mut declined);
    assert_eq!(declined.state.players[player.index()].library[0], candidate);
    act(&mut game, Action::SelectLibrary { card: candidate });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.object_view(candidate).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(candidate))
    );
}

#[test]
fn war_green_reprints_retain_growth_horizons_return_modes_and_flying_blocks() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let growth = put(&mut game, player, "Giant Growth", Zone::Hand);
    cast(&mut game, growth, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (5, 5));
    let land = put(&mut game, player, "Forest", Zone::Battlefield);
    let aura = put(&mut game, player, "New Horizons", Zone::Hand);
    cast(&mut game, aura, Some(Target::Card(land)));
    advance_until(&mut game, |game| {
        matches!(game.state.pending, Pending::Targets { .. })
    });
    choose_target(&mut game, creature);
    settle(&mut game);
    assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 1);
    let grantor = game.object_ref(aura);
    let production = [0, 2, 0, 0, 0, 0];
    act(
        &mut game,
        Action::TapGrantedMana {
            card: land,
            grantor,
            production,
        },
    );

    for (mode, name, from, to) in [
        (0, "Mazemind Tome", Zone::Battlefield, Zone::Graveyard),
        (1, "Phyrexian Arena", Zone::Battlefield, Zone::Graveyard),
        (2, "Bear Cub", Zone::Graveyard, Zone::Exile),
    ] {
        let mut game = scenario(player);
        let target = put(&mut game, player.other(), name, from);
        let spell = put(&mut game, player, "Return to Nature", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseMode { mode });
        choose_target(&mut game, target);
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(target).zone, to);
    }

    let mut game = scenario(player);
    let flyer = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
    let spider = put(&mut game, player.other(), "Snarespinner", Zone::Battlefield);
    assert!(game.keywords(spider).contains(Keywords::REACH));
    combat(&mut game, flyer);
    act(
        &mut game,
        Action::Block {
            blocker: spider,
            attacker: flyer,
        },
    );
    act(&mut game, Action::FinishBlockers);
    advance_until(&mut game, |game| stats(game, spider).0 == 3);
}
