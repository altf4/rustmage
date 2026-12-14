use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

#[test]
fn track_down_arranges_three_before_reading_the_actual_new_top() {
    let player = Player::P0;
    let mut game = scenario(player);
    let creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let land = put(&mut game, player, "Plains", Zone::Library);
    let instant = put(&mut game, player, "Shock", Zone::Library);
    let spell = put(&mut game, player, "Track Down", Zone::Hand);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.pending, Pending::EffectLibrary { player });
    for kept in [creature, land, instant] {
        let mut branch = game.clone();
        for card in [instant, land, creature] {
            act(
                &mut branch,
                Action::ArrangeLibrary {
                    card,
                    destination: if card == kept {
                        LibraryDestination::Top
                    } else {
                        LibraryDestination::Bottom
                    },
                },
            );
        }
        settle(&mut branch);
        if kept == instant {
            assert_eq!(branch.top_library_card(player), Some(instant));
            assert_eq!(
                branch.state.players[player.index()].cards_drawn_this_turn,
                0
            );
        } else {
            assert_eq!(branch.object_view(kept).zone, Zone::Hand);
            assert_eq!(
                branch.state.players[player.index()].cards_drawn_this_turn,
                1
            );
        }
    }
}

#[test]
fn traitorous_greed_untaps_adds_two_mana_of_one_color_and_returns_control_at_cleanup() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let victim = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    game.state.objects[victim as usize].tapped = true;
    let greed = put(&mut game, player, "Traitorous Greed", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 4, 0, 0];
    cast(&mut game, greed, Some(Target::Card(victim)));
    pass_pair(&mut game);
    let result = game.object_view(victim);
    assert_eq!(result.controller, player);
    assert!(!result.tapped && result.keywords.contains(Keywords::HASTE));
    reject(
        &mut game,
        Action::ChooseMana {
            production: [1, 1, 0, 0, 0, 0],
        },
    );
    act(
        &mut game,
        Action::ChooseMana {
            production: [0, 2, 0, 0, 0, 0],
        },
    );
    assert_eq!(game.state.players[player.index()].mana, [0, 2, 0, 0, 0, 0]);
    game.begin_step(Step::End);
    pass_pair(&mut game);
    let result = game.object_view(victim);
    assert_eq!(result.controller, opponent);
    assert!(!result.keywords.contains(Keywords::HASTE));
}

#[test]
fn transmogrify_reveals_through_the_target_controllers_first_creature() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let victim = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    game.change_controller(game.object_ref(victim), opponent);
    let other_creature = put(&mut game, player, "Bear Cub", Zone::Library);
    let found = put(&mut game, opponent, "Hill Giant", Zone::Library);
    let skipped = put(&mut game, opponent, "Shock", Zone::Library);
    let spell = put(&mut game, player, "Transmogrify", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    settle(&mut game);
    assert_eq!(game.object_view(victim).zone, Zone::Exile);
    assert_eq!(game.object_view(found).zone, Zone::Battlefield);
    assert_eq!(game.object_view(found).controller, opponent);
    assert_eq!(game.object_view(skipped).zone, Zone::Library);
    assert_eq!(game.top_library_card(player), Some(other_creature));
}

