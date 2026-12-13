use super::*;
use crate::support::{act, cast, choose, put, reject, scenario, settle};
use rustmage::{Card, CastCostClause, Keywords, Zone};

const MAD_MAGE: Card = Card::from_catalogue_id(8693);
const LOST_MINE: Card = Card::from_catalogue_id(8694);

fn reach(game: &mut Game, wanted: &Action) {
    for _ in 0..64 {
        if game.legal_actions().contains(wanted) {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass
                    | Action::PutTrigger { .. }
                    | Action::FinishBlockers
                    | Action::AssignDamage { .. }
            )
        });
    }
    panic!("missing {wanted:?}");
}

fn drain_room(game: &mut Game, player: Player) {
    for _ in 0..20 {
        let view = game.observe(player);
        if view.stack.is_empty() && view.decision == "priority" {
            return;
        }
        choose(game, |a| {
            matches!(
                a,
                Action::Pass | Action::PutTrigger { .. } | Action::ArrangeLibrary { .. }
            )
        });
    }
    panic!("room did not resolve");
}

fn enter_mad_mage(game: &mut Game, owner: Player) {
    let choice = Action::ChooseDungeon { dungeon: MAD_MAGE };
    reach(game, &choice);
    assert_eq!(game.actor(), Some(owner));
    assert!(game.observe(owner.other()).dungeon_choice.is_none());
    reject(
        game,
        Action::ChooseDungeon {
            dungeon: Card::Forest,
        },
    );
    let before = game.observe(owner).players[owner.index()].life;
    act(game, choice);
    drain_room(game, owner);
    for viewer in [owner, owner.other()] {
        let view = game.observe(viewer);
        let progress = &view.dungeons.as_ref().unwrap()[owner.index()];
        let current = progress.current.unwrap();
        assert_eq!((current.dungeon, current.room), (MAD_MAGE, 0));
        assert!(progress.ventured_this_turn);
        assert_eq!(view.players[owner.index()].life, before + 1);
    }
}

#[test]
fn creature_entries_open_an_owned_dungeon_and_displacer_returns_only_itself() {
    let p = Player::P1;
    for name in [
        "Cloister Gargoyle",
        "Nadaar, Selfless Paladin",
        "Veteran Dungeoneer",
        "Displacer Beast",
        "Eccentric Apprentice",
    ] {
        let mut game = scenario(p);
        let source = put(&mut game, p, name, Zone::Hand);
        cast(&mut game, source, None);
        enter_mad_mage(&mut game, p);
        if name == "Displacer Beast" {
            let before = game.observe(p).players[p.index()]
                .mana
                .into_iter()
                .sum::<u32>();
            act(&mut game, activate(source, 0));
            finish_announcement(&mut game);
            settle(&mut game);
            let after = game.observe(p).players[p.index()]
                .mana
                .into_iter()
                .sum::<u32>();
            assert_eq!(before - after, 4);
            assert_eq!(visible(&game, p, source).zone, Zone::Hand);
            assert_eq!(
                game.observe(p).dungeons.unwrap()[p.index()]
                    .current
                    .unwrap()
                    .room,
                0
            );
        }
    }
}

#[test]
fn a_counterspell_ventures_only_if_its_spell_target_remains_legal() {
    let p = Player::P0;
    let mut game = scenario(p);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let bar = put(&mut game, p, "Bar the Gate", Zone::Hand);
    let response = put(&mut game, p, "Essence Scatter", Zone::Hand);
    cast(&mut game, creature, None);
    cast(&mut game, bar, Some(Target::Spell(creature)));
    let mut invalid = game.clone();
    cast(&mut invalid, response, Some(Target::Spell(creature)));
    settle(&mut invalid);
    assert!(
        invalid
            .observe(p)
            .dungeons
            .as_ref()
            .is_none_or(|rows| !rows[p.index()].ventured_this_turn)
    );
    enter_mad_mage(&mut game, p);
    assert_eq!(visible(&game, p, creature).zone, Zone::Graveyard);
}

