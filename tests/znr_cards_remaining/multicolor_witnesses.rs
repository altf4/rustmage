use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}
fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}
fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}
fn pay_pending(game: &mut Game) {
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}
fn until(game: &mut Game, ready: impl Fn(&Game) -> bool) {
    for _ in 0..96 {
        if ready(game) {
            return;
        }
        if game.state.pending == Pending::Damage {
            let range = game.damage_assignment_range().unwrap();
            act(
                game,
                Action::AssignDamage {
                    target: range.target,
                    amount: range.maximum,
                },
            );
        } else {
            choose(game, |action| {
                matches!(
                    action,
                    Action::Pass
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                        | Action::PutTrigger { .. }
                )
            });
        }
    }
    panic!("expected combat or turn boundary");
}

#[test]
fn akiri_draws_once_for_equipped_attackers_and_can_detach_foreign_equipment() {
    let player = Player::P0;
    let mut game = scenario(player);
    let akiri = put(
        &mut game,
        player,
        "Akiri, Fearless Voyager",
        Zone::Battlefield,
    );
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let enemy = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let first = put(
        &mut game,
        player.other(),
        "Goldvein Pick",
        Zone::Battlefield,
    );
    let second = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let wrong_bearer = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    for (equipment, bearer) in [(first, bear), (second, akiri), (wrong_bearer, enemy)] {
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(bearer)));
    }
    until(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [bear, akiri] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 0];
    act(&mut game, activate(akiri, 0));
    pay(&mut game);
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::DeclineEffectPayment);
    assert!(decline.object_view(first).attached_to.is_some());
    assert!(
        !decline
            .object_view(bear)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    let wrong = Action::ChooseEffectObject {
        object: game.object_ref(wrong_bearer),
    };
    reject(&mut game, wrong);
    let pick = Action::ChooseEffectObject {
        object: game.object_ref(first),
    };
    act(&mut game, pick);
    settle(&mut game);
    assert!(game.object_view(first).attached_to.is_none());
    assert!(game.object_view(second).attached_to.is_some());
    assert!(game.object_view(bear).tapped);
    assert!(
        game.object_view(bear)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
    assert!(
        !game
            .object_view(akiri)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn grakmaw_gains_only_from_marked_other_creatures_and_leaves_a_sampled_token() {
    let player = Player::P0;
    let mut game = scenario(player);
    let grakmaw = put(&mut game, player, "Grakmaw, Skyclave Ravager", Zone::Hand);
    let marked = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let unmarked = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    game.add_counter(marked, CounterKind::PlusOne, 1);
    cast(&mut game, grakmaw, None);
    settle(&mut game);
    assert_eq!(game.counter_count(grakmaw, CounterKind::PlusOne), 3);
    for (victim, count) in [(unmarked, 3), (marked, 4), (grakmaw, 0)] {
        let murder = put(&mut game, player, "Murder", Zone::Hand);
        cast(&mut game, murder, Some(Target::Card(victim)));
        settle(&mut game);
        assert_eq!(game.counter_count(grakmaw, CounterKind::PlusOne), count);
    }
    let tokens: Vec<_> = game.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 1);
    let hydra = tokens[0];
    assert_eq!(game.object_view(hydra).card.identity(), "@token/znr-hydra");
    assert_eq!(stats(&game, hydra), (4, 4));
    assert_eq!(game.counter_count(hydra, CounterKind::PlusOne), 0);
}

#[test]
fn kaza_freezes_the_wizard_count_and_spends_it_on_only_the_next_matching_cast() {
    let player = Player::P1;
    let mut game = scenario(player);
    let kaza = put(&mut game, player, "Kaza, Roil Chaser", Zone::Hand);
    let wizard = put(&mut game, player, "Academy Loremaster", Zone::Battlefield);
    let warrior = put(&mut game, player, "Cliffhaven Sell-Sword", Zone::Hand);
    let first = put(&mut game, player, "Divination", Zone::Hand);
    let next = put(&mut game, player, "Divination", Zone::Hand);
    cast(&mut game, kaza, None);
    settle(&mut game);
    assert!(
        game.object_view(kaza)
            .keywords
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    act(&mut game, activate(kaza, 0));
    pay_pending(&mut game);
    settle(&mut game);
    assert!(game.object_view(kaza).tapped);
    assert!(game.move_object(wizard, Zone::Hand).moved);
    cast(&mut game, warrior, None);
    settle(&mut game);

    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut game, first, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
    reject(&mut game, Action::AnnounceCast { card: next });
}

#[test]
fn linvala_requires_a_full_party_and_both_sacrifice_choices_protect_only_existing_allies() {
    let player = Player::P0;
    let mut game = scenario(player);
    let linvala = put(
        &mut game,
        player,
        "Linvala, Shield of Sea Gate",
        Zone::Battlefield,
    );
    put(
        &mut game,
        player,
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    let warrior = put(
        &mut game,
        player,
        "Cliffhaven Sell-Sword",
        Zone::Battlefield,
    );
    let threat = put(
        &mut game,
        player.other(),
        "Llanowar Elves",
        Zone::Battlefield,
    );
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    assert!(
        game.object_view(linvala)
            .keywords
            .contains(Keywords::FLYING)
    );
    let mut no_party = game.clone();
    assert!(no_party.move_object(warrior, Zone::Hand).moved);
    pass_pair(&mut no_party);
    assert!(!no_party.legal_actions().contains(&target(threat)));

    for (pick_first, keyword) in [
        (true, Keywords::HEXPROOF),
        (false, Keywords::INDESTRUCTIBLE),
    ] {
        let mut sacrifice = game.clone();
        act(&mut sacrifice, activate(linvala, 0));
        pay_pending(&mut sacrifice);
        assert_eq!(sacrifice.object_view(linvala).zone, Zone::Graveyard);
        pass_pair(&mut sacrifice);
        act(
            &mut sacrifice,
            Action::ChooseOptional { accept: pick_first },
        );
        settle(&mut sacrifice);
        let late = put(&mut sacrifice, player, "Grizzly Bears", Zone::Battlefield);
        assert!(sacrifice.object_view(warrior).keywords.contains(keyword));
        assert!(!sacrifice.object_view(late).keywords.contains(keyword));
        assert!(!sacrifice.object_view(threat).keywords.contains(keyword));
    }

    pass_pair(&mut game);
    reject(&mut game, target(land));
    act(&mut game, target(threat));
    settle(&mut game);
    assert!(game.combat_restricted(threat, true) && game.combat_restricted(threat, false));
    until(&mut game, |g| {
        g.state.active == player.other() && g.state.step == Step::Upkeep
    });
    reject(&mut game, Action::TapMana { card: threat });
    assert!(game.combat_restricted(threat, true) && game.combat_restricted(threat, false));
    until(&mut game, |g| {
        g.state.active == player && g.state.step == Step::Upkeep
    });
    assert!(!game.combat_restricted(threat, true) && !game.combat_restricted(threat, false));
}

#[test]
fn nahiri_attaches_once_across_doubled_tokens_and_her_other_loyalty_options_use_equipment() {
    let player = Player::P0;
    let mut game = scenario(player);
    let nahiri = put(
        &mut game,
        player,
        "Nahiri, Heir of the Ancients",
        Zone::Hand,
    );
    let first = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let second = put(&mut game, player, "Goldvein Pick", Zone::Battlefield);
    let enemy = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
    let equipment_card = put(&mut game, player, "Swiftfoot Boots", Zone::Library);
    let creature_card = put(&mut game, player, "Grizzly Bears", Zone::Library);
    cast(&mut game, nahiri, None);
    settle(&mut game);
    assert_eq!(game.counter_count(nahiri, CounterKind::Loyalty), 4);
    let mut plus = game.clone();
    put(&mut plus, player, "Doubling Season", Zone::Battlefield);
    act(&mut plus, activate(nahiri, 0));
    pay_pending(&mut plus);
    pass_pair(&mut plus);
    let tokens: Vec<_> = plus.controlled_token_ids(player).collect();
    assert_eq!(tokens.len(), 2);
    let chosen = plus.object_ref(tokens[1]);
    act(
        &mut plus,
        Action::ChooseEquipmentRecipient { recipient: chosen },
    );
    let equipment = plus.object_ref(first);
    act(
        &mut plus,
        Action::ChooseEquipmentAttachment {
            equipment: Some(equipment),
        },
    );
    settle(&mut plus);
    assert_eq!(plus.object_view(first).attached_to, Some(chosen));
    assert!(plus.object_view(second).attached_to.is_none());
    assert_eq!(plus.counter_count(nahiri, CounterKind::Loyalty), 5);

    let mut discover = game.clone();
    act(&mut discover, activate(nahiri, 1));
    pay_pending(&mut discover);
    pass_pair(&mut discover);
    assert!(discover.observe(player.other()).library_selection.is_none());
    reject(
        &mut discover,
        Action::SelectLibrary {
            card: creature_card,
        },
    );
    act(
        &mut discover,
        Action::SelectLibrary {
            card: equipment_card,
        },
    );
    act(&mut discover, Action::FinishLibrarySelection);
    settle(&mut discover);
    assert_eq!(discover.object_view(equipment_card).zone, Zone::Hand);
    assert_eq!(discover.counter_count(nahiri, CounterKind::Loyalty), 2);

    act(&mut game, activate(nahiri, 2));
    act(&mut game, target(enemy));
    pay_pending(&mut game);
    let mut fewer = game.clone();
    assert!(fewer.move_object(second, Zone::Graveyard).moved);
    settle(&mut fewer);
    assert_eq!(fewer.object_view(enemy).damage, 2);
    settle(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.counter_count(nahiri, CounterKind::Loyalty), 1);
}

#[test]
fn omnath_draws_on_entry_then_tracks_the_first_three_landfall_resolutions_only() {
    let player = Player::P1;
    let mut game = scenario(player);
    let omnath = put(&mut game, player, "Omnath, Locus of Creation", Zone::Hand);
    let enemy = put(
        &mut game,
        player.other(),
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    let friendly = put(
        &mut game,
        player,
        "Liliana, Dreadhorde General",
        Zone::Battlefield,
    );
    for walker in [enemy, friendly] {
        game.add_counter(walker, CounterKind::Loyalty, 6);
    }
    cast(&mut game, omnath, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    game.state.players[player.index()].mana = [0; 6];

    for (number, life, mana, enemy_life, loyalty) in [
        (1, 24, [0; 6], 20, 6),
        (2, 24, [1, 1, 0, 1, 1, 0], 20, 6),
        (3, 24, [1, 1, 0, 1, 1, 0], 16, 2),
        (4, 24, [1, 1, 0, 1, 1, 0], 16, 2),
    ] {
        let land = put(&mut game, player, "Forest", Zone::Hand);
        if number == 1 {
            act(&mut game, Action::PlayLand { card: land });
        } else {
            assert!(game.move_object(land, Zone::Battlefield).moved);
            game.prepare_triggers();
        }
        settle(&mut game);
        assert_eq!(game.state.players[player.index()].life, life);
        assert_eq!(game.state.players[player.index()].mana, mana);
        assert_eq!(game.state.players[player.other().index()].life, enemy_life);
        assert_eq!(game.counter_count(enemy, CounterKind::Loyalty), loyalty);
        assert_eq!(game.counter_count(friendly, CounterKind::Loyalty), 6);
    }
}

#[test]
fn orah_uses_each_departing_clerics_strict_mana_value_including_its_own() {
    let player = Player::P0;
    let mut game = scenario(player);
    let orah = put(
        &mut game,
        player,
        "Orah, Skyclave Hierophant",
        Zone::Battlefield,
    );
    let departing = put(
        &mut game,
        player,
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    let low = put(&mut game, player, "Cleric of Chill Depths", Zone::Graveyard);
    let equal = put(&mut game, player, "Kor Celebrant", Zone::Graveyard);
    let wrong = put(
        &mut game,
        player.other(),
        "Cleric of Chill Depths",
        Zone::Graveyard,
    );
    assert!(game.object_view(orah).keywords.contains(Keywords::LIFELINK));

    let kill = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(departing)));
    pass_pair(&mut game);
    reject(&mut game, target(equal));
    reject(&mut game, target(wrong));
    act(&mut game, target(low));
    settle(&mut game);
    assert_eq!(game.object_view(low).zone, Zone::Battlefield);

    let kill = put(&mut game, player, "Murder", Zone::Hand);
    cast(&mut game, kill, Some(Target::Card(orah)));
    pass_pair(&mut game);
    reject(&mut game, target(orah));
    act(&mut game, target(equal));
    settle(&mut game);
    assert_eq!(game.object_view(equal).zone, Zone::Battlefield);
}

#[test]
fn mace_scales_from_its_own_controllers_party_even_when_the_bearer_is_stolen() {
    let player = Player::P1;
    let mut game = scenario(player);
    let mace = put(&mut game, player, "Ravager's Mace", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let warrior = put(
        &mut game,
        player,
        "Cliffhaven Sell-Sword",
        Zone::Battlefield,
    );
    let cleric = put(
        &mut game,
        player,
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    let foreign = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    cast(&mut game, mace, None);
    pass_pair(&mut game);
    reject(&mut game, target(foreign));
    act(&mut game, target(bear));
    settle(&mut game);
    assert_eq!(stats(&game, bear), (4, 2));
    assert!(game.object_view(bear).keywords.contains(Keywords::MENACE));
    game.record_control(game.object_ref(bear), player.other(), None);
    assert_eq!(stats(&game, bear), (4, 2));
    assert!(game.move_object(cleric, Zone::Hand).moved);
    assert_eq!(stats(&game, bear), (3, 2));
    game.state.players[player.index()].mana = [0, 0, 1, 1, 0, 2];
    act(&mut game, activate(mace, 0));
    reject(&mut game, target(bear));
    act(&mut game, target(warrior));
    pay_pending(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(stats(&game, bear), (2, 2));
    assert_eq!(stats(&game, warrior), (4, 1));
}

#[test]
fn soaring_thought_thief_mills_once_for_the_declared_rogues_and_rechecks_the_threshold() {
    let player = Player::P0;
    let mut game = scenario(player);
    let source = put(
        &mut game,
        player,
        "Soaring Thought-Thief",
        Zone::Battlefield,
    );
    let rogue = put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let grave = put(&mut game, player.other(), "Forest", Zone::Graveyard);
    for _ in 0..5 {
        put(&mut game, player.other(), "Forest", Zone::Graveyard);
    }
    assert!(
        game.object_view(source)
            .keywords
            .contains(Keywords::FLASH.union(Keywords::FLYING))
    );
    assert_eq!(stats(&game, source), (1, 3));
    let original_rogue = stats(&game, rogue);
    until(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [source, rogue, bear] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(game.state.players[player.other().index()].library.len(), 6);
    assert_eq!(stats(&game, source), (2, 3));
    assert_eq!(
        stats(&game, rogue),
        (original_rogue.0 + 1, original_rogue.1)
    );
    assert_eq!(stats(&game, bear), (2, 2));
    assert!(game.move_object(grave, Zone::Exile).moved);
    assert_eq!(stats(&game, source), (1, 3));
    assert_eq!(stats(&game, rogue), original_rogue);
}

#[test]
fn verazol_counts_cast_mana_and_can_copy_a_countered_kicked_spell_after_exact_counter_payment() {
    let player = Player::P0;
    let mut game = scenario(player);
    let verazol = put(&mut game, player, "Verazol, the Split Current", Zone::Hand);
    let research = put(&mut game, player, "Field Research", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card: verazol });
    act(&mut game, Action::ChooseX { value: 2 });
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.counter_count(verazol, CounterKind::PlusOne), 4);
    act(&mut game, Action::AnnounceCast { card: research });
    act(&mut game, Action::ChooseKicker { pay: true });
    pay(&mut game);
    assert_eq!(game.state.stack.len(), 2);
    let counter = put(&mut game, player.other(), "Counterspell", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, counter, Some(Target::Spell(research)));
    pass_pair(&mut game);
    assert_eq!(game.object_view(research).zone, Zone::Graveyard);
    pass_pair(&mut game);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseOptional { accept: false });
    settle(&mut declined);
    assert_eq!(declined.counter_count(verazol, CounterKind::PlusOne), 4);
    assert_eq!(
        declined.state.players[player.index()].cards_drawn_this_turn,
        0
    );
    act(&mut game, Action::ChooseOptional { accept: true });
    if matches!(game.state.pending, Pending::Retarget { .. }) {
        act(&mut game, Action::FinishStackTargets);
    }
    settle(&mut game);
    assert_eq!(game.counter_count(verazol, CounterKind::PlusOne), 2);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
}
