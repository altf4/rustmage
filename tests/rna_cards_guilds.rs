//! Actual-card scenarios for Ravnica Allegiance green, Gruul and Simic rules.
use crate::support::*;
use rustmage as _;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn advance_until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..40 {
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
                    | Action::AssignDamage { .. }
            )
        });
    }
    panic!("RNA guild scenario did not reach its expected decision");
}

fn activate(game: &mut Game, card: CardId, ability: u16, targets: &[Target]) {
    act(
        game,
        Action::AnnounceActivate {
            card,
            ability,
            counter_payment: Counters::default(),
        },
    );
    if matches!(game.state.pending, Pending::ActivationCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

#[test]
fn riot_creatures_choose_either_mode_and_arynx_pumps() {
    let player = Player::P0;
    for (name, base, trample) in [
        ("Frenzied Arynx", 3, true),
        ("Rampaging Rendhorn", 4, false),
        ("Wrecking Beast", 6, true),
        ("Zhur-Taa Goblin", 2, false),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, source, None);
        pass_pair(&mut game);
        let mut countered = game.clone();
        act(&mut countered, Action::ChooseEntryRiot { counter: true });
        assert_eq!(stats(&countered, source), (base + 1, base + 1), "{name}");
        assert_eq!(countered.counter_count(source, CounterKind::PlusOne), 1);
        assert!(!countered.keywords(source).contains(Keywords::HASTE));
        act(&mut game, Action::ChooseEntryRiot { counter: false });
        assert_eq!(stats(&game, source), (base, base), "{name}");
        assert!(game.keywords(source).contains(Keywords::HASTE));
        assert_eq!(game.keywords(source).contains(Keywords::TRAMPLE), trample);
        if name == "Frenzied Arynx" {
            activate(&mut game, source, 0, &[]);
            settle(&mut game);
            assert_eq!(stats(&game, source), (6, 3));
        }
    }
}

#[test]
fn adapt_changes_the_exact_creature_and_trollbred_checks_live_recipient_counters() {
    let player = Player::P0;
    for (name, base, amount) in [
        ("Aeromunculus", (2, 3), 1),
        ("Sauroform Hybrid", (2, 2), 4),
        ("Trollbred Guardian", (5, 5), 2),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let friend = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.add_counter(enemy, CounterKind::PlusOne, 1);
        game.add_counter(friend, CounterKind::Charge, 1);
        activate(&mut game, source, 0, &[]);
        settle(&mut game);
        assert_eq!(
            stats(&game, source),
            (base.0 + amount, base.1 + amount),
            "{name}"
        );
        activate(&mut game, source, 0, &[]);
        settle(&mut game);
        assert_eq!(
            game.counter_count(source, CounterKind::PlusOne),
            amount as u64
        );
        if name == "Aeromunculus" {
            assert!(game.keywords(source).contains(Keywords::FLYING));
        }
        if name == "Trollbred Guardian" {
            assert!(game.keywords(source).contains(Keywords::TRAMPLE));
            assert!(!game.keywords(friend).contains(Keywords::TRAMPLE));
            game.add_counter(friend, CounterKind::PlusOne, 1);
            assert!(game.keywords(friend).contains(Keywords::TRAMPLE));
            assert!(!game.keywords(enemy).contains(Keywords::TRAMPLE));
            game.pay_counters(friend, &Counters::of(CounterKind::PlusOne, 1));
            assert!(!game.keywords(friend).contains(Keywords::TRAMPLE));
        }
    }
}

#[test]
fn scuttlegator_keeps_defender_and_can_attack_with_a_plus_one_counter() {
    let player = Player::P1;
    for (blue, green) in [(0, 2), (1, 1), (2, 0)] {
        let mut cast_game = scenario(player);
        let card = put(&mut cast_game, player, "Scuttlegator", Zone::Hand);
        cast_game.state.players[player.index()].mana = [0, blue, 0, 0, green, 4];
        act(&mut cast_game, Action::AnnounceCast { card });
        if matches!(cast_game.state.pending, Pending::SpellCost { .. }) {
            choose(&mut cast_game, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        pay(&mut cast_game);
        settle(&mut cast_game);
        assert_eq!(stats(&cast_game, card), (6, 6));
        assert_eq!(cast_game.state.players[player.index()].mana, [0; 6]);
    }

    let mut game = scenario(player);
    let source = put(&mut game, player, "Scuttlegator", Zone::Battlefield);
    put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.add_counter(source, CounterKind::Charge, 1);
    let attack = Action::Attack { card: source };
    let mut other_counter = game.clone();
    other_counter.begin_step(Step::BeginCombat);
    other_counter.give_priority();
    advance_until(&mut other_counter, |game| {
        game.state.pending == Pending::Attackers
    });
    reject(&mut other_counter, attack.clone());

    game.state.players[player.index()].mana = [0, 1, 0, 0, 1, 6];
    activate(&mut game, source, 0, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, source), (9, 9));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert!(game.keywords(source).contains(Keywords::DEFENDER));
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_until(&mut game, |game| game.state.pending == Pending::Attackers);
    act(&mut game, attack);
}

#[test]
fn axebane_and_rubble_creatures_keep_printed_stats_and_blocking_rules() {
    let player = Player::P0;
    let mut game = scenario(player);
    let beast = put(&mut game, player, "Axebane Beast", Zone::Hand);
    cast(&mut game, beast, None);
    settle(&mut game);
    assert_eq!(stats(&game, beast), (3, 4));
    assert!(game.object_view(beast).has_subtype("Beast"));
    assert!(!game.object_has_rules_abilities(beast));
    let ceratok = put(&mut game, player, "Enraged Ceratok", Zone::Battlefield);
    let runner = put(&mut game, player, "Rubblebelt Runner", Zone::Battlefield);
    let small = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let token = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[token as usize].copy_kind = CopyKind::Token;
    assert!(!game.can_block_pair(small, ceratok));
    game.add_counter(small, CounterKind::PlusOne, 1);
    assert!(game.can_block_pair(small, ceratok));
    assert!(game.can_block_pair(small, runner));
    assert!(!game.can_block_pair(token, runner));

    for (color, mana) in [
        (ChoiceColor::Red, [0, 0, 0, 1, 0, 2]),
        (ChoiceColor::Green, [0, 0, 0, 0, 1, 2]),
    ] {
        let mut hybrid = scenario(player);
        let slinger = put(&mut hybrid, player, "Rubble Slinger", Zone::Hand);
        hybrid.state.players[player.index()].mana = mana;
        let flier = put(
            &mut hybrid,
            player.other(),
            "Warden of Evos Isle",
            Zone::Battlefield,
        );
        act(&mut hybrid, Action::AnnounceCast { card: slinger });
        if matches!(hybrid.state.pending, Pending::SpellCost { .. }) {
            choose(&mut hybrid, |action| {
                matches!(action, Action::ChooseSpellCost { .. })
            });
        }
        pay(&mut hybrid);
        settle(&mut hybrid);
        assert_eq!(stats(&hybrid, slinger), (2, 3));
        assert_eq!(hybrid.state.players[player.index()].mana[color.index()], 0);
        hybrid.state.active = player.other();
        assert!(hybrid.can_block_pair(slinger, flier));
    }
}

#[test]
fn off_color_creature_activations_apply_until_cleanup() {
    let player = Player::P1;
    for (name, color, amount, power, toughness, keywords) in [
        (
            "Gravel-Hide Goblin",
            ChoiceColor::Green,
            4,
            4,
            3,
            Keywords::NONE,
        ),
        (
            "Steeple Creeper",
            ChoiceColor::Blue,
            4,
            4,
            2,
            Keywords::FLYING,
        ),
        (
            "Twilight Panther",
            ChoiceColor::Black,
            1,
            1,
            2,
            Keywords::DEATHTOUCH,
        ),
    ] {
        let mut game = scenario(player);
        let source = put(&mut game, player, name, Zone::Battlefield);
        let original = stats(&game, source);
        let mut insufficient = game.clone();
        insufficient.state.players[player.index()].mana[color.index()] = 0;
        reject(
            &mut insufficient,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::default(),
            },
        );
        let mut pool = [0; 6];
        pool[color.index()] = 1;
        pool[5] = amount - 1;
        game.state.players[player.index()].mana = pool;
        activate(&mut game, source, 0, &[]);
        settle(&mut game);
        assert_eq!(stats(&game, source), (power, toughness));
        assert!(game.keywords(source).contains(keywords));
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        game.begin_step(Step::End);
        game.give_priority();
        advance_until(&mut game, |game| game.state.active != player);
        assert_eq!(stats(&game, source), original);
        if keywords != Keywords::NONE {
            assert!(!game.keywords(source).contains(keywords));
        }
    }
}

#[test]
fn forerunners_and_tower_defense_freeze_the_current_creature_sets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Warden of Evos Isle",
        Zone::Battlefield,
    );
    let source = put(&mut game, player, "End-Raze Forerunners", Zone::Hand);
    cast(&mut game, source, None);
    settle(&mut game);
    assert_eq!(stats(&game, source), (7, 7));
    assert_eq!(stats(&game, ally), (4, 4));
    assert_eq!(stats(&game, enemy), (2, 2));
    assert!(
        game.keywords(ally)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    assert!(game.keywords(source).contains(Keywords::HASTE));
    let late = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    assert_eq!(stats(&game, late), (2, 2));
    let defense = put(&mut game, player, "Tower Defense", Zone::Hand);
    cast(&mut game, defense, None);
    settle(&mut game);
    assert_eq!(stats(&game, late), (2, 7));
    assert_eq!(stats(&game, ally), (4, 9));
    assert_eq!(stats(&game, enemy), (2, 2));
    game.state.active = player.other();
    assert!(game.can_block_pair(late, enemy));
    let later = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert_eq!(stats(&game, later), (2, 2));
    assert!(!game.can_block_pair(later, enemy));
}

