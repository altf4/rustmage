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
    if matches!(game.state.pending, Pending::ActivationCost { .. }) {
        choose(game, |action| {
            matches!(action, Action::ChooseActivationCost { .. })
        });
    }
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

#[test]
fn adapt_creatures_place_their_own_counters_loot_and_grant_flying_only_when_qualified() {
    let player = Player::P0;
    for (name, count) in [
        ("Benthic Biomancer", 1),
        ("Skitter Eel", 2),
        ("Skatewing Spy", 2),
        ("Pteramander", 4),
    ] {
        let mut game = scenario(player);
        let creature = put(&mut game, player, name, Zone::Hand);
        let ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.add_counter(enemy, CounterKind::PlusOne, 1);
        cast(&mut game, creature, None);
        settle(&mut game);
        if name == "Pteramander" {
            game.state.players[player.index()].mana = [0, 1, 0, 0, 0, 0];
            reject(
                &mut game,
                Action::AnnounceActivate {
                    card: creature,
                    ability: 0,
                    counter_payment: Counters::default(),
                },
            );
            for _ in 0..7 {
                put(&mut game, player, "Opt", Zone::Graveyard);
            }
            assert!(game.keywords(creature).contains(Keywords::FLYING));
        }
        activate(&mut game, creature, 0, None);
        if name == "Benthic Biomancer" {
            pass_pair(&mut game);
            pass_pair(&mut game);
            assert_eq!(game.hand_count(player), 1);
            choose(&mut game, |action| matches!(action, Action::Discard { .. }));
            assert_eq!(game.hand_count(player), 0);
        }
        settle(&mut game);
        assert_eq!(game.counter_count(creature, CounterKind::PlusOne), count);
        if name == "Skatewing Spy" {
            assert!(game.keywords(creature).contains(Keywords::FLYING));
            assert!(!game.keywords(ally).contains(Keywords::FLYING));
            assert!(!game.keywords(enemy).contains(Keywords::FLYING));
            game.add_counter(ally, CounterKind::PlusOne, 1);
            assert!(game.keywords(ally).contains(Keywords::FLYING));
        }
        if name == "Skitter Eel" {
            activate(&mut game, creature, 0, None);
            settle(&mut game);
            assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 2);
        }
    }
}

#[test]
fn three_flying_lords_use_live_controller_and_recipient_characteristics() {
    let player = Player::P0;
    for (name, delta) in [
        ("Azorius Skyguard", (-1, 0)),
        ("Spirit of the Spires", (0, 1)),
        ("Windstorm Drake", (1, 0)),
    ] {
        let mut game = scenario(player);
        let lord = put(&mut game, player, name, Zone::Hand);
        let ally = put(&mut game, player, "Healer's Hawk", Zone::Battlefield);
        let ground = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Healer's Hawk",
            Zone::Battlefield,
        );
        cast(&mut game, lord, None);
        settle(&mut game);
        assert!(game.keywords(lord).contains(Keywords::FLYING));
        assert_eq!(stats(&game, ground), (2, 2));
        if name == "Azorius Skyguard" {
            assert_eq!(stats(&game, ally), (1, 1));
            assert_eq!(stats(&game, enemy), (1 + delta.0, 1 + delta.1));
            assert!(game.keywords(lord).contains(Keywords::FIRST_STRIKE));
        } else {
            assert_eq!(stats(&game, ally), (1 + delta.0, 1 + delta.1));
            assert_eq!(stats(&game, enemy), (1, 1));
            assert_eq!(
                stats(&game, lord),
                if name == "Windstorm Drake" {
                    (3, 3)
                } else {
                    (2, 4)
                }
            );
        }
    }
}

fn attack_step(game: &mut Game) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
}