#[test]
fn turn_to_slag_destroys_every_equipment_attached_to_the_damaged_creature() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let victim = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let first = put(&mut game, opponent, "Goldvein Pick", Zone::Battlefield);
    let second = put(&mut game, opponent, "Goldvein Pick", Zone::Battlefield);
    let unattached = put(&mut game, opponent, "Goldvein Pick", Zone::Battlefield);
    for equipment in [first, second] {
        assert!(game.attach_equipment(game.object_ref(equipment), game.object_ref(victim)));
    }
    let spell = put(&mut game, player, "Turn to Slag", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(victim)));
    settle(&mut game);
    for card in [victim, first, second] {
        assert_eq!(game.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(game.object_view(unattached).zone, Zone::Battlefield);
}

#[test]
fn turret_ogre_needs_another_four_power_creature_at_entry_and_resolution() {
    let player = Player::P0;
    let enemy = player.other();
    let mut base = scenario(player);
    let ogre = put(&mut base, player, "Turret Ogre", Zone::Hand);
    let mut alone = base.clone();
    cast(&mut alone, ogre, None);
    settle(&mut alone);
    assert_eq!(alone.state.players[enemy.index()].life, STARTING_LIFE);
    assert!(alone.keywords(ogre).contains(Keywords::REACH));
    let ally = put(&mut base, player, "Serra Angel", Zone::Battlefield);
    cast(&mut base, ogre, None);
    pass_pair(&mut base);
    assert_eq!(base.state.stack.len(), 1);
    let mut absent = base.clone();
    absent.move_object(ally, Zone::Graveyard);
    settle(&mut absent);
    assert_eq!(absent.state.players[enemy.index()].life, STARTING_LIFE);
    settle(&mut base);
    assert_eq!(base.state.players[enemy.index()].life, STARTING_LIFE - 2);
}

#[test]
fn unleash_fury_doubles_power_and_volcanic_geyser_uses_exact_paid_x() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let creature = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let spell = put(&mut game, player, "Unleash Fury", Zone::Hand);
    cast(&mut game, spell, Some(Target::Card(creature)));
    settle(&mut game);
    assert_eq!(stats(&game, creature), (4, 2));

    let geyser = put(&mut game, player, "Volcanic Geyser", Zone::Hand);
    game.state.players[player.index()].mana = [0, 0, 0, 2, 0, 3];
    act(&mut game, Action::AnnounceCast { card: geyser });
    reject(&mut game, Action::ChooseX { value: 4 });
    act(&mut game, Action::ChooseX { value: 3 });
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    pay(&mut game);
    settle(&mut game);
    assert_eq!(game.state.players[opponent.index()].life, STARTING_LIFE - 3);
}

#[test]
fn valorous_steed_creates_a_vigilant_knight_and_wingmare_taxes_receiving_no_creature_type() {
    let player = Player::P0;
    let other = player.other();
    let mut game = scenario(player);
    let steed = put(&mut game, player, "Valorous Steed", Zone::Hand);
    cast(&mut game, steed, None);
    settle(&mut game);
    let knight = game.controlled_token_ids(player).next().unwrap();
    assert_eq!(stats(&game, knight), (2, 2));
    assert!(game.object_view(knight).has_subtype("Knight"));
    for id in [knight, steed] {
        assert!(game.keywords(id).contains(Keywords::VIGILANCE));
    }
    let wingmare = put(&mut game, player, "Vryn Wingmare", Zone::Battlefield);
    assert!(game.keywords(wingmare).contains(Keywords::FLYING));
    for caster in [player, other] {
        let mut branch = game.clone();
        branch.state.active = caster;
        branch.state.priority = caster;
        branch.state.players[caster.index()].mana = [0, 1, 0, 0, 0, 0];
        let opt = put(&mut branch, caster, "Opt", Zone::Hand);
        reject(&mut branch, Action::AnnounceCast { card: opt });
        branch.state.players[caster.index()].mana[5] = 1;
        assert!(
            branch
                .legal_actions()
                .contains(&Action::AnnounceCast { card: opt })
        );
        let creature = put(&mut branch, caster, "Bear Cub", Zone::Hand);
        branch.state.players[caster.index()].mana = [0, 0, 0, 0, 1, 1];
        cast(&mut branch, creature, None);
        settle(&mut branch);
        assert_eq!(branch.object_view(creature).zone, Zone::Battlefield);
    }
}

