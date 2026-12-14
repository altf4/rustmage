use crate::support::*;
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

fn activate(card: CardId, ability: u16) -> Action {
    Action::AnnounceActivate {
        card,
        ability,
        counter_payment: Counters::default(),
    }
}

fn cast_kicked(game: &mut Game, card: CardId, kicked: bool) {
    act(game, Action::AnnounceCast { card });
    act(game, Action::ChooseKicker { pay: kicked });
    pay(game);
}

fn keep_scry(game: &mut Game, player: Player, expected_size: usize) {
    let choice = game.observe(player).library_choice.unwrap();
    assert_eq!(choice.remaining.len(), expected_size);
    assert!(game.observe(player.other()).library_choice.is_none());
    for view in choice.remaining {
        act(
            game,
            Action::ArrangeLibrary {
                card: view.id,
                destination: LibraryDestination::Top,
            },
        );
    }
}

fn until(game: &mut Game, goal: impl Fn(&Game) -> bool) {
    for _ in 0..72 {
        if goal(game) {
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
                        | Action::PutTrigger { .. }
                        | Action::FinishAttackers
                        | Action::FinishBlockers
                )
            });
        }
    }
    panic!("choice was not reached at {:?}", game.state.step);
}

#[test]
fn anticognition_has_a_soft_counter_and_scries_at_eight_even_against_an_uncounterable_spell() {
    let active = Player::P0;
    let responding = active.other();
    for (card, graveyard, pay_tax) in [
        ("Grizzly Bears", 7, true),
        ("Grizzly Bears", 8, false),
        ("Tyrranax Rex", 8, false),
    ] {
        let mut game = scenario(active);
        for _ in 0..graveyard {
            put(&mut game, active, "Forest", Zone::Graveyard);
        }
        let creature = put(&mut game, active, card, Zone::Hand);
        let counter = put(&mut game, responding, "Anticognition", Zone::Hand);
        cast(&mut game, creature, None);
        game.state.players[active.index()].mana = [0, 0, 0, 0, 0, 2];
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(creature)));
        pass_pair(&mut game);
        if pay_tax {
            choose(&mut game, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
            assert_eq!(game.state.players[active.index()].mana, [0; 6]);
        } else {
            keep_scry(&mut game, responding, 2);
            assert_eq!(game.state.players[active.index()].mana, [0, 0, 0, 0, 0, 2]);
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(creature).zone,
            if pay_tax || card == "Tyrranax Rex" {
                Zone::Battlefield
            } else {
                Zone::Graveyard
            }
        );
    }
}

#[test]
fn blue_modal_land_backs_enter_tapped_and_make_blue_only() {
    let player = Player::P1;
    for (front, back) in [
        ("Beyeen Veil // Beyeen Coast", "Beyeen Coast"),
        ("Glasspool Mimic // Glasspool Shore", "Glasspool Shore"),
        ("Jwari Disruption // Jwari Ruins", "Jwari Ruins"),
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, front, Zone::Hand);
        act(&mut game, Action::PlayLandBack { card });
        assert_eq!(game.object_view(card).name, back);
        assert!(game.object_view(card).tapped);
        game.state.objects[card as usize].tapped = false;
        game.state.players[player.index()].mana = [0; 6];
        choose(&mut game, |action| {
            matches!(action, Action::ActivateMana { card: item, production, .. }
                if *item == card && *production == [0, 1, 0, 0, 0, 0])
        });
        assert_eq!(game.state.players[player.index()].mana, [0, 1, 0, 0, 0, 0]);
    }
}

