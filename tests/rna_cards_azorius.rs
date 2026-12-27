//! Actual RNA white, blue, and Azorius card interactions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pick(game: &mut Game, predicate: impl Fn(&Action) -> bool) -> Action {
    let action = game.legal_actions().into_iter().find(predicate).unwrap();
    act(game, action.clone());
    action
}

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn life(game: &Game, player: Player) -> i128 {
    game.state.players[player.index()].life
}

fn choose_target(game: &mut Game, target: Target) {
    act(game, Action::ChooseTarget { target });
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
        choose_target(game, target);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(game);
    }
}

fn arrange_scry(game: &mut Game, player: Player, count: usize) {
    let view = game.observe(player).library_choice.unwrap();
    assert_eq!(view.remaining.len(), count);
    assert!(game.observe(player.other()).library_choice.is_none());
    for object in view.remaining {
        act(
            game,
            Action::ArrangeLibrary {
                card: object.id,
                destination: LibraryDestination::Top,
            },
        );
    }
}

#[test]
fn addendum_uses_actual_cast_timing_for_power_damage_bounce_and_untap() {
    let player = Player::P0;
    for main in [false, true] {
        for name in [
            "Summary Judgment",
            "Arrester's Admonition",
            "Arrester's Zeal",
            "Code of Constraint",
        ] {
            let mut game = scenario(player);
            if !main {
                game.state.step = Step::Upkeep;
            }
            let spell = put(&mut game, player, name, Zone::Hand);
            let target = put(
                &mut game,
                player.other(),
                "Colossal Dreadmaw",
                Zone::Battlefield,
            );
            game.state.objects[target as usize].tapped = name == "Summary Judgment";
            if name == "Summary Judgment" {
                let mut untapped = game.clone();
                untapped.state.objects[target as usize].tapped = false;
                reject(&mut untapped, Action::AnnounceCast { card: spell });
            }
            cast(&mut game, spell, Some(Target::Card(target)));
            settle(&mut game);
            match name {
                "Summary Judgment" => {
                    assert_eq!(game.object_view(target).damage, if main { 5 } else { 3 })
                }
                "Arrester's Admonition" => {
                    assert_eq!(game.object_view(target).zone, Zone::Hand);
                    assert_eq!(game.hand_count(player), usize::from(main));
                }
                "Arrester's Zeal" => {
                    assert_eq!(stats(&game, target), (8, 8));
                    assert_eq!(game.keywords(target).contains(Keywords::FLYING), main);
                }
                "Code of Constraint" => {
                    assert_eq!(stats(&game, target), (2, 6));
                    assert_eq!(game.hand_count(player), 1);
                    assert_eq!(game.object_view(target).tapped, main);
                    let expected = game.object_ref(target);
                    assert_eq!(
                        game.observe(player)
                            .next_controller_untap_locks
                            .contains(&expected),
                        main
                    );
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn insight_and_perception_draw_in_both_windows_and_only_add_their_main_phase_bonus() {
    let player = Player::P0;
    for main in [false, true] {
        for name in ["Sphinx's Insight", "Precognitive Perception"] {
            let mut game = scenario(player);
            if !main {
                game.state.step = Step::Upkeep;
            }
            let spell = put(&mut game, player, name, Zone::Hand);
            cast(&mut game, spell, None);
            pass_pair(&mut game);
            if name == "Precognitive Perception" && main {
                assert_eq!(game.hand_count(player), 0);
                arrange_scry(&mut game, player, 3);
            } else {
                assert!(game.observe(player).library_choice.is_none());
            }
            settle(&mut game);
            assert_eq!(
                game.hand_count(player),
                if name == "Sphinx's Insight" { 2 } else { 3 }
            );
            assert_eq!(
                life(&game, player),
                if name == "Sphinx's Insight" && main {
                    22
                } else {
                    20
                }
            );
        }
    }
}

#[test]
fn sentinel_and_acuity_use_their_own_printed_addendum_conditions() {
    let player = Player::P0;
    for main in [false, true] {
        let mut game = scenario(player);
        if !main {
            game.state.step = Step::Upkeep;
        }
        let aura = put(&mut game, player, "Sentinel's Mark", Zone::Hand);
        let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        cast(&mut game, aura, Some(Target::Card(creature)));
        settle(&mut game);
        assert_eq!(stats(&game, creature), (3, 4));
        assert!(game.keywords(creature).contains(Keywords::VIGILANCE));
        assert_eq!(game.keywords(creature).contains(Keywords::LIFELINK), main);

        let mut game = scenario(player);
        let acuity = put(&mut game, player, "Dovin's Acuity", Zone::Hand);
        cast(&mut game, acuity, None);
        settle(&mut game);
        assert_eq!(life(&game, player), 22);
        assert_eq!(game.hand_count(player), 1);
        if !main {
            game.state.step = Step::Upkeep;
        }
        let instant = put(&mut game, player, "Shock", Zone::Hand);
        cast(&mut game, instant, Some(Target::Player(player.other())));
        if main {
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(player));
            act(&mut game, Action::ChooseOptional { accept: true });
        }
        settle(&mut game);
        assert_eq!(
            game.object_view(acuity).zone,
            if main { Zone::Hand } else { Zone::Battlefield }
        );
    }
}

#[test]
fn absorb_collapse_and_quench_use_distinct_results_on_an_actual_spell() {
    let opponent = Player::P0;
    let player = opponent.other();
    for counter in ["Absorb", "Thought Collapse", "Quench"] {
        let mut game = scenario(opponent);
        let creature = put(&mut game, opponent, "Bear Cub", Zone::Hand);
        let spell = put(&mut game, player, counter, Zone::Hand);
        let before_library = game.state.players[opponent.index()].library.len();
        cast(&mut game, creature, None);
        act(&mut game, Action::Pass);
        cast(&mut game, spell, Some(Target::Spell(creature)));
        pass_pair(&mut game);
        if counter == "Quench" {
            assert_eq!(game.actor(), Some(opponent));
            let mut paid = game.clone();
            choose(&mut paid, |action| {
                matches!(action, Action::PayResolutionMana { .. })
            });
            settle(&mut paid);
            assert_eq!(paid.object_view(creature).zone, Zone::Battlefield);
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
        assert_eq!(
            life(&game, player),
            if counter == "Absorb" { 23 } else { 20 }
        );
        let mill = if counter == "Thought Collapse" { 3 } else { 0 };
        assert_eq!(
            game.state.players[opponent.index()].library.len(),
            before_library - mill
        );
    }
}

#[test]
fn clear_the_mind_shuffles_the_selected_graveyard_and_draws_for_its_caster() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let kept = put(&mut game, player, "Shock", Zone::Graveyard);
    let moved = put(&mut game, opponent, "Island", Zone::Graveyard);
    let spell = put(&mut game, player, "Clear the Mind", Zone::Hand);
    cast(&mut game, spell, Some(Target::Player(opponent)));
    settle(&mut game);
    assert_eq!(game.object_view(kept).zone, Zone::Graveyard);
    assert_eq!(game.object_view(moved).zone, Zone::Library);
    assert_eq!(game.hand_count(player), 1);
    assert_eq!(game.hand_count(opponent), 0);
}

#[test]
fn eyes_everywhere_scries_and_permanently_exchanges_its_exact_source() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let eyes = put(&mut game, player, "Eyes Everywhere", Zone::Hand);
    let donor = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    cast(&mut game, eyes, None);
    settle(&mut game);
    let mut upkeep = game.clone();
    upkeep.begin_step(Step::Upkeep);
    upkeep.give_priority();
    upkeep.prepare_triggers();
    pass_pair(&mut upkeep);
    arrange_scry(&mut upkeep, player, 1);
    settle(&mut upkeep);

    activate(&mut game, eyes, 0, Some(Target::Card(donor)));
    let mut departed = game.clone();
    departed.move_object(eyes, Zone::Graveyard);
    settle(&mut departed);
    assert_eq!(departed.object_view(donor).controller, opponent);
    settle(&mut game);
    assert_eq!(game.object_view(donor).controller, player);
    assert_eq!(game.object_view(eyes).controller, opponent);
}

#[test]
fn forbidding_spirit_charges_separately_and_knight_blocks_two_then_makes_a_spirit() {
    let defender = Player::P0;
    let attacker = defender.other();
    let mut game = scenario(defender);
    let spirit = put(&mut game, defender, "Forbidding Spirit", Zone::Hand);
    let knight = put(&mut game, defender, "Knight of Sorrows", Zone::Hand);
    cast(&mut game, spirit, None);
    settle(&mut game);
    cast(&mut game, knight, None);
    settle(&mut game);
    game.move_object(spirit, Zone::Graveyard);
    let first = put(&mut game, attacker, "Goblin Piker", Zone::Battlefield);
    let second = put(&mut game, attacker, "Bear Cub", Zone::Battlefield);
    game.state.step = Step::End;
    game.give_priority();
    pass_pair(&mut game);
    assert_eq!(game.state.active, attacker);
    game.state.players[attacker.index()].mana = [0, 0, 0, 4, 0, 0];
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for card in [first, second] {
        act(&mut game, Action::Attack { card });
    }
    act(&mut game, Action::FinishAttackers);
    assert_eq!(game.observe(attacker).attack_payment.unwrap().generic, 4);
    act(
        &mut game,
        Action::PayAttackCost {
            payment: [0, 0, 0, 4, 0, 0],
        },
    );
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: knight,
            attacker: first,
        },
    );
    reject(
        &mut game,
        Action::Block {
            blocker: knight,
            attacker: first,
        },
    );
    act(
        &mut game,
        Action::Block {
            blocker: knight,
            attacker: second,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.actor(), Some(defender));
    let range = game.damage_assignment_range().unwrap();
    assert_eq!(range.source, game.object_ref(knight));
    assert_eq!(range.maximum, 3);
    act(
        &mut game,
        Action::AssignDamage {
            target: Target::Card(first),
            amount: 1,
        },
    );
    settle(&mut game);
    assert_eq!(game.object_view(knight).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
    let spirit = game
        .observe(defender)
        .objects
        .into_iter()
        .find(|object| object.zone == Zone::Battlefield && object.is_token())
        .unwrap();
    assert_eq!(spirit.controller, defender);
    assert!(spirit.has_subtype("Spirit"));
    assert_eq!(stats(&game, spirit.id), (1, 1));
    assert!(game.keywords(spirit.id).contains(Keywords::FLYING));
}

#[test]
fn angel_of_grace_flashes_in_to_set_a_damage_floor_and_resets_life_from_graveyard() {
    let opponent = Player::P0;
    let player = opponent.other();
    let mut game = scenario(opponent);
    game.state.players[player.index()].life = 2;
    let angel = put(&mut game, player, "Angel of Grace", Zone::Hand);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Player(player)));
    act(&mut game, Action::Pass);
    cast(&mut game, angel, None);
    settle(&mut game);
    assert_eq!(life(&game, player), 1);
    assert!(game.keywords(angel).contains(Keywords::FLYING));
    game.move_object(angel, Zone::Graveyard);
    act(&mut game, Action::Pass);
    activate(&mut game, angel, 0, None);
    assert_eq!(game.object_view(angel).zone, Zone::Exile);
    settle(&mut game);
    assert_eq!(life(&game, player), 10);
}

#[test]
fn opening_sphinx_reveals_publicly_then_scries_privately_and_recurs_on_the_battlefield() {
    let player = Player::P0;
    let sphinx_card = Card::from_name("Sphinx of Foresight").unwrap();
    let mut opening = Game::new(Config {
        decks: [vec![sphinx_card; 12], vec![Card::Forest; 12]],
        seed: 61226,
        starting_player: player,
        deck_rules: DeckRules::Freeform,
    })
    .unwrap();
    act(&mut opening, Action::Keep);
    act(&mut opening, Action::Keep);
    let reveal = pick(&mut opening, |action| {
        matches!(action, Action::RevealOpeningHand { .. })
    });
    let Action::RevealOpeningHand { object } = reveal else {
        unreachable!()
    };
    assert_eq!(opening.observe(player.other()).known_hand, [object]);
    while opening.legal_actions().contains(&Action::FinishOpeningHand) {
        act(&mut opening, Action::FinishOpeningHand);
    }
    pass_pair(&mut opening);
    arrange_scry(&mut opening, player, 3);
    assert_eq!(opening.object_view(object.card).zone, Zone::Hand);

    let mut game = scenario(player);
    let sphinx = put(&mut game, player, "Sphinx of Foresight", Zone::Hand);
    cast(&mut game, sphinx, None);
    settle(&mut game);
    assert!(game.keywords(sphinx).contains(Keywords::FLYING));
    game.begin_step(Step::Upkeep);
    game.give_priority();
    game.prepare_triggers();
    pass_pair(&mut game);
    arrange_scry(&mut game, player, 1);
}

#[test]
fn emergency_powers_draws_for_both_players_then_exiles_and_uses_its_own_addendum() {
    let player = Player::P0;
    for main in [false, true] {
        let mut game = scenario(player);
        if !main {
            game.state.step = Step::Upkeep;
        }
        let spell = put(&mut game, player, "Emergency Powers", Zone::Hand);
        let own_grave = put(&mut game, player, "Island", Zone::Graveyard);
        let opposing_grave = put(&mut game, player.other(), "Island", Zone::Graveyard);
        cast(&mut game, spell, None);
        pass_pair(&mut game);
        assert_eq!(game.object_view(spell).zone, Zone::Exile);
        assert_eq!(game.hand_count(player), 7);
        assert_eq!(game.hand_count(player.other()), 7);
        for object in [own_grave, opposing_grave] {
            assert!(matches!(
                game.object_view(object).zone,
                Zone::Hand | Zone::Library
            ));
        }
        if main {
            assert!(game.observe(player.other()).effect_choice.is_none());
            let chosen = pick(&mut game, |action| {
                matches!(action, Action::PutHandPermanent { .. })
            });
            let Action::PutHandPermanent { object } = chosen else {
                unreachable!()
            };
            assert_eq!(game.object_view(object.card).zone, Zone::Battlefield);
            assert_eq!(game.hand_count(player), 6);
        } else {
            assert!(
                !game
                    .legal_actions()
                    .iter()
                    .any(|action| matches!(action, Action::PutHandPermanent { .. }))
            );
        }
    }
}

fn object_choice(game: &Game, card: CardId) -> Action {
    Action::ChooseEffectObject {
        object: game.object_ref(card),
    }
}

#[test]
fn deputy_and_battlement_return_their_exact_linked_cohorts() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let deputy = put(&mut game, player, "Deputy of Detention", Zone::Hand);
    let target = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let protected = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    game.state.objects[protected as usize].gained_keywords = Keywords::HEXPROOF;
    let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    cast(&mut game, deputy, None);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(protected),
        },
    );
    choose_target(&mut game, Target::Card(target));
    settle(&mut game);
    assert_eq!(game.object_view(own).zone, Zone::Battlefield);
    assert_eq!(game.object_view(target).zone, Zone::Exile);
    assert_eq!(game.object_view(protected).zone, Zone::Exile);
    game.move_object(deputy, Zone::Graveyard);
    game.advance_entries();
    assert_eq!(game.object_view(target).zone, Zone::Battlefield);
    assert_eq!(game.object_view(protected).zone, Zone::Battlefield);

    let mut game = scenario(player);
    let battlement = put(&mut game, player, "Lumbering Battlement", Zone::Hand);
    let ours = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let borrowed = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), player);
    cast(&mut game, battlement, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    let source_choice = object_choice(&game, battlement);
    reject(&mut game, source_choice);
    for creature in [ours, borrowed] {
        let choice = object_choice(&game, creature);
        act(&mut game, choice);
    }
    act(&mut game, Action::FinishEffectChoice);
    settle(&mut game);
    assert_eq!(stats(&game, battlement), (8, 9));
    assert!(game.keywords(battlement).contains(Keywords::VIGILANCE));
    game.move_object(ours, Zone::Graveyard);
    game.move_object(ours, Zone::Exile);
    assert_eq!(stats(&game, battlement), (6, 7));
    game.move_object(battlement, Zone::Graveyard);
    game.advance_entries();
    assert_eq!(game.object_view(ours).zone, Zone::Exile);
    assert_eq!(game.object_view(borrowed).zone, Zone::Battlefield);
    assert_eq!(game.object_view(borrowed).controller, opponent);
}