#[test]
fn secret_door_completes_a_dungeon_and_the_party_receives_its_live_bonuses() {
    let p = Player::P0;
    let mut game = scenario(p);
    let gargoyle = put(&mut game, p, "Cloister Gargoyle", Zone::Battlefield);
    let gloom = put(&mut game, p, "Gloom Stalker", Zone::Battlefield);
    let paladin = put(&mut game, p, "Nadaar, Selfless Paladin", Zone::Battlefield);
    put(&mut game, p, "Eccentric Apprentice", Zone::Battlefield);
    let knight = put(&mut game, p.other(), "Steadfast Paladin", Zone::Battlefield);
    let door = put(&mut game, p, "Secret Door", Zone::Hand);
    cast(&mut game, door, None);
    settle(&mut game);
    assert_eq!(visible(&game, p, gargoyle).power, 0);
    assert!(
        !visible(&game, p, gloom)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    for decision in [
        Some(Action::ChooseDungeon { dungeon: LOST_MINE }),
        Some(Action::ChooseDungeonRoom { room: 2 }),
        Some(Action::ChooseDungeonRoom { room: 4 }),
        None,
    ] {
        act(&mut game, activate(door, 0));
        choose(
            &mut game,
            |a| matches!(a, Action::PayCosts { payment } if payment[1] == 1),
        );
        if let Some(action) = decision {
            reach(&mut game, &action);
            act(&mut game, action);
        }
        drain_room(&mut game, p);
        assert!(!visible(&game, p, door).tapped);
    }
    let history = game.observe(p).dungeons.unwrap();
    assert_eq!(history[p.index()].completed, [(LOST_MINE, 1)]);
    assert!(history[p.index()].current.is_none());
    assert!(history[p.other().index()].completed.is_empty());
    let airborne = visible(&game, p, gargoyle);
    assert_eq!((airborne.power, airborne.toughness), (4, 5));
    assert!(airborne.keywords.contains(Keywords::FLYING));
    assert!(
        visible(&game, p, gloom)
            .keywords
            .contains(Keywords::DOUBLE_STRIKE)
    );
    assert_eq!(visible(&game, p, paladin).power, 3);
    assert_eq!(visible(&game, p, door).power, 1);
    advance_to(&mut game, &target(knight));
    let mut no_bird = game.clone();
    act(&mut no_bird, Action::FinishTargets);
    settle(&mut no_bird);
    assert_eq!(visible(&no_bird, p, knight).power, 2);
    act(&mut game, target(knight));
    settle(&mut game);
    let bird = visible(&game, p, knight);
    assert_eq!((bird.power, bird.toughness), (1, 1));
    assert!(bird.has_subtype("Bird"));
    assert!(!bird.has_subtype("Knight"));
    assert!(bird.keywords.contains(Keywords::FLYING));
    assert!(bird.keywords.contains(Keywords::LIFELINK));
    next_main(&mut game, p.other());
    assert!(visible(&game, p, knight).has_subtype("Knight"));
}

#[test]
fn sentry_prevents_a_second_venture_while_present_and_player_hexproof_blocks_targeting() {
    let p = Player::P0;
    let mut game = scenario(p);
    let sentry = put(&mut game, p.other(), "Keen-Eared Sentry", Zone::Battlefield);
    let first = put(&mut game, p, "Veteran Dungeoneer", Zone::Hand);
    let second = put(&mut game, p, "Cloister Gargoyle", Zone::Hand);
    let third = put(&mut game, p, "Displacer Beast", Zone::Hand);
    let shock = put(&mut game, p, "Shock", Zone::Hand);
    let mut targets = game.clone();
    act(&mut targets, Action::AnnounceCast { card: shock });
    reject(
        &mut targets,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    act(&mut targets, target(sentry));
    finish_announcement(&mut targets);
    settle(&mut targets);
    cast(&mut game, first, None);
    enter_mad_mage(&mut game, p);
    cast(&mut game, second, None);
    settle(&mut game);
    assert_eq!(
        game.observe(p).dungeons.unwrap()[p.index()]
            .current
            .unwrap()
            .room,
        0
    );
    let bounce = put(&mut game, p, "Unsummon", Zone::Hand);
    cast(&mut game, bounce, Some(Target::Card(sentry)));
    settle(&mut game);
    cast(&mut game, third, None);
    // The first room of this dungeon has only one exit.
    for _ in 0..12 {
        if game.observe(p).library_choice.is_some() {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. })
        });
    }
    assert!(game.observe(p).library_choice.is_some());
    drain_room(&mut game, p);
    assert_eq!(
        game.observe(p).dungeons.unwrap()[p.index()]
            .current
            .unwrap()
            .room,
        1
    );
}