#[test]
fn knight_veteran_and_exaltation_use_the_actual_attack_declaration() {
    let player = Player::P0;
    let mut game = scenario(player);
    let knight = put(&mut game, player, "Azorius Knight-Arbiter", Zone::Hand);
    let victim = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let exaltation = put(&mut game, player, "Angelic Exaltation", Zone::Hand);
    let _ally = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    for spell in [exaltation, knight] {
        cast(&mut game, spell, None);
        settle(&mut game);
    }
    game.state.objects[knight as usize].summoning_sick = false;
    attack_step(&mut game);
    act(&mut game, Action::Attack { card: knight });
    act(&mut game, Action::FinishAttackers);
    settle(&mut game);
    assert_eq!(stats(&game, knight), (4, 7));
    assert!(!game.object_view(knight).tapped);
    pass_pair(&mut game);
    reject(
        &mut game,
        Action::Block {
            blocker: victim,
            attacker: knight,
        },
    );

    let mut game = scenario(player);
    let veteran = put(&mut game, player, "Tenth District Veteran", Zone::Hand);
    cast(&mut game, veteran, None);
    settle(&mut game);
    let ally_card = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.state.objects[ally_card as usize].tapped = true;
    game.state.objects[veteran as usize].summoning_sick = false;
    attack_step(&mut game);
    act(&mut game, Action::Attack { card: veteran });
    act(&mut game, Action::FinishAttackers);
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(veteran),
        },
    );
    choose_target(&mut game, Target::Card(ally_card));
    settle(&mut game);
    assert!(!game.object_view(veteran).tapped);
    assert!(!game.object_view(ally_card).tapped);
    assert_ne!(ally_card, veteran);
}

#[test]
fn high_alert_untaps_and_lets_a_defender_attack_using_its_toughness() {
    let player = Player::P0;
    let mut game = scenario(player);
    let wall = put(
        &mut game,
        player,
        "Wall of Lost Thoughts",
        Zone::Battlefield,
    );
    let high_alert = put(&mut game, player, "High Alert", Zone::Hand);
    let enemy = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    game.state.objects[wall as usize].tapped = true;
    cast(&mut game, high_alert, None);
    settle(&mut game);
    activate(&mut game, high_alert, 0, Some(Target::Card(wall)));
    settle(&mut game);
    assert!(!game.object_view(wall).tapped);
    attack_step(&mut game);
    act(&mut game, Action::Attack { card: wall });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: enemy,
            attacker: wall,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(game.object_view(wall).damage, 2);
}

#[test]
fn lavinia_rejects_the_unaffordable_mana_value_and_counters_a_zero_mana_cast() {
    let player = Player::P0;
    let caster = player.other();
    let mut game = scenario(caster);
    let _lavinia = put(
        &mut game,
        player,
        "Lavinia, Azorius Renegade",
        Zone::Battlefield,
    );
    put(&mut game, caster, "Island", Zone::Battlefield);
    let spell = put(&mut game, caster, "Divination", Zone::Hand);
    reject(&mut game, Action::AnnounceCast { card: spell });
    let free = put(&mut game, caster, "Tormod's Crypt", Zone::Hand);
    cast(&mut game, free, None);
    settle(&mut game);
    assert_eq!(game.object_view(free).zone, Zone::Graveyard);
    let paid = put(&mut game, caster, "Bear Cub", Zone::Hand);
    cast(&mut game, paid, None);
    settle(&mut game);
    assert_eq!(game.object_view(paid).zone, Zone::Battlefield);
}

#[test]
fn mass_manipulation_pays_double_x_and_takes_the_distinct_creature_and_planeswalker_targets() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Mass Manipulation", Zone::Hand);
    let creature = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    let walker = put(
        &mut game,
        player.other(),
        "Oko, the Ringleader",
        Zone::Battlefield,
    );
    game.add_counter(walker, CounterKind::Loyalty, 5);
    let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseX { value: 2 });
    choose_target(&mut game, Target::Card(creature));
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(creature),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    choose_target(&mut game, Target::Card(walker));
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    assert_eq!(game.state.stack.last().unwrap().mana_value(), 8);
    settle(&mut game);
    assert_eq!(game.object_view(creature).controller, player);
    assert_eq!(game.object_view(walker).controller, player);
}

#[test]
fn prying_eyes_shimmer_and_guildmage_have_their_own_private_hand_choices() {
    let player = Player::P0;
    let mut game = scenario(player);
    let eyes = put(&mut game, player, "Prying Eyes", Zone::Hand);
    cast(&mut game, eyes, None);
    pass_pair(&mut game);
    assert_eq!(game.hand_count(player), 4);
    for _ in 0..2 {
        choose(&mut game, |action| matches!(action, Action::Discard { .. }));
    }
    assert_eq!(game.hand_count(player), 2);
    let shimmer = put(&mut game, player, "Shimmer of Possibility", Zone::Hand);
    cast(&mut game, shimmer, None);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        4
    );
    assert!(game.observe(player.other()).library_selection.is_none());
    choose(&mut game, |action| {
        matches!(action, Action::SelectLibrary { .. })
    });
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.hand_count(player), 3);

    let guildmage = put(&mut game, player, "Senate Guildmage", Zone::Battlefield);
    activate(&mut game, guildmage, 0, None);
    settle(&mut game);
    assert_eq!(life(&game, player), 22);
    game.state.objects[guildmage as usize].tapped = false;
    activate(&mut game, guildmage, 1, None);
    pass_pair(&mut game);
    assert_eq!(game.hand_count(player), 4);
    choose(&mut game, |action| matches!(action, Action::Discard { .. }));
    settle(&mut game);
    assert_eq!(game.hand_count(player), 3);
}