#[test]
fn the_two_removal_spells_enforce_their_target_filters_and_expose_scries() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let trial = put(&mut game, player, "Bring to Trial", Zone::Hand);
    let exposure = put(&mut game, player, "Expose to Daylight", Zone::Hand);
    let big = put(&mut game, opponent, "Colossal Dreadmaw", Zone::Battlefield);
    let small = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let artifact = put(&mut game, opponent, "Candy Trail", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: trial });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    choose_target(&mut game, Target::Card(big));
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.object_view(big).zone, Zone::Exile);
    act(&mut game, Action::AnnounceCast { card: exposure });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(small),
        },
    );
    choose_target(&mut game, Target::Card(artifact));
    pay(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(artifact).zone, Zone::Graveyard);
    arrange_scry(&mut game, player, 1);
}

#[test]
fn three_creature_entries_lock_untap_shrink_power_and_mill_their_selected_player() {
    let player = Player::P0;
    let opponent = player.other();
    for name in ["Chillbringer", "Faerie Duelist", "Wall of Lost Thoughts"] {
        let mut game = scenario(player);
        let enemy = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
        let own = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let source = put(&mut game, player, name, Zone::Hand);
        if name == "Faerie Duelist" {
            game.state.step = Step::Upkeep;
        }
        if name == "Chillbringer" {
            game.state.objects[enemy as usize].tapped = true;
        }
        cast(&mut game, source, None);
        pass_pair(&mut game);
        if name == "Wall of Lost Thoughts" {
            choose_target(&mut game, Target::Player(opponent));
            settle(&mut game);
            assert_eq!(game.state.players[opponent.index()].library.len(), 4);
            assert!(game.keywords(source).contains(Keywords::DEFENDER));
        } else {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(own),
                },
            );
            choose_target(&mut game, Target::Card(enemy));
            settle(&mut game);
            assert!(game.keywords(source).contains(Keywords::FLYING));
            if name == "Chillbringer" {
                assert_eq!(
                    game.observe(player).next_controller_untap_locks,
                    [game.object_ref(enemy)]
                );
            } else {
                assert_eq!(stats(&game, enemy), (0, 2));
            }
        }
    }
}

