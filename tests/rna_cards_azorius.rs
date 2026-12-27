//! Actual RNA white, blue, and Azorius card interactions.
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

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
            act(&mut game, Action::DeclineEffectPayment);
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