#[test]
fn elite_arrester_and_verity_circle_tap_and_draw_through_the_printed_routes() {
    let player = Player::P0;
    let mut game = scenario(player);
    let arrester = put(&mut game, player, "Elite Arrester", Zone::Hand);
    let circle = put(&mut game, player, "Verity Circle", Zone::Hand);
    let first = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    let flier = put(
        &mut game,
        player.other(),
        "Healer's Hawk",
        Zone::Battlefield,
    );
    for spell in [circle, arrester] {
        cast(&mut game, spell, None);
        settle(&mut game);
    }
    game.state.objects[arrester as usize].summoning_sick = false;
    activate(&mut game, arrester, 0, Some(Target::Card(first)));
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: true });
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
    assert!(game.object_view(first).tapped);
    act(
        &mut game,
        Action::AnnounceActivate {
            card: circle,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(flier),
        },
    );
    choose_target(&mut game, Target::Card(second));
    pay(&mut game);
    pass_pair(&mut game);
    pass_pair(&mut game);
    act(&mut game, Action::ChooseOptional { accept: false });
    settle(&mut game);
    assert_eq!(game.hand_count(player), 1);
    assert!(game.object_view(second).tapped);
}

#[test]
fn targeting_new_prahv_taxes_an_opposing_spell_without_putting_ward_on_the_stack() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(opponent);
    let sphinx = put(&mut game, player, "Sphinx of New Prahv", Zone::Battlefield);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    game.state.players[opponent.index()].mana = [0, 0, 0, 2, 0, 0];
    act(&mut game, Action::AnnounceCast { card: shock });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(sphinx),
        },
    );
    assert!(
        game.keywords(sphinx)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
    let mut enough = scenario(opponent);
    let sphinx = put(
        &mut enough,
        player,
        "Sphinx of New Prahv",
        Zone::Battlefield,
    );
    let shock = put(&mut enough, opponent, "Shock", Zone::Hand);
    enough.state.players[opponent.index()].mana = [0, 0, 0, 3, 0, 0];
    cast(&mut enough, shock, Some(Target::Card(sphinx)));
    assert_eq!(enough.state.stack.len(), 1);
    assert_eq!(enough.state.players[opponent.index()].mana, [0; 6]);
    settle(&mut enough);
    assert_eq!(enough.object_view(sphinx).damage, 2);
}

fn split_action(card: CardId, half: SplitHalf) -> Action {
    Action::AnnounceSplit {
        card,
        half,
        method: CastMethod::Normal,
        flash_surcharge: false,
    }
}

#[test]
fn depose_and_deploy_use_the_physical_split_card_and_separate_programs() {
    let player = Player::P0;
    let mut game = scenario(player);
    let split = put(&mut game, player, "Depose // Deploy", Zone::Hand);
    let creature = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let physical = game.object_view(split).card;
    assert_eq!(physical.fixed_mana_value(), 6);

    let mut depose = game.clone();
    depose.state.active = player.other();
    depose.state.step = Step::Upkeep;
    depose.state.players[player.index()].mana = [0, 1, 0, 0, 0, 1];
    act(&mut depose, split_action(split, SplitHalf::Left));
    choose(&mut depose, |action| {
        matches!(action, Action::ChooseSpellCost { .. })
    });
    choose_target(&mut depose, Target::Card(creature));
    pay(&mut depose);
    let spell = &depose.spell_characteristics()[0];
    assert_eq!(
        (spell.physical_card, spell.name, spell.mana_value),
        (physical, "Depose", 2)
    );
    settle(&mut depose);
    assert!(depose.object_view(creature).tapped);
    assert_eq!(depose.hand_count(player), 1);
    assert_eq!(depose.object_view(split).card, physical);

    act(&mut game, split_action(split, SplitHalf::Right));
    pay(&mut game);
    let spell = &game.spell_characteristics()[0];
    assert_eq!(
        (spell.physical_card, spell.name, spell.mana_value),
        (physical, "Deploy", 4)
    );
    settle(&mut game);
    let thopters: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(thopters.len(), 2);
    for thopter in thopters {
        assert!(thopter.has_subtype("Thopter"));
        assert!(game.keywords(thopter.id).contains(Keywords::FLYING));
        assert_eq!(stats(&game, thopter.id), (1, 1));
    }
    assert_eq!(life(&game, player), 23);
}