#[test]
fn brushstrider_boar_and_stony_strength_use_current_entry_and_target_facts() {
    let player = Player::P0;
    let mut game = scenario(player);
    let boar = put(&mut game, player, "Territorial Boar", Zone::Battlefield);
    let brushstrider = put(&mut game, player, "Sylvan Brushstrider", Zone::Hand);
    cast(&mut game, brushstrider, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].life, 22);
    assert_eq!(stats(&game, boar), (2, 2));
    let large = put(&mut game, player, "Colossal Dreadmaw", Zone::Hand);
    cast(&mut game, large, None);
    settle(&mut game);
    assert_eq!(stats(&game, boar), (3, 3));
    assert!(game.keywords(boar).contains(Keywords::VIGILANCE));
    game.state.objects[boar as usize].tapped = true;
    let strength = put(&mut game, player, "Stony Strength", Zone::Hand);
    cast(&mut game, strength, Some(Target::Card(boar)));
    settle(&mut game);
    assert_eq!(stats(&game, boar), (4, 4));
    assert!(!game.object_view(boar).tapped);
}

fn choose_search(game: &mut Game, card: CardId) {
    act(game, Action::ChooseSearch { card });
    if game.legal_actions().contains(&Action::FinishSearch) {
        act(game, Action::FinishSearch);
    }
}

fn tap_for(game: &mut Game, card: CardId, expected: Mana) {
    choose(
        game,
        |action| matches!(action, Action::ActivateMana { card: source, production, .. } if *source == card && *production == expected),
    );
}

#[test]
fn familiar_discounts_aeromunculus_and_allows_only_one_exceptional_adapt() {
    let p = Player::P0;
    let mut game = scenario(p);
    let familiar = put(&mut game, p, "Biomancer's Familiar", Zone::Battlefield);
    let mutant = put(&mut game, p, "Aeromunculus", Zone::Battlefield);
    game.add_counter(mutant, CounterKind::PlusOne, 1);
    activate(&mut game, familiar, 0, &[Target::Card(mutant)]);
    settle(&mut game);
    for expected in [2, 2] {
        game.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
        activate(&mut game, mutant, 0, &[]);
        settle(&mut game);
        assert_eq!(game.counter_count(mutant, CounterKind::PlusOne), expected);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn combine_and_lizrog_resolve_exact_counter_moves_and_actual_removal() {
    let p = Player::P0;
    let mut game = scenario(p);
    let combine = put(&mut game, p, "Combine Guildmage", Zone::Battlefield);
    let donor = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let recipient = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.add_counter(donor, CounterKind::PlusOne, 4);
    activate(
        &mut game,
        combine,
        1,
        &[Target::Card(donor), Target::Card(recipient)],
    );
    settle(&mut game);
    assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 3);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    game.state.objects[combine as usize].tapped = false;
    activate(&mut game, combine, 0, &[]);
    settle(&mut game);
    game.move_object(combine, Zone::Graveyard);
    let lizrog = put(&mut game, p, "Galloping Lizrog", Zone::Hand);
    cast(&mut game, lizrog, None);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(lizrog, CounterKind::PlusOne), 1);
    assert!(game.keywords(lizrog).contains(Keywords::TRAMPLE));
    pass_pair(&mut game);
    for (id, amount) in [(donor, 2), (lizrog, 1)] {
        let object = game.object_ref(id);
        act(&mut game, Action::ChooseEffectObject { object });
        act(
            &mut game,
            Action::ChooseCounterRemoval {
                counters: Counters::of(CounterKind::PlusOne, amount),
            },
        );
    }
    act(&mut game, Action::FinishTargetCounterRemoval);
    assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    assert_eq!(game.counter_count(lizrog, CounterKind::PlusOne), 6);
}