#[test]
fn beyeen_veil_and_chilling_trap_change_only_their_own_groups_and_trap_requires_a_wizard() {
    let player = Player::P0;
    for wizard_controlled in [false, true] {
        let mut game = scenario(player);
        let ally = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
        let enemy_two = put(&mut game, player.other(), "Serra Angel", Zone::Battlefield);
        let wizard_owner = if wizard_controlled {
            player
        } else {
            player.other()
        };
        put(
            &mut game,
            wizard_owner,
            "Academy Loremaster",
            Zone::Battlefield,
        );
        let veil = put(&mut game, player, "Beyeen Veil // Beyeen Coast", Zone::Hand);
        let trap = put(&mut game, player, "Chilling Trap", Zone::Hand);
        let before = game.state.players[player.index()].library.len();
        cast(&mut game, veil, None);
        settle(&mut game);
        assert_eq!(stats(&game, ally), (2, 2));
        assert_eq!(stats(&game, enemy), (1, 3));
        assert_eq!(stats(&game, enemy_two), (2, 4));
        cast(&mut game, trap, Some(Target::Card(enemy)));
        settle(&mut game);
        assert_eq!(stats(&game, enemy), (-3, 3));
        assert_eq!(stats(&game, enemy_two), (2, 4));
        assert_eq!(
            game.state.players[player.index()].library.len(),
            before - usize::from(wizard_controlled)
        );
    }
}

#[test]
fn bubble_snare_prevents_untap_and_only_taps_on_kicked_entry() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let bear = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        let snare = put(&mut game, player, "Bubble Snare", Zone::Hand);
        act(&mut game, Action::AnnounceCast { card: snare });
        if game
            .legal_actions()
            .contains(&Action::ChooseKicker { pay: kicked })
        {
            act(&mut game, Action::ChooseKicker { pay: kicked });
            act(&mut game, target(bear));
        } else {
            act(&mut game, target(bear));
            act(&mut game, Action::ChooseKicker { pay: kicked });
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(
            game.object_view(snare).attached_to,
            Some(game.object_ref(bear))
        );
        assert_eq!(game.object_view(bear).tapped, kicked);
        game.state.objects[bear as usize].tapped = true;
        until(&mut game, |g| {
            g.state.active == player.other() && g.state.step == Step::Upkeep
        });
        assert!(game.object_view(bear).tapped);
    }
}

#[test]
fn cascade_seer_scries_for_distinct_party_roles_and_deliberate_draws_after_the_scry() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(&mut game, player, "Academy Loremaster", Zone::Battlefield);
    put(&mut game, player, "Brinebarrow Intruder", Zone::Battlefield);
    put(
        &mut game,
        player,
        "Priest of Ancient Lore",
        Zone::Battlefield,
    );
    let seer = put(&mut game, player, "Cascade Seer", Zone::Hand);
    cast(&mut game, seer, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    keep_scry(&mut game, player, 3);
    settle(&mut game);

    let keep = put(&mut game, player, "Island", Zone::Library);
    let bottom = put(&mut game, player, "Swamp", Zone::Library);
    let deliberate = put(&mut game, player, "Deliberate", Zone::Hand);
    cast(&mut game, deliberate, None);
    pass_pair(&mut game);
    assert_eq!(game.object_view(keep).zone, Zone::Library);
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: bottom,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: keep,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(keep).zone, Zone::Hand);
    assert_eq!(game.object_view(bottom).zone, Zone::Library);
}

#[test]
fn charix_taxes_opposing_spells_and_swaps_island_count_between_its_stats() {
    let player = Player::P0;
    let mut game = scenario(player);
    let charix = put(
        &mut game,
        player,
        "Charix, the Raging Isle",
        Zone::Battlefield,
    );
    put(&mut game, player, "Island", Zone::Battlefield);
    put(&mut game, player, "Volatile Fjord", Zone::Battlefield);
    put(&mut game, player.other(), "Island", Zone::Battlefield);
    let shock = put(&mut game, player.other(), "Shock", Zone::Hand);
    act(&mut game, Action::Pass);
    game.state.players[player.other().index()].mana = [0, 0, 0, 1, 0, 0];
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(&mut game, target(charix));
    let mut funded = scenario(player);
    let charix = put(
        &mut funded,
        player,
        "Charix, the Raging Isle",
        Zone::Battlefield,
    );
    put(&mut funded, player, "Island", Zone::Battlefield);
    put(&mut funded, player, "Volatile Fjord", Zone::Battlefield);
    put(&mut funded, player.other(), "Island", Zone::Battlefield);
    let shock = put(&mut funded, player.other(), "Shock", Zone::Hand);
    act(&mut funded, Action::Pass);
    funded.state.players[player.other().index()].mana = [0, 0, 0, 1, 0, 2];
    cast(&mut funded, shock, Some(Target::Card(charix)));
    assert_eq!(funded.state.players[player.other().index()].mana, [0; 6]);
    settle(&mut funded);
    let before = stats(&funded, charix);
    game = funded;
    act(&mut game, activate(charix, 0));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(before, (0, 17));
    assert_eq!(stats(&game, charix), (2, 15));
}

