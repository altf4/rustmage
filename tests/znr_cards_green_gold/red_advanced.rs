//! Zendikar red card behavior through earned choices, costs, and combat events.

use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn player_target(player: Player) -> Action {
    Action::ChooseTarget {
        target: Target::Player(player),
    }
}

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn additional(game: &Game, card: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: game.object_ref(card),
    }
}

fn object_choice(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

fn advance(game: &mut Game, step: Step) {
    for _ in 0..30 {
        if game.state.step == step {
            return;
        }
        choose(game, |action| {
            matches!(
                action,
                Action::Pass | Action::FinishAttackers | Action::FinishBlockers
            )
        });
    }
    panic!("did not reach {step:?}");
}

fn enter_step(game: &mut Game, step: Step) {
    game.begin_step(step);
    game.give_priority();
    game.prepare_triggers();
}

fn life(game: &Game, player: Player) -> i128 {
    game.observe(player).players[player.index()].life
}

fn combat_hit(game: &mut Game, card: CardId, player: Player) {
    let source = game.damage_source(card);
    game.apply_damage_batch(&[DamageEvent {
        source,
        target: Target::Player(player),
        amount: 2,
        combat: true,
        preventable: true,
    }]);
    game.prepare_triggers();
}

#[test]
fn fireblade_charger_uses_equipment_for_haste_and_departure_power_for_damage() {
    let p = Player::P1;
    let mut game = scenario(p);
    let charger = put(&mut game, p, "Fireblade Charger", Zone::Battlefield);
    let blade = put(&mut game, p, "Scavenged Blade", Zone::Battlefield);
    assert!(!game.keywords(charger).contains(Keywords::HASTE));
    act(&mut game, activate(blade, 0));
    act(&mut game, target(charger));
    pay(&mut game);
    settle(&mut game);
    assert!(game.keywords(charger).contains(Keywords::HASTE));
    game.move_object(blade, Zone::Graveyard);
    assert!(!game.keywords(charger).contains(Keywords::HASTE));
    game.add_counter(charger, CounterKind::PlusOne, 3);
    game.move_object(charger, Zone::Graveyard);
    game.prepare_triggers();
    act(&mut game, player_target(p.other()));
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 4);
}

#[test]
fn death_damage_uses_the_power_of_the_departed_incarnation() {
    let p = Player::P1;
    for (name, base_power) in [
        ("Fireblade Charger", 1),
        ("Cacophony Scamp", 1),
        ("Balduvian Berserker", 1),
        ("Dreadhorde Butcher", 1),
        ("Infernal Phantom", 2),
    ] {
        let mut game = scenario(p);
        let creature = put(&mut game, p, name, Zone::Battlefield);
        game.add_counter(creature, CounterKind::PlusOne, 3);
        game.move_object(creature, Zone::Graveyard);
        game.prepare_triggers();
        act(&mut game, player_target(p.other()));
        game.move_object(creature, Zone::Battlefield);
        assert_eq!(stats(&game, creature).0, base_power);
        settle(&mut game);
        assert_eq!(
            life(&game, p.other()),
            STARTING_LIFE - base_power - 3,
            "{name}"
        );
    }
}

#[test]
fn goma_fada_vanguard_rechecks_the_live_warrior_count_before_prohibiting_a_block() {
    let p = Player::P0;
    let mut game = scenario(p);
    let vanguard = put(&mut game, p, "Goma Fada Vanguard", Zone::Battlefield);
    let warrior = put(&mut game, p, "Expedition Champion", Zone::Battlefield);
    let candidate = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let too_strong = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    advance(&mut game, Step::Attackers);
    act(&mut game, Action::Attack { card: vanguard });
    act(&mut game, Action::FinishAttackers);
    reject(&mut game, target(too_strong));
    reject(&mut game, target(warrior));
    act(&mut game, target(candidate));
    let mut below_threshold = game.clone();
    below_threshold.move_object(warrior, Zone::Graveyard);
    settle(&mut below_threshold);
    assert!(
        !below_threshold
            .keywords(candidate)
            .contains(Keywords::CANT_BLOCK)
    );
    settle(&mut game);
    assert!(game.keywords(candidate).contains(Keywords::CANT_BLOCK));
}