#[test]
fn civic_rally_and_formation_apply_only_their_own_current_creature_cohorts() {
    let player = Player::P0;
    for name in ["Civic Stalwart", "Rally to Battle", "Unbreakable Formation"] {
        for main in [false, true] {
            if !main && name != "Unbreakable Formation" {
                continue;
            }
            let mut game = scenario(player);
            if !main {
                game.state.step = Step::Upkeep;
            }
            let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
            let opponent = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
            for card in [ally, opponent] {
                game.state.objects[card as usize].tapped = true;
            }
            let effect = put(&mut game, player, name, Zone::Hand);
            cast(&mut game, effect, None);
            settle(&mut game);
            assert_eq!(stats(&game, opponent), (2, 2));
            assert!(game.object_view(opponent).tapped);
            match name {
                "Civic Stalwart" => {
                    assert_eq!(stats(&game, ally), (3, 3));
                    assert_eq!(stats(&game, effect), (4, 4));
                }
                "Rally to Battle" => {
                    assert_eq!(stats(&game, ally), (3, 5));
                    assert!(!game.object_view(ally).tapped);
                }
                "Unbreakable Formation" => {
                    assert!(game.keywords(ally).contains(Keywords::INDESTRUCTIBLE));
                    assert_eq!(game.keywords(ally).contains(Keywords::VIGILANCE), main);
                    assert_eq!(
                        game.counter_count(ally, CounterKind::PlusOne),
                        u64::from(main)
                    );
                    assert!(!game.keywords(opponent).contains(Keywords::INDESTRUCTIBLE));
                }
                _ => unreachable!(),
            }
        }
    }
}