#[test]
fn a_chill_depths_block_freezes_only_its_attacker_and_grasp_mills_the_targets_controller() {
    let player = Player::P0;
    let mut game = scenario(player);
    let blocked = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let unblocked = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let cleric = put(
        &mut game,
        player.other(),
        "Cleric of Chill Depths",
        Zone::Battlefield,
    );
    until(&mut game, |g| g.state.pending == Pending::Attackers);
    for card in [blocked, unblocked] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    until(&mut game, |g| matches!(g.state.pending, Pending::Blockers));
    act(
        &mut game,
        Action::Block {
            blocker: cleric,
            attacker: blocked,
        },
    );
    act(&mut game, Action::FinishBlockers);
    settle(&mut game);
    assert_eq!(
        game.observe(player).next_controller_untap_locks,
        [game.object_ref(blocked)]
    );

    let mut game = scenario(player);
    let bear = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    game.state.objects[bear as usize].tapped = true;
    let spell = put(&mut game, player, "Glacial Grasp", Zone::Hand);
    let before = game.state.players.each_ref().map(|seat| seat.library.len());
    cast(&mut game, spell, Some(Target::Card(bear)));
    settle(&mut game);
    assert_eq!(
        game.state.players[player.index()].library.len(),
        before[player.index()] - 1
    );
    assert_eq!(
        game.state.players[player.other().index()].library.len(),
        before[player.other().index()] - 2
    );
    assert_eq!(
        game.observe(player).next_controller_untap_locks,
        [game.object_ref(bear)]
    );
}

#[test]
fn concerted_defense_and_jwari_disruption_charge_their_exact_distinct_costs() {
    let active = Player::P1;
    let responder = active.other();
    for (counter_name, amount) in [
        ("Concerted Defense", 3),
        ("Jwari Disruption // Jwari Ruins", 1),
    ] {
        let mut game = scenario(active);
        put(
            &mut game,
            responder,
            "Priest of Ancient Lore",
            Zone::Battlefield,
        );
        put(
            &mut game,
            responder,
            "Academy Loremaster",
            Zone::Battlefield,
        );
        put(&mut game, responder, "Farsight Adept", Zone::Battlefield);
        let spell = put(&mut game, active, "Shock", Zone::Hand);
        let counter = put(&mut game, responder, counter_name, Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(responder)));
        game.state.players[active.index()].mana = [0, 0, 0, 0, 0, amount];
        act(&mut game, Action::Pass);
        cast(&mut game, counter, Some(Target::Spell(spell)));
        pass_pair(&mut game);
        let mut declined = game.clone();
        act(&mut declined, Action::DeclineResolutionMana);
        settle(&mut declined);
        assert_eq!(declined.state.players[responder.index()].life, 20);
        choose(&mut game, |action| {
            matches!(action, Action::PayResolutionMana { .. })
        });
        assert_eq!(game.state.players[active.index()].mana, [0; 6]);
        settle(&mut game);
        assert_eq!(game.state.players[responder.index()].life, 18);
    }
}

#[test]
fn confounding_conundrum_draws_and_its_opponent_chooses_which_land_they_return() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let conundrum = put(&mut game, player, "Confounding Conundrum", Zone::Hand);
    cast(&mut game, conundrum, None);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);

    let prior = put(&mut game, opponent, "Island", Zone::Hand);
    let next = put(&mut game, opponent, "Plains", Zone::Hand);
    let ours = put(&mut game, player, "Mountain", Zone::Battlefield);
    assert!(game.move_object(prior, Zone::Battlefield).moved);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.object_view(prior).zone, Zone::Battlefield);
    assert!(game.move_object(next, Zone::Battlefield).moved);
    game.prepare_triggers();
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(opponent));
    let wrong = Action::ChooseEffectObject {
        object: game.object_ref(ours),
    };
    reject(&mut game, wrong);
    let right = Action::ChooseEffectObject {
        object: game.object_ref(prior),
    };
    act(&mut game, right);
    settle(&mut game);
    assert_eq!(game.object_view(prior).zone, Zone::Hand);
    assert_eq!(game.object_view(next).zone, Zone::Battlefield);
}