#[test]
fn kargan_intimidator_limits_each_mode_and_globally_restricts_coward_blockers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let source = put(&mut game, p, "Kargan Intimidator", Zone::Battlefield);
    let ally = put(&mut game, p, "Expedition Champion", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let nonwarrior = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    for (mode, chosen) in [(0, None), (1, Some(enemy)), (2, Some(ally))] {
        act(&mut game, activate(source, mode));
        if let Some(card) = chosen {
            if mode == 2 {
                reject(&mut game, target(nonwarrior));
            }
            act(&mut game, target(card));
        }
        pay(&mut game);
        settle(&mut game);
        reject(&mut game, activate(source, mode));
    }
    assert_eq!(stats(&game, source), (4, 2));
    assert!(game.has_subtype(enemy, "Coward"));
    assert!(!game.has_subtype(enemy, "Bear"));
    assert!(game.keywords(ally).contains(Keywords::TRAMPLE));
    advance(&mut game, Step::Attackers);
    for card in [ally, nonwarrior] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, Step::Blockers);
    reject(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker: ally,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker: nonwarrior,
        },
    );
}

#[test]
fn kazuuls_fury_counts_the_exact_creatures_power_as_sacrificed() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Kazuul's Fury // Kazuul's Cliffs", Zone::Hand);
    let creature = put(&mut game, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(creature, CounterKind::PlusOne, 2);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, player_target(p.other()));
    let illegal = additional(&game, enemy);
    reject(&mut game, illegal);
    let sacrifice = additional(&game, creature);
    act(&mut game, sacrifice);
    pay(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 5);
}

#[test]
fn leyline_tyrant_retains_only_red_and_uses_a_separate_paid_damage_trigger() {
    let p = Player::P0;
    let mut game = scenario(p);
    let tyrant = put(&mut game, p, "Leyline Tyrant", Zone::Battlefield);
    assert!(game.keywords(tyrant).contains(Keywords::FLYING));
    game.state.players[p.index()].mana = [0, 1, 0, 2, 0, 0];
    advance(&mut game, Step::BeginCombat);
    assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 2, 0, 0]);
    game.move_object(tyrant, Zone::Graveyard);
    game.prepare_triggers();
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(decline.state.stack.is_empty());
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 2 });
    act(
        &mut game,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 2, 0, 0],
        },
    );
    act(&mut game, player_target(p.other()));
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 2);
}

#[test]
fn magmatic_channeler_tracks_only_its_own_spell_cards_and_grants_one_exile() {
    let p = Player::P1;
    let mut game = scenario(p);
    let channeler = put(&mut game, p, "Magmatic Channeler", Zone::Battlefield);
    for _ in 0..3 {
        put(&mut game, p, "Opt", Zone::Graveyard);
    }
    put(&mut game, p.other(), "Opt", Zone::Graveyard);
    put(&mut game, p, "Forest", Zone::Graveyard);
    assert_eq!(stats(&game, channeler), (1, 3));
    let discard = put(&mut game, p, "Lightning Strike", Zone::Hand);
    let chosen = put(&mut game, p, "Mountain", Zone::Library);
    let unchosen = put(&mut game, p, "Forest", Zone::Library);
    act(&mut game, activate(channeler, 0));
    let cost = additional(&game, discard);
    act(&mut game, cost);
    pay(&mut game);
    assert!(game.object_view(channeler).tapped);
    assert_eq!(stats(&game, channeler), (4, 4));
    pass_pair(&mut game);
    assert_eq!(game.object_view(unchosen).zone, Zone::Exile);
    let pick = Action::SelectMilled {
        object: game.object_ref(chosen),
    };
    act(&mut game, pick);
    if game
        .legal_actions()
        .contains(&Action::FinishMilledSelection)
    {
        act(&mut game, Action::FinishMilledSelection);
    }
    reject(&mut game, Action::PlayLand { card: unchosen });
    act(&mut game, Action::PlayLand { card: chosen });
    game.move_object(discard, Zone::Exile);
    assert_eq!(stats(&game, channeler), (1, 3));
}