#[test]
fn warrant_requires_a_combatant_and_warden_creates_a_vigilant_flyer() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let split = put(&mut game, player, "Warrant // Warden", Zone::Hand);
    let attacker = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let bystander = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let physical = game.object_view(split).card;
    assert_eq!(physical.fixed_mana_value(), 7);
    reject(&mut game, split_action(split, SplitHalf::Left));

    let mut combat = game.clone();
    combat.state.active = opponent;
    combat.state.priority = opponent;
    attack_step(&mut combat);
    act(&mut combat, Action::Attack { card: attacker });
    act(&mut combat, Action::FinishAttackers);
    act(&mut combat, Action::Pass);
    combat.state.players[player.index()].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut combat, split_action(split, SplitHalf::Right));
    act(&mut combat, split_action(split, SplitHalf::Left));
    choose(&mut combat, |action| {
        matches!(action, Action::ChooseSpellCost { .. })
    });
    reject(
        &mut combat,
        Action::ChooseTarget {
            target: Target::Card(bystander),
        },
    );
    choose_target(&mut combat, Target::Card(attacker));
    pay(&mut combat);
    let spell = &combat.spell_characteristics()[0];
    assert_eq!((spell.name, spell.mana_value), ("Warrant", 2));
    settle(&mut combat);
    assert_eq!(combat.object_view(attacker).zone, Zone::Library);
    assert_eq!(
        combat.state.players[opponent.index()].library.last(),
        Some(&attacker)
    );

    act(&mut game, split_action(split, SplitHalf::Right));
    pay(&mut game);
    let spell = &game.spell_characteristics()[0];
    assert_eq!((spell.name, spell.mana_value), ("Warden", 5));
    settle(&mut game);
    let sphinx = game
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.is_token())
        .unwrap();
    assert!(sphinx.has_subtype("Sphinx"));
    assert_eq!(stats(&game, sphinx.id), (4, 4));
    assert!(
        game.keywords(sphinx.id)
            .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
    );
}

#[test]
fn azorius_locket_mana_and_each_hybrid_sacrifice_route_are_separate() {
    let player = Player::P0;
    let mut game = scenario(player);
    let locket = put(&mut game, player, "Azorius Locket", Zone::Hand);
    cast(&mut game, locket, None);
    settle(&mut game);
    for production in [[1, 0, 0, 0, 0, 0], [0, 1, 0, 0, 0, 0]] {
        let mut branch = game.clone();
        branch.state.players[player.index()].mana = [0; 6];
        choose(&mut branch, |action| {
            matches!(action, Action::ActivateMana {
            card, production: mana, ..
        } if *card == locket && *mana == production)
        });
        assert_eq!(branch.state.players[player.index()].mana, production);
        assert!(branch.object_view(locket).tapped);
    }
    for white in 0..=4 {
        let mut branch = game.clone();
        let mana = [white, 4 - white, 0, 0, 0, 0];
        branch.state.players[player.index()].mana = mana;
        activate(&mut branch, locket, 1, None);
        assert_eq!(branch.state.players[player.index()].mana, [0; 6]);
        assert_eq!(branch.object_view(locket).zone, Zone::Graveyard);
        settle(&mut branch);
        assert_eq!(branch.hand_count(player), 2);
    }
    game.state.players[player.index()].mana = [1, 2, 0, 0, 0, 0];
    reject(
        &mut game,
        Action::AnnounceActivate {
            card: locket,
            ability: 1,
            counter_payment: Counters::default(),
        },
    );
}