#[test]
fn justiciars_portal_blinks_to_the_owner_and_watchdog_sacrifices_as_its_cost() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let portal = put(&mut game, player, "Justiciar's Portal", Zone::Hand);
    let watchdog = put(&mut game, player, "Resolute Watchdog", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let borrowed = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.change_controller(game.object_ref(borrowed), player);
    let old = game.object_ref(borrowed);
    cast(&mut game, portal, Some(Target::Card(borrowed)));
    settle(&mut game);
    assert_ne!(game.object_ref(borrowed), old);
    assert_eq!(game.object_view(borrowed).controller, opponent);
    assert!(game.keywords(borrowed).contains(Keywords::FIRST_STRIKE));

    cast(&mut game, watchdog, None);
    settle(&mut game);
    assert!(game.keywords(watchdog).contains(Keywords::DEFENDER));
    activate(&mut game, watchdog, 0, Some(Target::Card(creature)));
    assert_eq!(game.object_view(watchdog).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(game.keywords(creature).contains(Keywords::INDESTRUCTIBLE));
}

#[test]
fn printed_flying_hexproof_and_vanilla_bodies_enter_and_use_their_actual_effects() {
    let player = Player::P0;
    for (name, size, keywords, scry) in [
        ("Coral Commando", (3, 2), Keywords::NONE, 0),
        ("Humongulus", (2, 5), Keywords::HEXPROOF, 0),
        ("Sage's Row Savant", (2, 1), Keywords::NONE, 2),
        ("Senate Griffin", (3, 2), Keywords::FLYING, 1),
        ("Senate Courier", (1, 4), Keywords::FLYING, 0),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Hand);
        cast(&mut game, creature, None);
        if scry != 0 {
            pass_pair(&mut game);
            pass_pair(&mut game);
            arrange_scry(&mut game, player, scry);
        }
        settle(&mut game);
        assert_eq!(stats(&game, creature), size);
        assert_eq!(game.keywords(creature), keywords);
        if name == "Senate Courier" {
            activate(&mut game, creature, 0, None);
            settle(&mut game);
            assert!(game.keywords(creature).contains(Keywords::VIGILANCE));
        }
        if name == "Humongulus" {
            let shock = put(&mut game, player.other(), "Shock", Zone::Hand);
            act(&mut game, Action::Pass);
            act(&mut game, Action::AnnounceCast { card: shock });
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(creature),
                },
            );
        }
    }
}