#[test]
fn equipment_and_planar_ally_venture_at_declaration_before_damage() {
    let p = Player::P0;
    for equipment in [false, true] {
        let mut game = scenario(p);
        let attacker = if equipment {
            let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
            let torch = put(&mut game, p, "Delver's Torch", Zone::Hand);
            cast(&mut game, torch, None);
            settle(&mut game);
            act(&mut game, activate(torch, 0));
            act(&mut game, target(bearer));
            finish_announcement(&mut game);
            settle(&mut game);
            assert_eq!(
                (
                    visible(&game, p, bearer).power,
                    visible(&game, p, bearer).toughness
                ),
                (3, 3)
            );
            bearer
        } else {
            put(&mut game, p, "Planar Ally", Zone::Battlefield)
        };
        let declare = Action::Attack { card: attacker };
        reach(&mut game, &declare);
        act(&mut game, declare);
        act(&mut game, Action::FinishAttackers);
        assert_eq!(game.observe(p).stack.len(), 1);
        enter_mad_mage(&mut game, p);
        assert_eq!(game.observe(p).players[p.other().index()].life, 20);
    }
}

#[test]
fn combat_damage_ventures_for_the_attacker_controller_including_an_opponents_aura() {
    let p = Player::P1;
    for name in ["Fly", "Shortcut Seeker", "Yuan-Ti Malison"] {
        let mut game = scenario(if name == "Fly" { p.other() } else { p });
        let attacker = if name == "Fly" {
            let bearer = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
            let aura = put(&mut game, p.other(), name, Zone::Hand);
            cast(&mut game, aura, Some(Target::Card(bearer)));
            settle(&mut game);
            assert!(
                visible(&game, p, bearer)
                    .keywords
                    .contains(Keywords::FLYING)
            );
            next_main(&mut game, p);
            bearer
        } else {
            put(&mut game, p, name, Zone::Battlefield)
        };
        let partner = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
        let blocker = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
        let declare = Action::Attack { card: attacker };
        reach(&mut game, &declare);
        act(&mut game, declare);
        if name == "Yuan-Ti Malison" {
            let mut together = game.clone();
            act(&mut together, Action::Attack { card: partner });
            act(&mut together, Action::FinishAttackers);
            let block = Action::Block { blocker, attacker };
            reach(&mut together, &block);
            act(&mut together, block);
        }
        act(&mut game, Action::FinishAttackers);
        assert!(game.observe(p).stack.is_empty());
        if name == "Yuan-Ti Malison" {
            reach(&mut game, &Action::FinishBlockers);
            reject(&mut game, Action::Block { blocker, attacker });
        }
        let power = visible(&game, p, attacker).power;
        let life = game.observe(p).players[p.other().index()].life;
        enter_mad_mage(&mut game, p);
        let view = game.observe(p);
        assert_eq!(view.players[p.other().index()].life, life - power);
        assert!(view.dungeons.unwrap()[p.other().index()].current.is_none());
    }
}

#[test]
fn ranger_requires_another_creature_but_allows_a_newly_cast_helper() {
    let p = Player::P0;
    let mut game = scenario(p);
    let hawk = put(&mut game, p, "Ranger's Hawk", Zone::Battlefield);
    let foreign = put(&mut game, p.other(), "Grizzly Bears", Zone::Battlefield);
    reject(&mut game, activate(hawk, 0));
    let helper = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    cast(&mut game, helper, None);
    settle(&mut game);
    act(&mut game, activate(hawk, 0));
    if game.legal_actions().contains(&Action::BeginOrderedCosts) {
        act(&mut game, Action::BeginOrderedCosts);
    }
    if let Some(costs) = game.observe(p).cast_costs {
        if let Some(clause) = costs
            .clauses
            .iter()
            .position(|c| c.clause == CastCostClause::Additional)
        {
            let choose_clause = Action::ChooseCastCost {
                clause: clause as u16,
            };
            if game.legal_actions().contains(&choose_clause) {
                act(&mut game, choose_clause);
            }
        }
    }
    let choice = |id| Action::ChooseAdditionalCost {
        object: visible(&game, p, id).reference,
    };
    let [self_cost, hostile_cost, valid] = [hawk, foreign, helper].map(choice);
    reject(&mut game, self_cost);
    reject(&mut game, hostile_cost);
    act(&mut game, valid);
    for _ in 0..8 {
        if !game.observe(p).stack.is_empty() {
            break;
        }
        choose(&mut game, |a| {
            matches!(a, Action::PayCosts { .. } | Action::ChooseCastCost { .. })
        });
    }
    assert!(visible(&game, p, hawk).tapped && visible(&game, p, helper).tapped);
    enter_mad_mage(&mut game, p);
}