#[test]
fn moraug_counts_attacks_per_creature_and_untaps_only_for_the_scheduled_combat() {
    let p = Player::P0;
    let mut game = scenario(p);
    let moraug = put(&mut game, p, "Moraug, Fury of Akoum", Zone::Battlefield);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let tapped_enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[tapped_enemy as usize].tapped = true;
    game.state.objects[ally as usize].tapped = true;
    let land = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: land });
    settle(&mut game);
    advance(&mut game, Step::BeginCombat);
    assert!(game.object_view(ally).tapped);
    settle(&mut game);
    assert!(!game.object_view(ally).tapped);
    assert!(game.object_view(tapped_enemy).tapped);
    advance(&mut game, Step::Attackers);
    act(&mut game, Action::Attack { card: ally });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(stats(&game, ally), (3, 2));
    assert_eq!(stats(&game, moraug), (6, 6));
}

#[test]
fn nahiris_lithoforming_draws_only_for_lands_sacrificed_but_grants_all_x_plays() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Nahiri's Lithoforming", Zone::Hand);
    let land = put(&mut game, p, "Island", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    assert_eq!(game.object_view(land).zone, Zone::Battlefield);
    pass_pair(&mut game);
    let illegal = Action::Sacrifice {
        object: game.object_ref(enemy),
    };
    reject(&mut game, illegal);
    let sacrifice = Action::Sacrifice {
        object: game.object_ref(land),
    };
    act(&mut game, sacrifice);
    assert_eq!(game.object_view(land).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    assert_eq!(game.state.players[p.index()].extra_land_plays_granted, 2);
    for _ in 0..3 {
        let played = put(&mut game, p, "Forest", Zone::Hand);
        act(&mut game, Action::PlayLand { card: played });
        assert!(game.object_view(played).tapped);
    }
}

#[test]
fn pyroclastic_hellion_returns_a_controlled_land_for_a_separate_damage_trigger() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hellion = put(&mut game, p, "Pyroclastic Hellion", Zone::Hand);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(land), p, None);
    let enemy = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    cast(&mut game, hellion, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    assert!(decline.on_battlefield(land));
    assert_eq!(life(&decline, p.other()), STARTING_LIFE);
    let illegal = additional(&game, enemy);
    reject(&mut game, illegal);
    let cost = additional(&game, land);
    act(&mut game, cost);
    act(&mut game, Action::PayResolutionMana { payment: [0; 6] });
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).owner, p.other());
    assert_eq!(life(&game, p.other()), STARTING_LIFE);
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 2);
}

#[test]
fn relic_robber_creates_the_token_for_the_hit_player_and_it_damages_its_controller() {
    let p = Player::P1;
    let mut game = scenario(p);
    let robber = put(&mut game, p, "Relic Robber", Zone::Battlefield);
    assert!(game.keywords(robber).contains(Keywords::HASTE));
    combat_hit(&mut game, robber, p.other());
    settle(&mut game);
    let token = game
        .observe(p)
        .objects
        .into_iter()
        .find(|o| o.is_token() && o.has_subtype("Construct") && o.zone == Zone::Battlefield)
        .unwrap();
    assert!(token.has_subtype("Goblin"));
    assert_eq!(token.kinds & 17, 17);
    assert_eq!((token.owner, token.controller), (p.other(), p.other()));
    assert_eq!((token.power, token.toughness), (0, 1));
    assert!(token.keywords.contains(Keywords::CANT_BLOCK));
    game.state.active = p.other();
    enter_step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 3);
}