#[test]
fn printed_afterlife_counts_and_tithe_takers_own_turn_taxes_use_actual_payments() {
    let player = Player::P0;
    let opponent = player.other();
    for (name, count) in [
        ("Ministrant of Obligation", 2),
        ("Syndicate Messenger", 1),
        ("Tithe Taker", 1),
    ] {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        let murder = put(&mut game, opponent, "Murder", Zone::Hand);
        cast(&mut game, card, None);
        settle(&mut game);
        if name == "Syndicate Messenger" {
            assert!(game.keywords(card).contains(Keywords::FLYING));
        }
        if name == "Tithe Taker" {
            let mana_only = put(&mut game, opponent, "Forest", Zone::Battlefield);
            let costly = put(&mut game, opponent, "Gingerbrute", Zone::Battlefield);
            let mut tax = game.clone();
            tax.state.players[opponent.index()].mana = [0, 0, 2, 0, 0, 0];
            act(&mut tax, Action::Pass);
            reject(&mut tax, Action::AnnounceCast { card: murder });
            assert!(
                tax.legal_actions()
                    .contains(&Action::TapMana { card: mana_only })
            );
            activate(&mut tax, costly, 0, None);
            settle(&mut tax);
            assert_eq!(tax.state.players[opponent.index()].mana, [0; 6]);
        }
        act(&mut game, Action::Pass);
        cast(&mut game, murder, Some(Target::Card(card)));
        settle(&mut game);
        let spirits: Vec<_> = game
            .observe(player)
            .objects
            .into_iter()
            .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
            .collect();
        assert_eq!(spirits.len(), count);
        for spirit in spirits {
            assert_eq!(spirit.controller, player);
            assert!(spirit.has_subtype("Spirit"));
            assert!(game.keywords(spirit.id).contains(Keywords::FLYING));
        }
    }
}

#[test]
fn watchful_giant_and_hero_of_precinct_one_make_humans_for_their_distinct_events() {
    let player = Player::P0;
    let mut game = scenario(player);
    let hero = put(&mut game, player, "Hero of Precinct One", Zone::Hand);
    let giant = put(&mut game, player, "Watchful Giant", Zone::Hand);
    let instant = put(&mut game, player, "Sphinx's Insight", Zone::Hand);
    for card in [hero, giant, instant] {
        cast(&mut game, card, None);
        settle(&mut game);
        let expected = if card == hero {
            0
        } else if card == giant {
            1
        } else {
            2
        };
        let humans: Vec<_> = game
            .observe(player)
            .objects
            .into_iter()
            .filter(|object| object.is_token() && object.zone == Zone::Battlefield)
            .collect();
        assert_eq!(humans.len(), expected);
        for token in humans {
            assert_eq!(token.controller, player);
            assert!(token.has_subtype("Human"));
            assert_eq!(stats(&game, token.id), (1, 1));
            assert_eq!(token.colors, 1);
        }
    }
}