#[test]
fn guardian_project_and_zegana_check_their_different_entry_conditions() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Guardian Project", Zone::Battlefield);
    put(&mut game, p, "Bear Cub", Zone::Graveyard);
    let duplicate = put(&mut game, p, "Bear Cub", Zone::Hand);
    cast(&mut game, duplicate, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 0);
    let unique = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, unique, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);

    let mut game = scenario(p);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(bear, CounterKind::PlusOne, 1);
    let zegana = put(&mut game, p, "Zegana, Utopian Speaker", Zone::Hand);
    cast(&mut game, zegana, None);
    pass_pair(&mut game);
    assert!(game.keywords(bear).contains(Keywords::TRAMPLE));
    let mut lost = game.clone();
    lost.move_object(bear, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.state.players[p.index()].cards_drawn_this_turn, 0);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 1);
    game.state.players[p.index()].mana = [0, 1, 0, 0, 1, 4];
    activate(&mut game, zegana, 0, &[]);
    settle(&mut game);
    assert_eq!(game.counter_count(zegana, CounterKind::PlusOne), 4);
    assert!(game.keywords(zegana).contains(Keywords::TRAMPLE));
}

#[test]
fn ascendancy_records_actual_counter_amounts_and_rechecks_its_upkeep() {
    let p = Player::P0;
    let mut game = scenario(p);
    let enchantment = put(&mut game, p, "Simic Ascendancy", Zone::Battlefield);
    let recipient = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let hybrid = put(&mut game, p, "Sauroform Hybrid", Zone::Battlefield);
    activate(&mut game, enchantment, 0, &[Target::Card(recipient)]);
    settle(&mut game);
    assert_eq!(game.counter_count(recipient, CounterKind::PlusOne), 1);
    activate(&mut game, hybrid, 0, &[]);
    settle(&mut game);
    assert_eq!(game.counter_count(enchantment, CounterKind::Growth), 5);
    game.add_counter(enchantment, CounterKind::Growth, 15);
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    let mut lost = game.clone();
    lost.pay_counters(enchantment, &Counters::of(CounterKind::Growth, 1));
    settle(&mut lost);
    assert_eq!(lost.outcome(), None);
    game.move_object(enchantment, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.outcome(), Some(Outcome::Winner(p)));
}

#[test]
fn druid_gyre_and_nikya_use_actual_types_and_creature_spell_restrictions() {
    let p = Player::P1;
    let mut game = scenario(p);
    let druid = put(&mut game, p, "Incubation Druid", Zone::Battlefield);
    let gyre = put(&mut game, p, "Gyre Engineer", Zone::Battlefield);
    let land = put(&mut game, p, "Simic Guildgate", Zone::Battlefield);
    game.state.objects[land as usize].tapped = true;
    tap_for(&mut game, druid, [0, 1, 0, 0, 0, 0]);
    tap_for(&mut game, gyre, [0, 1, 0, 0, 1, 0]);
    game.state.objects[druid as usize].tapped = false;
    activate(&mut game, druid, 1, &[]);
    settle(&mut game);
    assert_eq!(game.counter_count(druid, CounterKind::PlusOne), 3);
    tap_for(&mut game, druid, [0, 0, 0, 0, 3, 0]);

    let mut game = scenario(p);
    put(&mut game, p, "Nikya of the Old Ways", Zone::Battlefield);
    let land = put(&mut game, p, "Simic Guildgate", Zone::Battlefield);
    let forest = put(&mut game, p, "Forest", Zone::Hand);
    let own_creature = put(&mut game, p, "Bear Cub", Zone::Hand);
    let own_opt = put(&mut game, p, "Opt", Zone::Hand);
    let their_opt = put(&mut game, p.other(), "Opt", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: own_opt });
    act(&mut game, Action::PlayLand { card: forest });
    cast(&mut game, own_creature, None);
    settle(&mut game);
    game.state.players[p.index()].mana = [0; 6];
    tap_for(&mut game, land, [0, 0, 0, 0, 1, 0]);
    assert_eq!(
        game.available_mana(p, mana_lots::Purpose::Other),
        [0, 0, 0, 0, 2, 0]
    );
    game.state.objects[land as usize].tapped = false;
    tap_for(&mut game, land, [0, 1, 0, 0, 0, 0]);
    assert_eq!(
        game.available_mana(p, mana_lots::Purpose::Other),
        [0, 2, 0, 0, 2, 0]
    );
    act(&mut game, Action::Pass);
    cast(&mut game, their_opt, None);
    assert_eq!(game.object_view(their_opt).zone, Zone::Stack);
}

#[test]
fn rhythm_grants_a_second_riot_and_spellbreaker_protects_only_on_its_turn() {
    let p = Player::P0;
    let mut game = scenario(p);
    put(&mut game, p, "Rhythm of the Wild", Zone::Battlefield);
    let breaker = put(&mut game, p, "Gruul Spellbreaker", Zone::Hand);
    let counter = put(&mut game, p.other(), "Counterspell", Zone::Hand);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    cast(&mut game, breaker, None);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(breaker)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(breaker).zone, Zone::Stack);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseEntryRiot { counter: true });
    act(&mut game, Action::ChooseEntryRiot { counter: false });
    assert_eq!(stats(&game, breaker), (4, 4));
    assert!(
        game.keywords(breaker)
            .contains(Keywords::HASTE.union(Keywords::TRAMPLE))
    );
    act(&mut game, Action::Pass);
    let mut off_turn = game.clone();
    off_turn.state.active = p.other();
    act(&mut game, Action::AnnounceCast { card: shock });
    for target in [Target::Player(p), Target::Card(breaker)] {
        reject(&mut game, Action::ChooseTarget { target });
    }
    act(&mut off_turn, Action::AnnounceCast { card: shock });
    for target in [Target::Player(p), Target::Card(breaker)] {
        assert!(
            off_turn
                .legal_actions()
                .contains(&Action::ChooseTarget { target })
        );
    }
}

#[test]
fn spiral_places_the_drawn_land_and_open_the_gates_finds_a_gate() {
    let p = Player::P0;
    let mut game = scenario(p);
    let gate = put(&mut game, p, "Simic Guildgate", Zone::Library);
    let drawn = put(&mut game, p, "Island", Zone::Library);
    let ordinary = put(&mut game, p, "Forest", Zone::Hand);
    let spiral = put(&mut game, p, "Growth Spiral", Zone::Hand);
    cast(&mut game, spiral, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(drawn).zone, Zone::Hand);
    let object = game.object_ref(drawn);
    act(&mut game, Action::PutHandLand { object });
    assert_eq!(game.object_view(drawn).zone, Zone::Battlefield);
    assert!(!game.object_view(drawn).tapped);
    act(&mut game, Action::PlayLand { card: ordinary });
    let nonbasic = put(&mut game, p, "Breeding Pool", Zone::Library);
    let search = put(&mut game, p, "Open the Gates", Zone::Hand);
    cast(&mut game, search, None);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: nonbasic });
    choose_search(&mut game, gate);
    assert_eq!(game.object_view(gate).zone, Zone::Hand);
}

#[test]
fn rampage_gives_centaur_tokens_to_the_predeparture_controllers() {
    let p = Player::P0;
    let mut game = scenario(p);
    let artifact = put(&mut game, p.other(), "Springleaf Drum", Zone::Battlefield);
    game.change_controller(game.object_ref(artifact), p);
    let enchantment = put(&mut game, p.other(), "Glorious Anthem", Zone::Battlefield);
    let rampage = put(&mut game, p, "Rampage of the Clans", Zone::Hand);
    cast(&mut game, rampage, None);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
    for owner in [p, p.other()] {
        let tokens: Vec<_> = game.controlled_token_ids(owner).collect();
        assert_eq!(tokens.len(), 1);
        assert_eq!(stats(&game, tokens[0]), (3, 3));
        assert!(game.object_view(tokens[0]).has_subtype("Centaur"));
    }
}