#[test]
fn rockslide_sorcerer_accepts_a_wizard_or_a_spell_type_once_each() {
    let p = Player::P0;
    for (name, triggers) in [
        ("Lightning Strike", true),
        ("Magmatic Channeler", true),
        ("Expedition Champion", false),
    ] {
        let mut game = scenario(p);
        put(&mut game, p, "Rockslide Sorcerer", Zone::Battlefield);
        let spell = put(&mut game, p, name, Zone::Hand);
        cast(
            &mut game,
            spell,
            (name == "Lightning Strike").then_some(Target::Player(p.other())),
        );
        if triggers {
            act(&mut game, player_target(p.other()));
        }
        settle(&mut game);
        assert_eq!(
            life(&game, p.other()),
            STARTING_LIFE
                - if name == "Lightning Strike" {
                    4
                } else {
                    i128::from(triggers)
                }
        );
    }
}

#[test]
fn roiling_vortex_damages_the_active_player_and_exact_zero_mana_caster() {
    const OFFER: CardRules = CardRules {
        effect: Effect::Spell(
            TargetPlan::NONE,
            &[Instruction::CastFilteredHandFree(CastFilter::Permanent)],
        ),
        ..CardRules::EMPTY
    };
    let _offer = fixture_rules::activate(&[(Card::Divination, &OFFER)]);
    let p = Player::P1;
    let mut game = scenario(p);
    let vortex = put(&mut game, p, "Roiling Vortex", Zone::Battlefield);
    let paid = put(&mut game, p, "Magmatic Channeler", Zone::Hand);
    let free = put(&mut game, p, "Bear Cub", Zone::Hand);
    let offer = spawn(&mut game, p, Card::Divination, Zone::Hand);
    cast(&mut game, paid, None);
    settle(&mut game);
    assert_eq!(life(&game, p), STARTING_LIFE);
    cast(&mut game, offer, None);
    pass_pair(&mut game);
    let free = Action::CastFreeDuringResolution {
        object: game.object_ref(free),
        face: CastFace::Normal,
    };
    act(&mut game, free);
    pay(&mut game);
    if game
        .legal_actions()
        .contains(&Action::FinishResolutionCasts)
    {
        act(&mut game, Action::FinishResolutionCasts);
    }
    settle(&mut game);
    assert_eq!(life(&game, p), STARTING_LIFE - 5);
    act(&mut game, activate(vortex, 0));
    pay(&mut game);
    settle(&mut game);
    let view = game.observe(p);
    assert!(!view.life_gain_prohibited);
    assert!(!view.players[p.index()].cannot_gain_life_until_cleanup);
    assert!(view.players[p.other().index()].cannot_gain_life_until_cleanup);

    // Independent restrictions on each side give the same public result
    // as a single effect that prevents both players from gaining life.
    let mut both = game.clone();
    let other = put(&mut both, p.other(), "Roiling Vortex", Zone::Battlefield);
    if both.actor() != Some(p.other()) {
        act(&mut both, Action::Pass);
    }
    act(&mut both, activate(other, 0));
    pay(&mut both);
    settle(&mut both);
    for viewer in [p, p.other()] {
        let view = both.observe(viewer);
        assert!(
            view.players
                .iter()
                .all(|player| player.cannot_gain_life_until_cleanup)
        );
        assert!(view.life_gain_prohibited);
    }

    game.gain_life(p, 2);
    game.gain_life(p.other(), 2);
    assert_eq!(life(&game, p), STARTING_LIFE - 3);
    assert_eq!(life(&game, p.other()), STARTING_LIFE);
    game.state.active = p.other();
    enter_step(&mut game, Step::Upkeep);
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 1);
}

#[test]
fn shatterskull_charger_checks_current_counters_at_its_end_step() {
    let p = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(p);
        let charger = put(&mut game, p, "Shatterskull Charger", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: charger });
        act(&mut game, Action::ChooseKicker { pay: kicked });
        pay(&mut game);
        settle(&mut game);
        assert!(
            game.keywords(charger)
                .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
        );
        assert_eq!(
            game.counter_count(charger, CounterKind::PlusOne),
            u64::from(kicked)
        );
        enter_step(&mut game, Step::End);
        if !kicked {
            let mut saved = game.clone();
            saved.add_counter(charger, CounterKind::PlusOne, 1);
            settle(&mut saved);
            assert!(saved.on_battlefield(charger));
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(charger).zone,
            if kicked {
                Zone::Battlefield
            } else {
                Zone::Hand
            }
        );
    }
}