#[test]
fn dismissal_can_search_the_graveyard_without_a_target_or_a_shuffle() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let dismissal = put(&mut game, player, "Dovin's Dismissal", Zone::Hand);
    let architect = put(
        &mut game,
        player,
        "Dovin, Architect of Law",
        Zone::Graveyard,
    );
    let grand = put(&mut game, player, "Dovin, Grand Arbiter", Zone::Graveyard);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let mut tapped = game.clone();
    tapped.state.objects[creature as usize].tapped = true;
    cast(&mut tapped, dismissal, Some(Target::Card(creature)));
    pass_pair(&mut tapped);
    assert_eq!(
        tapped.state.players[opponent.index()].library.last(),
        Some(&creature)
    );
    act(&mut tapped, Action::ChooseOptional { accept: false });
    settle(&mut tapped);
    assert_eq!(tapped.object_view(architect).zone, Zone::Graveyard);

    announce(&mut game, dismissal, &[]);
    pass_pair(&mut game);
    let rng = game.state.rng.0;
    act(&mut game, Action::ChooseOptional { accept: true });
    act(
        &mut game,
        Action::ChooseSearchZones {
            library: false,
            graveyard: true,
        },
    );
    reject(&mut game, Action::ChooseSearch { card: grand });
    act(&mut game, Action::ChooseSearch { card: architect });
    act(&mut game, Action::FinishSearch);
    assert_eq!(game.object_view(architect).zone, Zone::Hand);
    assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
    assert_eq!(game.state.rng.0, rng);
}

#[test]
fn dovin_architect_gains_draws_taps_and_skips_the_actual_next_untap() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let architect = put(&mut game, player, "Dovin, Architect of Law", Zone::Hand);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let land = put(&mut game, opponent, "Forest", Zone::Battlefield);
    let friendly = put(&mut game, player, "Island", Zone::Battlefield);
    cast(&mut game, architect, None);
    settle(&mut game);
    assert_eq!(game.counter_count(architect, CounterKind::Loyalty), 5);

    let mut plus = game.clone();
    activate(&mut plus, architect, 0, None);
    settle(&mut plus);
    assert_eq!(plus.counter_count(architect, CounterKind::Loyalty), 6);
    assert_eq!(life(&plus, player), 22);
    assert_eq!(plus.hand_count(player), 1);

    let mut minus = game.clone();
    activate(&mut minus, architect, 1, Some(Target::Card(creature)));
    settle(&mut minus);
    assert!(minus.object_view(creature).tapped);
    assert_eq!(
        minus.observe(player).next_controller_untap_locks,
        [minus.object_ref(creature)]
    );
    assert!(!minus.object_view(land).tapped);

    game.add_counter(architect, CounterKind::Loyalty, 5);
    activate(&mut game, architect, 2, Some(Target::Player(opponent)));
    settle(&mut game);
    assert!(game.object_view(creature).tapped);
    assert!(game.object_view(land).tapped);
    assert!(!game.object_view(friendly).tapped);
    assert_eq!(
        game.observe(player).players[opponent.index()].untap_steps_to_skip,
        1
    );
    let late = put(&mut game, opponent, "Forest", Zone::Battlefield);
    game.state.objects[late as usize].tapped = true;
    game.state.step = Step::End;
    game.give_priority();
    pass_pair(&mut game);
    assert_eq!(game.state.active, opponent);
    assert_eq!(game.state.step, Step::Upkeep);
    assert_eq!(
        game.observe(player).players[opponent.index()].untap_steps_to_skip,
        0
    );
    assert!(game.object_view(late).tapped);
}