#[test]
fn root_snare_prevents_damage_to_both_combatants_and_bypasses_noncombat() {
    let p = Player::P0;
    let mut game = scenario(p);
    let attacker = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let unblocked = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let fog = put(&mut game, p, "Root Snare", Zone::Hand);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_until(&mut game, |game| game.state.pending == Pending::Attackers);
    for card in [attacker, unblocked] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    advance_until(&mut game, |game| game.state.pending == Pending::Blockers);
    act(&mut game, Action::Block { blocker, attacker });
    act(&mut game, Action::FinishBlockers);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    cast(&mut game, fog, None);
    settle(&mut game);
    advance_until(&mut game, |game| game.state.step == Step::Main2);
    assert_eq!(game.state.players[p.other().index()].life, 20);
    for card in [attacker, blocker, unblocked] {
        assert_eq!(game.object_view(card).zone, Zone::Battlefield);
        assert_eq!(game.object_view(card).damage, 0);
    }
    game.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    cast(&mut game, shock, Some(Target::Player(p.other())));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn sagittars_volley_damages_only_the_opponents_fliers_after_destruction() {
    let p = Player::P0;
    let mut game = scenario(p);
    let own = put(&mut game, p, "Warden of Evos Isle", Zone::Battlefield);
    let opposing = put(
        &mut game,
        p.other(),
        "Warden of Evos Isle",
        Zone::Battlefield,
    );
    let ground = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let volley = put(&mut game, p, "Sagittars' Volley", Zone::Hand);
    cast(&mut game, volley, Some(Target::Card(own)));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Graveyard);
    assert_eq!(game.object_view(opposing).damage, 1);
    assert_eq!(game.object_view(ground).damage, 0);
}

#[test]
fn regenesis_revalidates_each_retrieval_and_reclamation_untaps_only_own_lands() {
    let p = Player::P0;
    let mut game = scenario(p);
    let first = put(&mut game, p, "Forest", Zone::Graveyard);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Graveyard);
    let regenesis = put(&mut game, p, "Regenesis", Zone::Hand);
    announce(
        &mut game,
        regenesis,
        &[Target::Card(first), Target::Card(second)],
    );
    game.move_object(first, Zone::Exile);
    settle(&mut game);
    assert_eq!(game.object_view(first).zone, Zone::Exile);
    assert_eq!(game.object_view(second).zone, Zone::Hand);
    let nature = put(&mut game, p, "Wilderness Reclamation", Zone::Battlefield);
    let own = put(&mut game, p, "Simic Guildgate", Zone::Battlefield);
    let rival = put(&mut game, p.other(), "Island", Zone::Battlefield);
    for land in [own, rival] {
        game.state.objects[land as usize].tapped = true;
    }
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    assert_eq!(game.state.stack.len(), 1);
    game.move_object(nature, Zone::Exile);
    settle(&mut game);
    assert!(!game.object_view(own).tapped);
    assert!(game.object_view(rival).tapped);
}

#[test]
fn growth_chamber_and_sharktocrab_trigger_on_placed_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let guardian = put(&mut game, p, "Growth-Chamber Guardian", Zone::Battlefield);
    let found = put(&mut game, p, "Growth-Chamber Guardian", Zone::Library);
    activate(&mut game, guardian, 0, &[]);
    pass_pair(&mut game);
    assert_eq!(game.counter_count(guardian, CounterKind::PlusOne), 2);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    choose_search(&mut game, found);
    assert_eq!(game.object_view(found).zone, Zone::Hand);

    let mut game = scenario(p);
    let crab = put(&mut game, p, "Sharktocrab", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let strength = put(&mut game, p, "Stony Strength", Zone::Hand);
    cast(&mut game, strength, Some(Target::Card(crab)));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    settle(&mut game);
    assert!(game.object_view(enemy).tapped);
    game.begin_step(Step::End);
    game.give_priority();
    advance_until(&mut game, |game| game.state.active != p);
    assert!(game.object_view(enemy).tapped);
}

#[test]
fn applied_biomancy_can_grow_one_creature_and_return_another() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let rival = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    let spell = put(&mut game, p, "Applied Biomancy", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(rival),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    let mut departed = game.clone();
    departed.move_object(rival, Zone::Exile);
    settle(&mut departed);
    assert_eq!(stats(&departed, ally), (3, 3));
    assert_eq!(departed.object_view(rival).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(stats(&game, ally), (3, 3));
    assert_eq!(game.object_view(rival).zone, Zone::Hand);
}

#[test]
fn biogenic_ooze_makes_tokens_and_grows_only_its_controllers_oozes() {
    let p = Player::P0;
    let mut game = scenario(p);
    let ooze = put(&mut game, p, "Biogenic Ooze", Zone::Hand);
    let other_ooze = put(&mut game, p.other(), "Biogenic Ooze", Zone::Battlefield);
    let bear = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    cast(&mut game, ooze, None);
    settle(&mut game);
    assert_eq!(game.controlled_token_ids(p).count(), 1);
    activate(&mut game, ooze, 0, &[]);
    settle(&mut game);
    let tokens: Vec<_> = game.controlled_token_ids(p).collect();
    assert_eq!(tokens.len(), 2);
    for &card in &tokens {
        assert_eq!(stats(&game, card), (2, 2));
    }
    game.begin_step(Step::End);
    game.give_priority();
    game.prepare_triggers();
    settle(&mut game);
    for card in tokens {
        assert!(game.object_view(card).has_subtype("Ooze"));
        assert_eq!(stats(&game, card), (3, 3));
        assert_eq!(game.counter_count(card, CounterKind::PlusOne), 1);
    }
    assert_eq!(stats(&game, ooze), (3, 3));
    assert_eq!(stats(&game, other_ooze), (2, 2));
    assert_eq!(stats(&game, bear), (2, 2));
}

#[test]
fn bolrac_and_saruli_pay_additional_costs_with_other_exact_creatures() {
    let p = Player::P0;
    let mut game = scenario(p);
    let saruli = put(&mut game, p, "Saruli Caretaker", Zone::Battlefield);
    let bolrac = put(&mut game, p, "Bolrac-Clan Crusher", Zone::Battlefield);
    let donor = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.add_counter(donor, CounterKind::PlusOne, 1);
    game.add_counter(donor, CounterKind::Charge, 1);
    game.add_counter(enemy, CounterKind::PlusOne, 1);
    let production = [0, 0, 1, 0, 0, 0];
    act(
        &mut game,
        Action::AnnounceMana {
            card: saruli,
            ability: 0,
            production,
            counter_payment: Counters::default(),
        },
    );
    let saruli_ref = game.object_ref(saruli);
    reject(
        &mut game,
        Action::ChooseAdditionalCost { object: saruli_ref },
    );
    let donor_ref = game.object_ref(donor);
    act(
        &mut game,
        Action::ChooseAdditionalCost { object: donor_ref },
    );
    pay(&mut game);
    assert!(game.object_view(saruli).tapped);
    assert!(game.object_view(donor).tapped);
    assert_eq!(
        game.state.players[p.index()].mana[ChoiceColor::Black.index()],
        9
    );
    assert!(game.keywords(saruli).contains(Keywords::DEFENDER));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: bolrac,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    let damage = Action::ChooseTarget {
        target: Target::Player(p.other()),
    };
    if game.legal_actions().contains(&damage) {
        act(&mut game, damage.clone());
    }
    let enemy_ref = game.object_ref(enemy);
    for (object, counter) in [
        (enemy_ref, CounterKind::PlusOne),
        (donor_ref, CounterKind::Charge),
    ] {
        reject(
            &mut game,
            Action::ChooseCreatureCounterCost { object, counter },
        );
    }
    act(
        &mut game,
        Action::ChooseCreatureCounterCost {
            object: donor_ref,
            counter: CounterKind::PlusOne,
        },
    );
    if game.legal_actions().contains(&damage) {
        act(&mut game, damage);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(bolrac).tapped);
    assert_eq!(game.counter_count(donor, CounterKind::PlusOne), 0);
    assert_eq!(game.counter_count(donor, CounterKind::Charge), 1);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 18);
}