#[test]
fn shatterskull_smashing_announces_exact_division_and_preserves_the_legal_share() {
    let p = Player::P0;
    for (x, total) in [(5, 5), (6, 12)] {
        let mut game = scenario(p);
        let spell = put(
            &mut game,
            p,
            "Shatterskull Smashing // Shatterskull, the Hammer Pass",
            Zone::Hand,
        );
        let lost = put(&mut game, p, "Bear Cub", Zone::Battlefield);
        let survivor = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
        game.add_counter(survivor, CounterKind::PlusOne, 15);
        act(&mut game, Action::AnnounceCast { card: spell });
        act(&mut game, Action::ChooseX { value: x });
        reject(&mut game, player_target(p));
        act(&mut game, target(lost));
        act(&mut game, target(survivor));
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        reject(&mut game, Action::AllocateTargetAmount { amount: total });
        act(&mut game, Action::AllocateTargetAmount { amount: 2 });
        act(
            &mut game,
            Action::AllocateTargetAmount { amount: total - 2 },
        );
        pay(&mut game);
        game.move_object(lost, Zone::Exile);
        settle(&mut game);
        assert_eq!(game.object_view(survivor).damage, i128::from(total - 2));
    }
}

#[test]
fn red_land_backs_enter_with_their_own_tap_replacement_and_produce_red() {
    let p = Player::P1;
    for (physical, face, pay_life) in [
        ("Kazuul's Fury // Kazuul's Cliffs", "Kazuul's Cliffs", None),
        (
            "Song-Mad Treachery // Song-Mad Ruins",
            "Song-Mad Ruins",
            None,
        ),
        (
            "Spikefield Hazard // Spikefield Cave",
            "Spikefield Cave",
            None,
        ),
        (
            "Valakut Awakening // Valakut Stoneforge",
            "Valakut Stoneforge",
            None,
        ),
        (
            "Shatterskull Smashing // Shatterskull, the Hammer Pass",
            "Shatterskull, the Hammer Pass",
            Some(true),
        ),
        (
            "Shatterskull Smashing // Shatterskull, the Hammer Pass",
            "Shatterskull, the Hammer Pass",
            Some(false),
        ),
    ] {
        let mut game = scenario(p);
        let land = put(&mut game, p, physical, Zone::Hand);
        act(&mut game, Action::PlayLandBack { card: land });
        if let Some(pay) = pay_life {
            act(&mut game, Action::ChooseEntryLife { pay });
        }
        assert_eq!(game.object_view(land).name, face);
        assert_eq!(game.object_view(land).tapped, pay_life != Some(true));
        assert_eq!(
            life(&game, p),
            STARTING_LIFE - if pay_life == Some(true) { 3 } else { 0 }
        );
        game.state.objects[land as usize].tapped = false;
        game.state.players[p.index()].mana = [0; 6];
        choose(
            &mut game,
            |a| matches!(a, Action::ActivateMana { card, production, .. } if *card == land && *production == [0, 0, 0, 1, 0, 0]),
        );
        assert_eq!(game.state.players[p.index()].mana, [0, 0, 0, 1, 0, 0]);
    }
}

#[test]
fn sizzling_barrage_requires_a_committed_block_by_the_exact_creature() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Sizzling Barrage", Zone::Hand);
    let attacker = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let idle = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    reject(&mut game, Action::AnnounceCast { card: spell });
    advance(&mut game, Step::Attackers);
    act(&mut game, Action::Attack { card: attacker });
    act(&mut game, Action::FinishAttackers);
    advance(&mut game, Step::Blockers);
    act(&mut game, Action::Block { attacker, blocker });
    act(&mut game, Action::FinishBlockers);
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 1];
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, target(idle));
    act(&mut game, target(blocker));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(blocker).zone, Zone::Graveyard);
}