#[test]
fn insight_preserves_the_first_draw_step_draw_and_tome_anima_qualifies_at_two() {
    let player = Player::P0;
    let mut game = scenario(player);
    put(
        &mut game,
        player,
        "Teferi's Ageless Insight",
        Zone::Battlefield,
    );
    let anima = put(&mut game, player, "Tome Anima", Zone::Battlefield);
    game.begin_step(Step::Upkeep);
    pass_pair(&mut game);
    assert_eq!(game.state.step, Step::Draw);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
    assert!(!game.keywords(anima).contains(Keywords::CANT_BE_BLOCKED));
    game.state.players[player.index()].mana[1] = 1;
    let draw = put(&mut game, player, "Opt", Zone::Hand);
    cast(&mut game, draw, None);
    pass_pair(&mut game);
    let top = game.top_library_card(player).unwrap();
    act(
        &mut game,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    assert!(game.keywords(anima).contains(Keywords::CANT_BE_BLOCKED));
}

#[test]
fn tutelage_loots_then_its_actual_draw_triggers_a_targeted_mill() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let tutelage = put(&mut game, player, "Teferi's Tutelage", Zone::Hand);
    let expected = game.top_library_card(player).unwrap();
    let first = put(&mut game, opponent, "Bear Cub", Zone::Library);
    let second = put(&mut game, opponent, "Shock", Zone::Library);
    cast(&mut game, tutelage, None);
    pass_pair(&mut game);
    pass_pair(&mut game);
    assert_eq!(game.object_view(expected).zone, Zone::Hand);
    assert_eq!(game.object_view(second).zone, Zone::Library);
    act(&mut game, Action::Discard { card: expected });
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(player),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Player(opponent),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    settle(&mut game);
    assert_eq!(game.object_view(expected).zone, Zone::Graveyard);
    assert_eq!(game.object_view(first).zone, Zone::Graveyard);
    assert_eq!(game.object_view(second).zone, Zone::Graveyard);
}

#[test]
fn attacking_with_two_fliers_draws_once_and_battlements_only_boosts_attackers() {
    let player = Player::P0;
    let mut game = scenario(player);
    let battlements = put(&mut game, player, "Warded Battlements", Zone::Battlefield);
    let skimmer = put(&mut game, player, "Tide Skimmer", Zone::Battlefield);
    let ally = put(&mut game, player, "Serra Angel", Zone::Battlefield);
    let ground = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    assert!(game.keywords(battlements).contains(Keywords::DEFENDER));
    assert!(game.keywords(skimmer).contains(Keywords::FLYING));
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    let mut with_ground = game.clone();
    act(&mut with_ground, Action::Attack { card: ally });
    act(&mut with_ground, Action::Attack { card: ground });
    act(&mut with_ground, Action::FinishAttackers);
    assert!(with_ground.state.stack.is_empty());
    assert_eq!(stats(&with_ground, ground), (3, 2));
    assert_eq!(stats(&with_ground, skimmer), (2, 3));

    act(&mut game, Action::Attack { card: ally });
    act(&mut game, Action::Attack { card: skimmer });
    act(&mut game, Action::FinishAttackers);
    assert_eq!(stats(&game, skimmer), (3, 3));
    assert_eq!(stats(&game, ground), (2, 2));
    assert_eq!(game.state.stack.len(), 1);
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}

#[test]
fn twinblade_assassins_draw_once_on_their_own_end_step_after_any_creature_dies() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    put(&mut game, player, "Twinblade Assassins", Zone::Battlefield);
    let victim = put(&mut game, opponent, "Bear Cub", Zone::Battlefield);
    let mut no_death = game.clone();
    no_death.begin_step(Step::End);
    no_death.prepare_triggers();
    assert!(no_death.state.stack.is_empty());

    let shock = put(&mut game, player, "Shock", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(victim)));
    settle(&mut game);
    let mut off_turn = game.clone();
    off_turn.state.active = opponent;
    off_turn.state.priority = opponent;
    off_turn.begin_step(Step::End);
    off_turn.prepare_triggers();
    assert!(off_turn.state.stack.is_empty());
    game.begin_step(Step::End);
    game.prepare_triggers();
    settle(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 1);
}