#[test]
fn charging_war_boar_and_gatebreaker_ram_track_live_control() {
    let p = Player::P0;
    let mut game = scenario(p);
    let boar = put(&mut game, p, "Charging War Boar", Zone::Battlefield);
    let ram = put(&mut game, p, "Gatebreaker Ram", Zone::Battlefield);
    let domri = put(
        &mut game,
        p.other(),
        "Domri, Anarch of Bolas",
        Zone::Battlefield,
    );
    game.add_counter(domri, CounterKind::Loyalty, 3);
    let first = put(&mut game, p, "Gruul Guildgate", Zone::Battlefield);
    let second = put(&mut game, p.other(), "Simic Guildgate", Zone::Battlefield);
    assert_eq!(stats(&game, boar), (3, 1));
    assert!(game.keywords(boar).contains(Keywords::HASTE));
    assert!(!game.keywords(boar).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&game, ram), (3, 3));
    assert!(!game.keywords(ram).contains(Keywords::VIGILANCE));
    game.change_controller(game.object_ref(domri), p);
    assert_eq!(stats(&game, boar), (5, 2));
    assert!(game.keywords(boar).contains(Keywords::TRAMPLE));
    game.move_object(domri, Zone::Exile);
    game.change_controller(game.object_ref(second), p);
    assert_eq!(stats(&game, ram), (4, 4));
    assert!(
        game.keywords(ram)
            .contains(Keywords::TRAMPLE.union(Keywords::VIGILANCE))
    );
    game.move_object(first, Zone::Exile);
    assert_eq!(stats(&game, ram), (3, 3));
    assert!(!game.keywords(ram).contains(Keywords::TRAMPLE));
}

#[test]
fn cindervines_triggers_for_the_rival_and_damages_the_destroyed_targets_controller() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let vines = put(&mut game, p, "Cindervines", Zone::Battlefield);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    let creature = put(&mut game, p.other(), "Bear Cub", Zone::Hand);
    let artifact = put(&mut game, p, "Springleaf Drum", Zone::Battlefield);
    game.change_controller(game.object_ref(artifact), p.other());
    cast(&mut game, creature, None);
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 20);
    cast(&mut game, shock, Some(Target::Player(p)));
    settle(&mut game);
    assert_eq!(game.state.players[p.other().index()].life, 19);
    assert_eq!(game.state.players[p.index()].life, 18);
    act(&mut game, Action::Pass);
    activate(&mut game, vines, 0, &[Target::Card(artifact)]);
    assert_eq!(game.object_view(vines).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.other().index()].life, 17);
}

#[test]
fn clan_guildmage_stops_exact_blockers_and_animates_a_land_with_its_original_type() {
    let p = Player::P0;
    let mut game = scenario(p);
    let keeper = put(&mut game, p, "Clan Guildmage", Zone::Battlefield);
    let creature = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, p, "Forest", Zone::Battlefield);
    activate(&mut game, keeper, 0, &[Target::Card(creature)]);
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::CANT_BLOCK));
    game.state.objects[keeper as usize].tapped = false;
    activate(&mut game, keeper, 1, &[Target::Card(land)]);
    settle(&mut game);
    assert_eq!(stats(&game, land), (4, 4));
    assert!(game.keywords(land).contains(Keywords::HASTE));
    for subtype in ["Elemental", "Forest"] {
        assert!(game.object_view(land).has_subtype(subtype));
    }
}

#[test]
fn frilled_mystic_flashes_and_its_trigger_can_counter_or_leave_a_spell() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let spell = put(&mut game, p.other(), "Grizzly Bears", Zone::Hand);
    let mystic = put(&mut game, p, "Frilled Mystic", Zone::Hand);
    cast(&mut game, spell, None);
    act(&mut game, Action::Pass);
    cast(&mut game, mystic, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(mystic).zone, Zone::Battlefield);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Spell(spell),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.object_view(spell).zone, Zone::Battlefield);
    act(&mut game, Action::ChooseOptional { accept: true });
    assert_eq!(game.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn beastmaster_grows_another_attacker_and_sunder_hits_the_defending_players_artifact() {
    let p = Player::P0;
    let mut game = scenario(p);
    let master = put(&mut game, p, "Gruul Beastmaster", Zone::Battlefield);
    let sunder = put(&mut game, p, "Sunder Shaman", Zone::Battlefield);
    let own = put(&mut game, p, "Springleaf Drum", Zone::Battlefield);
    let rival = put(&mut game, p.other(), "Springleaf Drum", Zone::Battlefield);
    let first_blocker = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let second_blocker = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    game.begin_step(Step::BeginCombat);
    game.give_priority();
    advance_until(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: master });
    act(&mut game, Action::Attack { card: sunder });
    act(&mut game, Action::FinishAttackers);
    let grow = Action::ChooseTarget {
        target: Target::Card(sunder),
    };
    advance_until(&mut game, |g| g.legal_actions().contains(&grow));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(master),
        },
    );
    act(&mut game, grow);
    advance_until(&mut game, |g| g.state.pending == Pending::Blockers);
    assert_eq!(stats(&game, sunder), (7, 5));
    let mut double_block = game.clone();
    act(
        &mut double_block,
        Action::Block {
            blocker: first_blocker,
            attacker: sunder,
        },
    );
    reject(
        &mut double_block,
        Action::Block {
            blocker: second_blocker,
            attacker: sunder,
        },
    );
    act(&mut game, Action::FinishBlockers);
    let destroy = Action::ChooseTarget {
        target: Target::Card(rival),
    };
    advance_until(&mut game, |g| g.legal_actions().contains(&destroy));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    act(&mut game, destroy);
    settle(&mut game);
    assert_eq!(game.object_view(rival).zone, Zone::Graveyard);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
}