#[test]
fn song_mad_treachery_takes_untaps_and_grants_haste_then_returns_control() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(
        &mut game,
        p,
        "Song-Mad Treachery // Song-Mad Ruins",
        Zone::Hand,
    );
    let creature = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    game.state.objects[creature as usize].tapped = true;
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(game.object_view(creature).controller, p);
    assert!(!game.object_view(creature).tapped);
    assert!(game.keywords(creature).contains(Keywords::HASTE));
    enter_step(&mut game, Step::End);
    for _ in 0..12 {
        if game.state.active == p.other() {
            break;
        }
        act(&mut game, Action::Pass);
    }
    assert_eq!(game.object_view(creature).controller, p.other());
    assert!(!game.keywords(creature).contains(Keywords::HASTE));
}

#[test]
fn spikefield_hazard_exiles_its_damaged_permanent_on_a_later_death_only_this_turn() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spike = put(
        &mut game,
        p,
        "Spikefield Hazard // Spikefield Cave",
        Zone::Hand,
    );
    let victim = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let bystander = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, spike, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).damage, 1);
    game.move_object(bystander, Zone::Graveyard);
    assert_eq!(game.object_view(bystander).zone, Zone::Graveyard);
    game.move_object(victim, Zone::Graveyard);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
}

#[test]
fn valakut_awakening_draws_one_plus_number_bottomed_including_zero() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(
        &mut game,
        p,
        "Valakut Awakening // Valakut Stoneforge",
        Zone::Hand,
    );
    let first = put(&mut game, p, "Forest", Zone::Hand);
    let second = put(&mut game, p, "Island", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    let mut zero = game.clone();
    act(&mut zero, Action::FinishEffectChoice);
    assert_eq!(zero.state.players[p.index()].cards_drawn_this_turn, 1);
    for card in [first, second] {
        let pick = Action::BottomHandCard {
            object: game.object_ref(card),
        };
        act(&mut game, pick);
    }
    if game.legal_actions().contains(&Action::FinishEffectChoice) {
        act(&mut game, Action::FinishEffectChoice);
    }
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.object_view(first).zone, Zone::Library);
    assert_eq!(game.object_view(second).zone, Zone::Library);
}

#[test]
fn valakut_exploration_exiles_only_its_own_linked_cards_and_deals_damage_for_unplayed_ones() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Valakut Exploration", Zone::Battlefield);
    let unplayed = put(&mut game, p, "Island", Zone::Library);
    let playable = put(&mut game, p, "Magmatic Channeler", Zone::Library);
    let unrelated = put(&mut game, p, "Mountain", Zone::Exile);
    let player = &mut game.state.players[p.index()];
    player.extra_land_plays_granted = 1;
    player.extra_land_plays_remaining = 1;
    for _ in 0..2 {
        let land = put(&mut game, p, "Forest", Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        settle(&mut game);
    }
    act(&mut game, Action::AnnounceExile { card: playable });
    pay(&mut game);
    settle(&mut game);
    enter_step(&mut game, Step::End);
    settle(&mut game);
    assert_eq!(life(&game, p.other()), STARTING_LIFE - 1);
    assert_eq!(game.object_view(unplayed).zone, Zone::Graveyard);
    assert!(game.on_battlefield(playable));
    assert_eq!(game.object_view(unrelated).zone, Zone::Exile);
}

#[test]
fn wayward_guide_beast_requires_an_untargeted_controlled_land_return() {
    let p = Player::P1;
    let mut game = scenario(p);
    let beast = put(&mut game, p, "Wayward Guide-Beast", Zone::Battlefield);
    let land = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    game.record_control(game.object_ref(land), p, None);
    let unrelated = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    assert!(
        game.keywords(beast)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    combat_hit(&mut game, beast, p.other());
    pass_pair(&mut game);
    reject(&mut game, Action::FinishEffectChoice);
    let illegal = object_choice(&game, unrelated);
    reject(&mut game, illegal);
    let choice = object_choice(&game, land);
    act(&mut game, choice);
    assert_eq!(game.object_view(land).zone, Zone::Hand);
    assert_eq!(game.object_view(land).owner, p.other());
}