#[test]
fn grand_arbiter_counts_each_player_hit_and_privately_selects_three() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let arbiter = put(&mut game, player, "Dovin, Grand Arbiter", Zone::Hand);
    let first = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    cast(&mut game, arbiter, None);
    settle(&mut game);
    assert_eq!(game.counter_count(arbiter, CounterKind::Loyalty), 3);
    let mut hits = game.clone();
    activate(&mut hits, arbiter, 0, None);
    settle(&mut hits);
    let events =
        [(first, true), (second, true), (first, false)].map(|(card, combat)| DamageEvent {
            source: hits.damage_source(card),
            target: Target::Player(opponent),
            amount: 1,
            combat,
            preventable: true,
        });
    hits.apply_damage_batch(&events);
    hits.prepare_triggers();
    while let Some(action) = hits
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PutTrigger { .. }))
    {
        act(&mut hits, action);
    }
    settle(&mut hits);
    assert_eq!(hits.counter_count(arbiter, CounterKind::Loyalty), 6);

    let mut tokens = game.clone();
    activate(&mut tokens, arbiter, 1, None);
    settle(&mut tokens);
    let thopter = tokens
        .observe(player)
        .objects
        .into_iter()
        .find(|object| object.is_token())
        .unwrap();
    assert!(thopter.has_subtype("Thopter"));
    assert!(tokens.keywords(thopter.id).contains(Keywords::FLYING));
    assert_eq!(life(&tokens, player), 21);

    for _ in 0..3 {
        put(&mut game, player, "Island", Zone::Library);
    }
    game.add_counter(arbiter, CounterKind::Loyalty, 5);
    activate(&mut game, arbiter, 2, None);
    pass_pair(&mut game);
    assert_eq!(
        game.observe(player)
            .library_selection
            .unwrap()
            .remaining
            .len(),
        10
    );
    assert!(game.observe(opponent).library_selection.is_none());
    for _ in 0..3 {
        choose(&mut game, |action| {
            matches!(action, Action::SelectLibrary { .. })
        });
    }
    if game
        .legal_actions()
        .contains(&Action::FinishLibrarySelection)
    {
        act(&mut game, Action::FinishLibrarySelection);
    }
    settle(&mut game);
    assert_eq!(game.hand_count(player), 3);
    assert_eq!(game.state.players[player.index()].library.len(), 8);
}

#[test]
fn azorius_auras_change_live_abilities_stats_and_combat_legality() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let flier = put(&mut game, opponent, "Healer's Hawk", Zone::Battlefield);
    let giant = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let elf = put(&mut game, opponent, "Llanowar Elves", Zone::Battlefield);
    let tether = put(&mut game, player, "Sky Tether", Zone::Hand);
    let binding = put(&mut game, player, "Lawmage's Binding", Zone::Hand);
    let slimebind = put(&mut game, player, "Slimebind", Zone::Hand);
    cast(&mut game, tether, Some(Target::Card(flier)));
    settle(&mut game);
    assert!(
        game.keywords(flier)
            .contains(Keywords::DEFENDER.union(Keywords::LIFELINK))
    );
    assert!(!game.keywords(flier).contains(Keywords::FLYING));

    game.state.active = opponent;
    game.state.step = Step::BeginCombat;
    cast(&mut game, slimebind, Some(Target::Card(giant)));
    settle(&mut game);
    assert_eq!(stats(&game, giant), (-1, 3));
    game.move_object(slimebind, Zone::Graveyard);
    assert_eq!(stats(&game, giant), (3, 3));
    game.state.priority = player;
    cast(&mut game, binding, Some(Target::Card(elf)));
    settle(&mut game);
    assert!(game.combat_restricted(elf, true));
    assert!(game.combat_restricted(elf, false));
    game.state.priority = opponent;
    assert!(game.legal_actions().iter().all(|action| !matches!(action,
        Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == elf
    )));
    game.move_object(binding, Zone::Graveyard);
    assert!(game.legal_actions().iter().any(|action| matches!(action,
        Action::TapMana { card } | Action::ActivateMana { card, .. } if *card == elf
    )));
}

#[test]
fn mesmerizing_benthid_tracks_live_controlled_illusions() {
    let player = Player::P0;
    let mut game = scenario(player);
    let benthid = put(&mut game, player, "Mesmerizing Benthid", Zone::Hand);
    cast(&mut game, benthid, None);
    pass_pair(&mut game);
    assert!(!game.keywords(benthid).contains(Keywords::HEXPROOF));
    settle(&mut game);
    let illusions: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(illusions.len(), 2);
    for illusion in &illusions {
        assert!(illusion.has_subtype("Illusion"));
        assert_eq!(stats(&game, illusion.id), (0, 2));
    }
    assert!(game.keywords(benthid).contains(Keywords::HEXPROOF));
    game.move_object(illusions[0].id, Zone::Graveyard);
    assert!(game.keywords(benthid).contains(Keywords::HEXPROOF));
    game.move_object(illusions[1].id, Zone::Graveyard);
    assert!(!game.keywords(benthid).contains(Keywords::HEXPROOF));
}