#[test]
fn ravager_wurm_accepts_only_lands_with_a_nonmana_activation_in_destroy_mode() {
    let p = Player::P0;
    let mut game = scenario(p);
    let wurm = put(&mut game, p, "Ravager Wurm", Zone::Hand);
    let wilds = put(&mut game, p, "Evolving Wilds", Zone::Battlefield);
    let forest = put(&mut game, p.other(), "Forest", Zone::Battlefield);
    let bear = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    cast(&mut game, wurm, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseEntryRiot { counter: true });
    advance_until(&mut game, |g| {
        matches!(g.state.pending, Pending::Modes { .. })
    });
    let mut fight = game.clone();
    act(&mut fight, Action::ChooseMode { mode: 1 });
    act(
        &mut fight,
        Action::ChooseTarget {
            target: Target::Card(bear),
        },
    );
    settle(&mut fight);
    assert_eq!(fight.object_view(bear).zone, Zone::Graveyard);
    assert_eq!(fight.object_view(wurm).damage, 2);
    act(&mut game, Action::ChooseMode { mode: 2 });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(forest),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wilds),
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(wilds).zone, Zone::Graveyard);
}

#[test]
fn savage_smash_boosts_its_fighter_before_damage_and_titanic_brawl_checks_counters() {
    let p = Player::P0;
    let mut game = scenario(p);
    let smash = put(&mut game, p, "Savage Smash", Zone::Hand);
    let own = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    announce(&mut game, smash, &[Target::Card(own), Target::Card(enemy)]);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(stats(&game, own), (4, 4));
    let brawl = put(&mut game, p, "Titanic Brawl", Zone::Hand);
    let second = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 0];
    reject(&mut game, Action::AnnounceCast { card: brawl });
    game.add_counter(own, CounterKind::PlusOne, 1);
    announce(&mut game, brawl, &[Target::Card(own), Target::Card(second)]);
    settle(&mut game);
    assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn silhana_wayfinder_selects_a_land_or_creature_from_its_top_four() {
    let p = Player::P0;
    let mut game = scenario(p);
    let wayfinder = put(&mut game, p, "Silhana Wayfinder", Zone::Hand);
    let unseen = put(&mut game, p, "Forest", Zone::Library);
    let creature = put(&mut game, p, "Bear Cub", Zone::Library);
    let land = put(&mut game, p, "Island", Zone::Library);
    let spell = put(&mut game, p, "Shock", Zone::Library);
    put(&mut game, p, "Opt", Zone::Library);
    cast(&mut game, wayfinder, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    for card in [unseen, spell] {
        reject(&mut game, Action::SelectLibrary { card });
    }
    let mut declined = game.clone();
    act(&mut declined, Action::FinishLibrarySelection);
    assert_eq!(
        declined.state.players[p.index()].library.last(),
        Some(&unseen)
    );
    act(&mut game, Action::SelectLibrary { card: land });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.state.players[p.index()].library.last(), Some(&land));
    assert_eq!(game.object_view(creature).zone, Zone::Library);
}

#[test]
fn sphinx_is_all_colors_and_only_monocolored_opposing_sources_lose_the_target() {
    let p = Player::P0;
    let mut game = scenario(p.other());
    let sphinx = put(&mut game, p, "Sphinx of the Guildpact", Zone::Battlefield);
    let shock = put(&mut game, p.other(), "Shock", Zone::Hand);
    let mortify = put(&mut game, p.other(), "Mortify", Zone::Hand);
    assert_eq!(
        Card::from_name("Sphinx of the Guildpact").unwrap().colors(),
        31
    );
    assert_eq!(stats(&game, sphinx), (5, 5));
    assert!(game.keywords(sphinx).contains(Keywords::FLYING));
    let mut mono = game.clone();
    act(&mut mono, Action::AnnounceCast { card: shock });
    reject(
        &mut mono,
        Action::ChooseTarget {
            target: Target::Card(sphinx),
        },
    );
    cast(&mut game, mortify, Some(Target::Card(sphinx)));
    settle(&mut game);
    assert_eq!(game.object_view(sphinx).zone, Zone::Graveyard);
}

fn announce_split(game: &mut Game, card: CardId, half: SplitHalf) {
    act(
        game,
        Action::AnnounceSplit {
            card,
            half,
            method: CastMethod::Normal,
            flash_surcharge: false,
        },
    );
    if matches!(game.state.pending, Pending::SpellCost { .. }) {
        choose(game, |a| matches!(a, Action::ChooseSpellCost { .. }));
    }
}

fn choose_split_targets(game: &mut Game, targets: &[Target]) {
    for &target in targets {
        act(game, Action::ChooseTarget { target });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
}

#[test]
fn collision_and_colossus_select_distinct_faces_and_check_hybrid_payment() {
    let p = Player::P0;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Collision // Colossus", Zone::Hand);
    let flyer = put(
        &mut game,
        p.other(),
        "Warden of Evos Isle",
        Zone::Battlefield,
    );
    let ally = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    assert_eq!(
        Card::from_name("Collision // Colossus")
            .unwrap()
            .fixed_mana_value(),
        4
    );
    let mut growth = game.clone();
    growth.state.players[p.index()].mana = [0, 0, 0, 1, 1, 0];
    announce_split(&mut growth, spell, SplitHalf::Right);
    choose_split_targets(&mut growth, &[Target::Card(ally)]);
    settle(&mut growth);
    assert_eq!(stats(&growth, ally), (6, 4));
    assert!(growth.keywords(ally).contains(Keywords::TRAMPLE));
    game.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
    announce_split(&mut game, spell, SplitHalf::Left);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    choose_split_targets(&mut game, &[Target::Card(flyer)]);
    settle(&mut game);
    assert_eq!(game.object_view(flyer).zone, Zone::Graveyard);
    assert_eq!(
        game.object_view(spell).card,
        Card::from_name("Collision // Colossus").unwrap()
    );
}

#[test]
fn incubation_selects_privately_and_incongruity_gives_the_stolen_targets_controller_a_token() {
    let p = Player::P1;
    let mut game = scenario(p);
    let spell = put(&mut game, p, "Incubation // Incongruity", Zone::Hand);
    let target = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(target), p.other());
    let unseen = put(&mut game, p, "Hill Giant", Zone::Library);
    let card = put(&mut game, p, "Grizzly Bears", Zone::Library);
    for _ in 0..4 {
        put(&mut game, p, "Island", Zone::Library);
    }
    let mut exile = game.clone();
    announce_split(&mut exile, spell, SplitHalf::Right);
    choose_split_targets(&mut exile, &[Target::Card(target)]);
    settle(&mut exile);
    assert_eq!(exile.object_view(target).zone, Zone::Exile);
    assert_eq!(exile.controlled_token_ids(p).count(), 0);
    let token = exile.controlled_token_ids(p.other()).next().unwrap();
    assert_eq!(stats(&exile, token), (3, 3));
    assert!(exile.object_view(token).has_subtype("Frog"));
    assert!(exile.object_view(token).has_subtype("Lizard"));

    game.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    announce_split(&mut game, spell, SplitHalf::Left);
    choose_split_targets(&mut game, &[]);
    pass_pair(&mut game);
    reject(&mut game, Action::SelectLibrary { card: unseen });
    act(&mut game, Action::SelectLibrary { card });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    assert_eq!(game.object_view(card).zone, Zone::Hand);
}