#[test]
fn chronicler_finds_printed_kicker_and_committed_kicker_makes_it_loot_or_falconer_scry() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Coralhelm Chronicler", Zone::Hand);
    let good = put(&mut game, player, "Field Research", Zone::Library);
    let bad = put(&mut game, player, "Deliberate", Zone::Library);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    cast(&mut game, creature, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        5
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    reject(&mut game, Action::SelectLibrary { card: bad });
    act(&mut game, Action::SelectLibrary { card: good });
    act(&mut game, Action::FinishLibrarySelection);
    settle(&mut game);
    assert_eq!(game.object_view(good).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .known_hand
            .contains(&game.object_ref(good))
    );
    let mut ordinary = game.clone();
    cast_kicked(&mut ordinary, good, false);
    settle(&mut ordinary);
    assert_eq!(
        ordinary.state.players[player.index()].cards_drawn_this_turn,
        2
    );
    assert_eq!(ordinary.object_view(discard).zone, Zone::Hand);
    cast_kicked(&mut game, good, true);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 4);

    let mut game = scenario(player);
    let falconer = put(&mut game, player, "Merfolk Falconer", Zone::Battlefield);
    let research = put(&mut game, player, "Field Research", Zone::Hand);
    cast_kicked(&mut game, research, true);
    pass_pair(&mut game);
    keep_scry(&mut game, player, 2);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    assert!(
        game.object_view(falconer)
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn geysermage_opts_out_or_bounces_another_creature_after_paid_kicker() {
    let player = Player::P1;
    for kicked in [false, true] {
        let mut game = scenario(player);
        let mage = put(&mut game, player, "Cunning Geysermage", Zone::Hand);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        cast_kicked(&mut game, mage, kicked);
        pass_pair(&mut game);
        if kicked {
            reject(&mut game, target(mage));
            let mut declined = game.clone();
            act(&mut declined, Action::FinishTargets);
            settle(&mut declined);
            assert_eq!(declined.object_view(enemy).zone, Zone::Battlefield);
            act(&mut game, target(enemy));
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(enemy).zone,
            if kicked {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn expedition_diviners_conditional_death_ability_uses_the_simultaneous_predeath_board() {
    let player = Player::P1;
    for controlled in [false, true] {
        let mut game = scenario(player);
        let diviner = put(&mut game, player, "Expedition Diviner", Zone::Battlefield);
        let other_controller = if controlled { player } else { player.other() };
        let other = put(
            &mut game,
            other_controller,
            "Academy Loremaster",
            Zone::Battlefield,
        );
        let wipe = put(&mut game, player, "Day of Judgment", Zone::Hand);
        assert!(
            game.object_view(diviner)
                .keywords
                .contains(Keywords::FLYING)
        );
        cast(&mut game, wipe, None);
        settle(&mut game);
        assert_eq!(game.object_view(diviner).zone, Zone::Graveyard);
        assert_eq!(game.object_view(other).zone, Zone::Graveyard);
        assert_eq!(
            game.state.players[player.index()].cards_drawn_this_turn,
            u64::from(controlled)
        );
    }
}

#[test]
fn glasspool_mimic_copies_only_a_controlled_creature_with_its_two_added_types() {
    let player = Player::P0;
    let mut game = scenario(player);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let foreign = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.add_counter(bear, CounterKind::PlusOne, 1);
    let mimic = put(
        &mut game,
        player,
        "Glasspool Mimic // Glasspool Shore",
        Zone::Hand,
    );
    cast(&mut game, mimic, None);
    pass_pair(&mut game);
    let invalid = Action::ChooseEntryCopy {
        object: Some(game.object_ref(foreign)),
    };
    reject(&mut game, invalid);
    let mut declined = game.clone();
    act(&mut declined, Action::ChooseEntryCopy { object: None });
    settle(&mut declined);
    assert_eq!(declined.object_view(mimic).zone, Zone::Graveyard);
    let pick = Action::ChooseEntryCopy {
        object: Some(game.object_ref(bear)),
    };
    act(&mut game, pick);
    settle(&mut game);
    let view = game.object_view(mimic);
    assert_eq!(view.name, "Grizzly Bears");
    assert_eq!(stats(&game, mimic), (2, 2));
    for subtype in ["Bear", "Rogue", "Shapeshifter"] {
        assert!(view.has_subtype(subtype));
    }
}

#[test]
fn jace_kicker_creates_a_nonlegendary_one_loyalty_copy_with_an_independent_activation() {
    let player = Player::P0;
    for paid in [false, true] {
        let mut game = scenario(player);
        let jace = put(&mut game, player, "Jace, Mirror Mage", Zone::Hand);
        let drawn = put(&mut game, player, "Grizzly Bears", Zone::Library);
        cast_kicked(&mut game, jace, paid);
        settle(&mut game);
        assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 4);
        assert!(game.object_view(jace).is_legendary());
        let copy = game
            .observe(player)
            .objects
            .iter()
            .find(|view| view.zone == Zone::Battlefield && view.is_token())
            .map(|view| view.id);
        assert_eq!(copy.is_some(), paid);
        act(&mut game, activate(jace, 0));
        pay(&mut game);
        pass_pair(&mut game);
        let choice = game.observe(player).library_choice.unwrap();
        for card in choice.remaining.iter().filter(|view| view.id != drawn) {
            act(
                &mut game,
                Action::ArrangeLibrary {
                    card: card.id,
                    destination: LibraryDestination::Bottom,
                },
            );
        }
        act(
            &mut game,
            Action::ArrangeLibrary {
                card: drawn,
                destination: LibraryDestination::Top,
            },
        );
        settle(&mut game);
        assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 5);
        reject(&mut game, activate(jace, 1));
        if let Some(copy) = copy {
            assert_eq!(game.counter_count(copy, CounterKind::Loyalty), 1);
            assert!(!game.object_view(copy).is_legendary());
            act(&mut game, activate(copy, 1));
            pay(&mut game);
            settle(&mut game);
            assert!(
                game.observe(player.other())
                    .known_hand
                    .contains(&game.object_ref(drawn))
            );
            assert!(!game.on_battlefield(copy));
            assert_eq!(game.counter_count(jace, CounterKind::Loyalty), 5);
        }
    }
}

#[test]
fn lullmage_prices_the_selected_controller_and_living_tempest_has_off_turn_flash() {
    let player = Player::P0;
    let mut game = scenario(player);
    let enemy = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let friendly = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut game, player, "Lullmage's Domination", Zone::Hand);
    game.state.players[player.index()].mana = [0, 3, 0, 0, 0, 1];
    reject(&mut game, Action::AnnounceCast { card: spell });
    for _ in 0..8 {
        put(&mut game, player.other(), "Forest", Zone::Graveyard);
    }
    act(&mut game, Action::AnnounceCast { card: spell });
    reject(&mut game, Action::ChooseX { value: 3 });
    act(&mut game, Action::ChooseX { value: 4 });
    reject(&mut game, target(friendly));
    act(&mut game, target(enemy));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(
        (
            game.object_view(enemy).owner,
            game.object_view(enemy).controller
        ),
        (player.other(), player)
    );

    let tempest = put(&mut game, player.other(), "Living Tempest", Zone::Hand);
    act(&mut game, Action::Pass);
    cast(&mut game, tempest, None);
    settle(&mut game);
    assert_eq!(game.object_view(tempest).zone, Zone::Battlefield);
    assert!(
        game.object_view(tempest)
            .keywords
            .contains(Keywords::FLYING)
    );
}

#[test]
fn maddening_cacophony_rounds_up_when_kicked_and_windrobber_mills_before_its_sacrifice() {
    let player = Player::P0;
    for kicked in [false, true] {
        let mut game = scenario(player);
        put(&mut game, player.other(), "Island", Zone::Library);
        let spell = put(&mut game, player, "Maddening Cacophony", Zone::Hand);
        cast_kicked(&mut game, spell, kicked);
        settle(&mut game);
        assert_eq!(
            game.state.players[player.other().index()].library.len(),
            if kicked { 4 } else { 1 }
        );
        assert_eq!(game.state.players[player.index()].library.len(), 8);
    }

    let mut game = scenario(player);
    let bird = put(&mut game, player, "Merfolk Windrobber", Zone::Battlefield);
    assert!(game.object_view(bird).keywords.contains(Keywords::FLYING));
    for _ in 0..7 {
        put(&mut game, player.other(), "Forest", Zone::Graveyard);
    }
    reject(&mut game, activate(bird, 0));
    until(&mut game, |g| g.state.pending == Pending::Attackers);
    act(&mut game, Action::Attack { card: bird });
    act(&mut game, Action::FinishAttackers);
    until(&mut game, |g| g.state.step == Step::Main2);
    assert_eq!(game.state.players[player.other().index()].library.len(), 7);
    act(&mut game, activate(bird, 0));
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(bird).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn master_of_winds_loots_and_both_stat_choices_apply_only_on_resolution() {
    let player = Player::P0;
    let mut game = scenario(player);
    let master = put(&mut game, player, "Master of Winds", Zone::Hand);
    let discard = put(&mut game, player, "Forest", Zone::Hand);
    let wizard = put(&mut game, player, "Academy Loremaster", Zone::Hand);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, master, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
    act(&mut game, Action::Discard { card: discard });
    settle(&mut game);
    assert_eq!(game.object_view(discard).zone, Zone::Graveyard);
    assert!(game.object_view(master).keywords.contains(Keywords::FLYING));
    game.add_counter(master, CounterKind::PlusOne, 1);
    cast(&mut game, other, None);
    settle(&mut game);
    cast(&mut game, wizard, None);
    assert_eq!(stats(&game, master), (2, 5));
    pass_pair(&mut game);
    let mut decline = game.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(stats(&decline, master), (2, 5));
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(stats(&game, master), (5, 2));
    cast(&mut game, shock, Some(Target::Player(player.other())));
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(stats(&game, master), (2, 5));
}

#[test]
fn insight_allows_a_kicked_empty_set_and_sizes_the_illusion_after_other_modes() {
    let player = Player::P1;
    let opponent = player.other();
    let mut game = scenario(player);
    let inscription = put(&mut game, player, "Inscription of Insight", Zone::Hand);
    let creature = put(&mut game, opponent, "Grizzly Bears", Zone::Battlefield);
    put(&mut game, opponent, "Forest", Zone::Hand);
    put(&mut game, opponent, "Island", Zone::Hand);

    act(&mut game, Action::AnnounceCast { card: inscription });
    let mut empty = game.clone();
    act(&mut empty, Action::ChooseMode { mode: 0 });
    reject(&mut empty, Action::ChooseKicker { pay: false });
    act(&mut empty, Action::ChooseKicker { pay: true });
    pay(&mut empty);
    settle(&mut empty);
    assert_eq!(empty.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(empty.state.players[player.index()].cards_drawn_this_turn, 0);
    assert_eq!(empty.controlled_token_ids(opponent).count(), 0);

    let mut single = game.clone();
    act(&mut single, Action::ChooseMode { mode: 2 });
    act(&mut single, Action::ChooseKicker { pay: false });
    pay(&mut single);
    pass_pair(&mut single);
    keep_scry(&mut single, player, 2);
    settle(&mut single);
    assert_eq!(
        single.state.players[player.index()].cards_drawn_this_turn,
        2
    );
    assert_eq!(single.object_view(creature).zone, Zone::Battlefield);

    act(&mut game, Action::ChooseMode { mode: 7 });
    reject(&mut game, Action::ChooseKicker { pay: false });
    act(&mut game, Action::ChooseKicker { pay: true });
    act(&mut game, target(creature));
    act(&mut game, Action::FinishTargets);
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Hand);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 0);
    keep_scry(&mut game, player, 2);
    settle(&mut game);
    let token = game.controlled_token_ids(opponent).next().unwrap();
    let view = game.object_view(token);
    assert_eq!(
        (view.card.identity(), view.owner, view.controller),
        ("@token/znr-illusion", opponent, opponent)
    );
    assert_eq!(stats(&game, token), (3, 3));
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 2);
}