#[test]
fn persistent_petitioners_mill_and_allow_any_number_in_the_deck() {
    let player = Player::P0;
    let opponent = player.other();
    let petitioners = Card::from_name("Persistent Petitioners").unwrap();
    let deck = [vec![petitioners; 5], vec![Card::Forest; 55]].concat();
    assert!(
        Game::new(Config {
            decks: [deck, vec![Card::Forest; 60]],
            seed: 4426,
            starting_player: player,
            deck_rules: DeckRules::Constructed,
        })
        .is_ok()
    );
    let mut game = scenario(player);
    for _ in 0..6 {
        put(&mut game, opponent, "Forest", Zone::Library);
    }
    let mut advisors: Vec<_> = (0..3)
        .map(|_| spawn(&mut game, player, petitioners, Zone::Battlefield))
        .collect();
    let source = advisors[0];
    let bulk = Action::AnnounceActivate {
        card: source,
        ability: 1,
        counter_payment: Counters::default(),
    };
    reject(&mut game, bulk.clone());
    let mut single = game.clone();
    activate(&mut single, source, 0, Some(Target::Player(opponent)));
    settle(&mut single);
    assert!(single.object_view(source).tapped);
    assert_eq!(single.state.players[opponent.index()].library.len(), 13);

    let fourth = spawn(&mut game, player, petitioners, Zone::Battlefield);
    advisors.push(fourth);
    game.state.objects[fourth as usize].summoning_sick = true;
    act(&mut game, bulk);
    choose_target(&mut game, Target::Player(opponent));
    for advisor in advisors.iter().copied() {
        let object = game.object_ref(advisor);
        act(&mut game, Action::ChooseAdditionalCost { object });
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].library.len(), 2);
    assert!(advisors.into_iter().all(|id| game.object_view(id).tapped));
}

#[test]
fn smothering_tithe_assigns_each_draw_payment_to_the_actual_drawing_player() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let tithe = put(&mut game, player, "Smothering Tithe", Zone::Hand);
    cast(&mut game, tithe, None);
    settle(&mut game);
    let owner_mana = game.state.players[player.index()].mana;
    game.state.players[opponent.index()].mana = [0, 0, 0, 0, 0, 2];
    game.draw_many(player, 1);
    game.draw_many(opponent, 2);
    game.prepare_triggers();
    while let Some(action) = game
        .legal_actions()
        .into_iter()
        .find(|action| matches!(action, Action::PutTrigger { .. }))
    {
        act(&mut game, action);
    }
    pass_pair(&mut game);
    let request = game.observe(opponent).resolution_payment.unwrap();
    assert_eq!(request.payer, opponent);
    assert_eq!(request.cost.generic, 2);
    assert!(request.costs.is_empty());
    assert_eq!(request.selected_cost, None);
    choose(&mut game, |action| {
        matches!(action, Action::PayResolutionMana { .. })
    });
    assert_eq!(game.state.players[opponent.index()].mana, [0; 6]);
    pass_pair(&mut game);
    act(&mut game, Action::DeclineResolutionMana);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].mana, owner_mana);
    let treasures: Vec<_> = game
        .observe(player)
        .objects
        .into_iter()
        .filter(|object| object.zone == Zone::Battlefield && object.is_token())
        .collect();
    assert_eq!(treasures.len(), 1);
    assert!(treasures[0].has_subtype("Treasure"));
    assert_eq!(treasures[0].controller, player);
}

#[test]
fn swirling_torrent_orders_both_modes_and_resolves_the_surviving_target() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Swirling Torrent", Zone::Hand);
    let first = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let second = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    act(&mut game, Action::AnnounceCast { card: spell });
    act(&mut game, Action::ChooseMode { mode: 2 });
    choose_target(&mut game, Target::Card(first));
    choose_target(&mut game, Target::Card(second));
    pay(&mut game);
    let mut lost = game.clone();
    lost.move_object(first, Zone::Exile);
    settle(&mut lost);
    assert_eq!(lost.object_view(first).zone, Zone::Exile);
    assert_eq!(lost.object_view(second).zone, Zone::Hand);
    settle(&mut game);
    assert_eq!(
        game.state.players[opponent.index()].library.last(),
        Some(&first)
    );
    assert_eq!(game.object_view(second).zone, Zone::Hand);
}

#[test]
fn senate_griffin_pays_each_printed_hybrid_combination() {
    let player = Player::P0;
    for white in 0..=2 {
        let mut game = scenario(player);
        let griffin = put(&mut game, player, "Senate Griffin", Zone::Hand);
        game.state.players[player.index()].mana = [white, 2 - white, 0, 0, 0, 2];
        cast(&mut game, griffin, None);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        pass_pair(&mut game);
        pass_pair(&mut game);
        arrange_scry(&mut game, player, 1);
        assert_eq!(stats(&game, griffin), (3, 2));
    }
}