#[test]
fn repudiate_counters_an_exact_ability_and_replicate_copies_only_owned_side_characteristics() {
    let p = Player::P0;
    let mut game = scenario(p);
    let split = put(&mut game, p, "Repudiate // Replicate", Zone::Hand);
    let ally = put(&mut game, p, "Warden of Evos Isle", Zone::Battlefield);
    let enemy = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let wilds = put(&mut game, p, "Evolving Wilds", Zone::Battlefield);
    game.add_counter(ally, CounterKind::PlusOne, 1);
    let mut copied = game.clone();
    announce_split(&mut copied, split, SplitHalf::Right);
    reject(
        &mut copied,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_split_targets(&mut copied, &[Target::Card(ally)]);
    settle(&mut copied);
    let token = copied.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&copied, token), (2, 2));
    assert_eq!(copied.counter_count(token, CounterKind::PlusOne), 0);
    assert!(copied.keywords(token).contains(Keywords::FLYING));

    activate(&mut game, wilds, 0, &[]);
    let search = game.state.stack.last().unwrap().id;
    game.state.players[p.index()].mana = [0, 1, 0, 0, 1, 0];
    announce_split(&mut game, split, SplitHalf::Left);
    choose_split_targets(&mut game, &[Target::Stack(search)]);
    settle(&mut game);
    assert_eq!(game.object_view(wilds).zone, Zone::Graveyard);
    assert_eq!(game.state.players[p.index()].library.len(), 8);
}

#[test]
fn thrash_uses_a_creature_as_damage_source_and_threat_creates_its_trampling_beast() {
    let p = Player::P0;
    let mut game = scenario(p);
    let split = put(&mut game, p, "Thrash // Threat", Zone::Hand);
    let source = put(&mut game, p, "Moss Viper", Zone::Battlefield);
    let victim = put(&mut game, p.other(), "Hill Giant", Zone::Battlefield);
    let mut token = game.clone();
    announce_split(&mut token, split, SplitHalf::Right);
    choose_split_targets(&mut token, &[]);
    settle(&mut token);
    let beast = token.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&token, beast), (4, 4));
    assert!(token.keywords(beast).contains(Keywords::TRAMPLE));

    game.state.players[p.index()].mana = [0, 0, 0, 0, 2, 0];
    announce_split(&mut game, split, SplitHalf::Left);
    choose_split_targets(&mut game, &[Target::Card(source), Target::Card(victim)]);
    settle(&mut game);
    assert_eq!(game.object_view(source).damage, 0);
    assert_eq!(game.object_view(victim).zone, Zone::Graveyard);
}

#[test]
fn domri_chaos_bringer_spends_riot_mana_selects_two_creatures_and_creates_its_emblem() {
    let p = Player::P0;
    let mut game = scenario(p);
    let domri = put(&mut game, p, "Domri, Chaos Bringer", Zone::Hand);
    let elf = put(&mut game, p, "Llanowar Elves", Zone::Hand);
    let first = put(&mut game, p, "Bear Cub", Zone::Library);
    let second = put(&mut game, p, "Grizzly Bears", Zone::Library);
    let noncreature = put(&mut game, p, "Forest", Zone::Library);
    cast(&mut game, domri, None);
    settle(&mut game);
    assert_eq!(game.counter_count(domri, CounterKind::Loyalty), 5);
    let mut find = game.clone();
    activate(&mut find, domri, 1, &[]);
    pass_pair(&mut find);
    reject(&mut find, Action::SelectLibrary { card: noncreature });
    for card in [first, second] {
        act(&mut find, Action::SelectLibrary { card });
    }
    if find
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut find, Action::FinishLibrarySelection);
    }
    assert_eq!(find.object_view(first).zone, Zone::Hand);
    assert_eq!(find.object_view(second).zone, Zone::Hand);
    assert_eq!(find.counter_count(domri, CounterKind::Loyalty), 2);

    let mut ultimate = game.clone();
    ultimate.add_counter(domri, CounterKind::Loyalty, 3);
    activate(&mut ultimate, domri, 2, &[]);
    settle(&mut ultimate);
    assert_eq!(ultimate.object_view(domri).zone, Zone::Graveyard);
    ultimate.state.active = p.other();
    ultimate.begin_step(Step::End);
    ultimate.give_priority();
    ultimate.prepare_triggers();
    settle(&mut ultimate);
    let beast = ultimate.controlled_token_ids(p).next().unwrap();
    assert_eq!(stats(&ultimate, beast), (4, 4));
    assert!(ultimate.keywords(beast).contains(Keywords::TRAMPLE));

    game.state.players[p.index()].mana = [0; 6];
    activate(&mut game, domri, 0, &[]);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 0, 0, 0, 1, 0],
        },
    );
    cast(&mut game, elf, None);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseEntryRiot { counter: true });
    assert_eq!(game.counter_count(elf, CounterKind::PlusOne), 1);
}

#[test]
fn nodorog_can_find_city_smasher_without_shuffling_and_the_walker_has_three_distinct_effects() {
    let p = Player::P0;
    let mut game = scenario(p);
    let nodorog = put(&mut game, p, "Domri's Nodorog", Zone::Hand);
    let domri = put(&mut game, p, "Domri, City Smasher", Zone::Graveyard);
    let rival = put(&mut game, p.other(), "Bear Cub", Zone::Battlefield);
    let original = game.state.players[p.index()].library.clone();
    cast(&mut game, nodorog, None);
    pass_pair(&mut game);
    assert!(game.keywords(nodorog).contains(Keywords::TRAMPLE));
    pass_pair(&mut game);
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    choose_search(&mut game, domri);
    assert_eq!(game.state.players[p.index()].library, original);
    cast(&mut game, domri, None);
    settle(&mut game);
    assert_eq!(game.counter_count(domri, CounterKind::Loyalty), 4);
    let mut damage = game.clone();
    activate(&mut damage, domri, 1, &[Target::Card(rival)]);
    settle(&mut damage);
    assert_eq!(damage.object_view(rival).zone, Zone::Graveyard);
    let mut counters = game.clone();
    let ally = put(&mut counters, p, "Bear Cub", Zone::Battlefield);
    counters.add_counter(domri, CounterKind::Loyalty, 4);
    activate(&mut counters, domri, 2, &[]);
    settle(&mut counters);
    assert_eq!(counters.counter_count(ally, CounterKind::PlusOne), 3);
    assert!(counters.keywords(ally).contains(Keywords::TRAMPLE));
    assert_eq!(counters.counter_count(rival, CounterKind::PlusOne), 0);
    activate(&mut game, domri, 0, &[]);
    settle(&mut game);
    assert_eq!(stats(&game, nodorog), (6, 3));
    assert!(game.keywords(nodorog).contains(Keywords::HASTE));
}

#[test]
fn gruul_and_simic_lockets_produce_either_color_and_sacrifice_for_mixed_hybrid_costs() {
    let p = Player::P1;
    for (name, colors) in [
        ("Gruul Locket", [ChoiceColor::Red, ChoiceColor::Green]),
        ("Simic Locket", [ChoiceColor::Green, ChoiceColor::Blue]),
    ] {
        let mut game = scenario(p);
        let locket = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, locket, None);
        settle(&mut game);
        for color in colors {
            let mut branch = game.clone();
            let mut production = [0; 6];
            production[color.index()] = 1;
            tap_for(&mut branch, locket, production);
            assert!(branch.object_view(locket).tapped);
        }
        let mut mixed = [0; 6];
        for color in colors {
            mixed[color.index()] = 2;
        }
        game.state.players[p.index()].mana = mixed;
        activate(&mut game, locket, 1, &[]);
        assert_eq!(game.object_view(locket).zone, Zone::Graveyard);
        settle(&mut game);
        assert_eq!(game.state.players[p.index()].cards_drawn_this_turn, 2);
        assert_eq!(game.state.players[p.index()].mana, [0; 6]);
    }
}

#[test]
fn hydroid_krasis_cast_trigger_rounds_down_and_survives_countering_the_creature_spell() {
    let p = Player::P0;
    let mut game = scenario(p);
    let krasis = put(&mut game, p, "Hydroid Krasis", Zone::Hand);
    let counter = put(&mut game, p.other(), "Counterspell", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: krasis });
    act(&mut game, Action::ChooseX { value: 5 });
    pay(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    let mut stopped = game.clone();
    act(&mut stopped, Action::Pass);
    cast(&mut stopped, counter, Some(Target::Spell(krasis)));
    settle(&mut stopped);
    assert_eq!(stopped.object_view(krasis).zone, Zone::Graveyard);
    assert_eq!(stopped.state.players[p.index()].life, 22);
    assert_eq!(stopped.state.players[p.index()].cards_drawn_this_turn, 2);
    settle(&mut game);
    assert_eq!(game.counter_count(krasis, CounterKind::PlusOne), 5);
    assert_eq!(stats(&game, krasis), (5, 5));
    assert!(
        game.keywords(krasis)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
}

#[test]
fn vannifar_sacrifices_another_creature_at_sorcery_speed_and_searches_exactly_one_higher() {
    let p = Player::P0;
    let mut game = scenario(p);
    let speaker = put(&mut game, p, "Prime Speaker Vannifar", Zone::Battlefield);
    let donor = put(&mut game, p, "Bear Cub", Zone::Battlefield);
    let wrong = put(&mut game, p, "Hill Giant", Zone::Library);
    let right = put(&mut game, p, "Warden of Evos Isle", Zone::Library);
    let announcement = Action::AnnounceActivate {
        card: speaker,
        ability: 0,
        counter_payment: Counters::default(),
    };
    let mut off_turn = game.clone();
    off_turn.state.active = p.other();
    reject(&mut off_turn, announcement.clone());
    act(&mut game, announcement);
    let self_reference = game.object_ref(speaker);
    reject(
        &mut game,
        Action::ChooseAdditionalCost {
            object: self_reference,
        },
    );
    let payment = game.object_ref(donor);
    act(&mut game, Action::ChooseAdditionalCost { object: payment });
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert!(game.object_view(speaker).tapped);
    assert_eq!(game.object_view(donor).zone, Zone::Graveyard);
    pass_pair(&mut game);
    reject(&mut game, Action::ChooseSearch { card: wrong });
    choose_search(&mut game, right);
    assert_eq!(game.object_view(right).zone, Zone::Battlefield);
}

#[test]
fn rna_guild_reprints_preserve_their_canonical_ids_and_gameplay() {
    let p = Player::P0;
    for (name, id) in [
        ("Biogenic Upgrade", 416),
        ("Breeding Pool", 543),
        ("Forest", 4),
        ("Gift of Strength", 10258),
        ("Godless Shrine", 1815),
        ("Gruul Guildgate", 1895),
        ("Mammoth Spider", 10790),
        ("Mortify", 2856),
        ("Orzhov Guildgate", 3045),
        ("Simic Guildgate", 3876),
        ("Stomping Ground", 4161),
    ] {
        assert_eq!(
            Card::from_name(name),
            Some(Card::from_catalogue_id(id)),
            "{name}"
        );
    }
    for (name, colors) in [
        ("Gruul Guildgate", [ChoiceColor::Red, ChoiceColor::Green]),
        ("Orzhov Guildgate", [ChoiceColor::White, ChoiceColor::Black]),
        ("Simic Guildgate", [ChoiceColor::Green, ChoiceColor::Blue]),
    ] {
        let mut game = scenario(p);
        let gate = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: gate });
        assert!(game.object_view(gate).tapped);
        assert!(game.object_view(gate).has_subtype("Gate"));
        game.state.objects[gate as usize].tapped = false;
        for color in colors {
            let mut branch = game.clone();
            let mut production = [0; 6];
            production[color.index()] = 1;
            tap_for(&mut branch, gate, production);
        }
    }
    for name in ["Breeding Pool", "Godless Shrine", "Stomping Ground"] {
        let mut game = scenario(p);
        let land = put(&mut game, p, name, Zone::Hand);
        act(&mut game, Action::PlayLand { card: land });
        let mut declined = game.clone();
        act(&mut declined, Action::ChooseEntryLife { pay: false });
        assert!(declined.object_view(land).tapped);
        act(&mut game, Action::ChooseEntryLife { pay: true });
        assert!(!game.object_view(land).tapped);
        assert_eq!(game.state.players[p.index()].life, 18);
    }
    let mut game = scenario(p);
    let forest = put(&mut game, p, "Forest", Zone::Hand);
    act(&mut game, Action::PlayLand { card: forest });
    assert!(!game.object_view(forest).tapped);
    act(&mut game, Action::TapMana { card: forest });
    let spider = put(&mut game, p, "Mammoth Spider", Zone::Hand);
    let gift = put(&mut game, p, "Gift of Strength", Zone::Hand);
    let upgrade = put(&mut game, p, "Biogenic Upgrade", Zone::Hand);
    let mortify = put(&mut game, p, "Mortify", Zone::Hand);
    let enchantment = put(&mut game, p.other(), "Glorious Anthem", Zone::Battlefield);
    cast(&mut game, spider, None);
    settle(&mut game);
    assert_eq!(stats(&game, spider), (3, 5));
    assert!(game.keywords(spider).contains(Keywords::REACH));
    game.add_counter(spider, CounterKind::PlusOne, 1);
    act(&mut game, Action::AnnounceCast { card: upgrade });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(spider),
        },
    );
    if game
        .legal_actions()
        .contains(&Action::AllocateTargetAmount { amount: 3 })
    {
        act(&mut game, Action::AllocateTargetAmount { amount: 3 });
    }
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(spider, CounterKind::PlusOne), 8);
    cast(&mut game, gift, Some(Target::Card(spider)));
    settle(&mut game);
    assert_eq!(stats(&game, spider), (14, 16));
    cast(&mut game, mortify, Some(Target::Card(enchantment)));
    settle(&mut game);
    assert_eq!(game.object_view(enchantment).zone, Zone::Graveyard);
}
