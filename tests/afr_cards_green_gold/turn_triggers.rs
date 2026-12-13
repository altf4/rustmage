use super::costs_and_targets::check_ward;
use super::interoperability::{finish_resolution, take};
use super::observed::*;
use crate::support::{cast, put, reject, scenario, stats};
use rustmage_core::{cards::*, engine::*};

#[test]
fn only_the_cast_tarrasque_has_haste_and_ward_and_its_attack_fights_the_defenders_creature() {
    let p = Player::P0;
    let mut g = scenario(p);
    let own = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let dragon = put(&mut g, p.other(), "Shivan Dragon", Zone::Battlefield);
    put(&mut g, p.other(), "Llanowar Elves", Zone::Battlefield);
    let tar = staged(&mut g, p, 8626, Zone::Hand);
    cast(&mut g, tar, None);
    finish_resolution(&mut g);
    assert!(g.object_view(tar).entered_from_cast_spell);
    assert!(g.object_view(tar).keywords.contains(Keywords::HASTE));
    check_ward(&mut g.clone(), p, tar, 10);

    let mut blinked = g.clone();
    let blink = put(&mut blinked, p, "Scrollshift", Zone::Hand);
    cast(&mut blinked, blink, Some(Target::Card(tar)));
    finish_resolution(&mut blinked);
    assert_ne!(blinked.object_ref(tar), g.object_ref(tar));
    assert!(!blinked.object_view(tar).entered_from_cast_spell);
    assert!(!blinked.object_view(tar).keywords.contains(Keywords::HASTE));
    take(&mut blinked, Action::Pass);
    let shock = put(&mut blinked, p.other(), "Shock", Zone::Hand);
    cast(&mut blinked, shock, Some(Target::Card(tar)));
    assert_eq!(blinked.observe(p).stack.len(), 1);
    finish_resolution(&mut blinked);
    assert_eq!(blinked.object_view(tar).damage, 2);
    reach_action(&mut blinked, Action::FinishAttackers);
    reject(&mut blinked, Action::Attack { card: tar });

    attackers(&mut g, &[tar]);
    reach_action(&mut g, target(dragon));
    reject(&mut g, target(own));
    take(&mut g, target(dragon));
    for removed in [false, true] {
        let mut branch = g.clone();
        if removed {
            take(&mut branch, Action::Pass);
            let escape = put(&mut branch, p.other(), "Unsummon", Zone::Hand);
            branch.state.players[p.other().index()].mana[1] = 1;
            cast(&mut branch, escape, Some(Target::Card(dragon)));
        }
        finish_resolution(&mut branch);
        assert_eq!(
            branch.object_view(dragon).zone,
            if removed { Zone::Hand } else { Zone::Graveyard }
        );
        assert_eq!(branch.object_view(tar).damage, if removed { 0 } else { 5 });
    }
}

#[test]
fn varis_shares_one_venture_across_two_spell_types_and_rewards_completed_rooms() {
    let p = Player::P1;
    let mut game = scenario(p);
    let varis = staged(&mut game, p, 8628, Zone::Battlefield);
    assert!(game.object_view(varis).keywords.contains(Keywords::REACH));
    check_ward(&mut game.clone(), p, varis, 1);
    let land = put(&mut game, p, "Island", Zone::Battlefield);
    let creature = put(&mut game, p, "Grizzly Bears", Zone::Hand);
    let walker = put(&mut game, p, "Chandra, Dressed to Kill", Zone::Hand);
    let dungeon = Card::from_catalogue_id(8694);
    for first in [creature, walker] {
        let mut g = game.clone();
        let second = if first == creature { walker } else { creature };
        cast(&mut g, first, None);
        reach_action(&mut g, Action::ChooseDungeon { dungeon });
        take(&mut g, Action::ChooseDungeon { dungeon });
        finish_resolution(&mut g);
        let entry = g.observe(p).dungeons.unwrap()[p.index()].current.unwrap();
        assert_eq!((entry.dungeon, entry.room), (dungeon, 0));
        cast(&mut g, second, None);
        assert_eq!(g.observe(p.other()).stack.len(), 1);
        finish_resolution(&mut g);
        assert_eq!(
            g.observe(p).dungeons.unwrap()[p.index()].current,
            Some(entry)
        );
        let next = g.state.turn + 1;
        let mut other_turn = g.clone();
        reach(&mut other_turn, |v| {
            v.turn == next && v.step == Step::Main1 && v.viewer == p
        });
        take(&mut other_turn, Action::TapMana { card: land });
        let flash = put(&mut other_turn, p, "Spectral Sailor", Zone::Hand);
        cast(&mut other_turn, flash, None);
        assert!(
            other_turn
                .observe(p.other())
                .stack
                .iter()
                .any(|item| item.source().is_some_and(|s| s.id == varis))
        );
        finish_resolution(&mut other_turn);
        assert_ne!(
            other_turn.observe(p).dungeons.unwrap()[p.index()]
                .current
                .unwrap()
                .room,
            0
        );
        if first == walker {
            continue;
        }

        // Enter the second and third rooms using two further, independent venture events.
        for _ in 0..2 {
            let path = staged(&mut g, p, 8603, Zone::Hand);
            cast(&mut g, path, Some(Target::Card(land)));
            finish_resolution(&mut g);
        }
        let final_room = dungeon.dungeon_rooms().len() - 1;
        let pending = g.observe(p).dungeons.unwrap()[p.index()].current.unwrap();
        assert_ne!(usize::from(pending.room), final_room);
        assert!(tokens(&g, p, 5412).is_empty());
        let path = staged(&mut g, p, 8603, Zone::Hand);
        cast(&mut g, path, Some(Target::Card(land)));
        let last = reach(&mut g, |v| {
            v.dungeons.as_ref().is_some_and(|d| {
                d[p.index()]
                    .current
                    .is_some_and(|r| usize::from(r.room) == final_room)
            }) && v
                .stack
                .iter()
                .any(|s| s.source().is_some_and(|r| r.object == entry.object))
        });
        assert!(last.dungeons.unwrap()[p.index()].completed.is_empty());
        assert!(tokens(&g, p, 5412).is_empty());
        let completion = reach(&mut g, |v| {
            v.stack
                .iter()
                .any(|s| s.source().is_some_and(|r| r.id == varis))
        });
        assert_eq!(
            completion.dungeons.unwrap()[p.index()].completed,
            vec![(dungeon, 1)]
        );
        assert!(tokens(&g, p, 5412).is_empty());
        let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
        cast(&mut g, bounce, Some(Target::Card(varis)));
        finish_resolution(&mut g);
        assert_eq!(g.object_view(varis).zone, Zone::Hand);
        let wolf = tokens(&g, p, 5412);
        assert_eq!(wolf.len(), 1);
        assert_eq!(stats(&g, wolf[0]), (2, 2));
    }
}

#[test]
fn krydles_single_attack_trigger_prices_the_exact_target_and_damage_uses_the_damaged_library() {
    let p = Player::P0;
    let mut root = scenario(p);
    let source = staged(&mut root, p, 8645, Zone::Battlefield);
    let ally = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let own_top = put(&mut root, p, "Opt", Zone::Library);
    let enemy_top = put(&mut root, p.other(), "Mountain", Zone::Library);
    attackers(&mut root, &[source, ally]);
    reach_action(&mut root, target(source));
    assert!(root.legal_actions().contains(&target(blocker)));
    take(&mut root, target(source));
    assert_eq!(root.observe(p).stack.len(), 1);
    root.state.players[p.index()].mana = [0, 1, 0, 0, 0, 2];
    let mut invalid = root.clone();
    let bounce = put(&mut invalid, p, "Unsummon", Zone::Hand);
    cast(&mut invalid, bounce, Some(Target::Card(source)));
    finish_resolution(&mut invalid);
    assert_eq!(invalid.object_view(source).zone, Zone::Hand);
    assert_eq!(invalid.observe(p).players[p.index()].mana[5], 2);

    reach_action(&mut root, Action::DeclineResolutionMana);
    for paid in [false, true] {
        let mut g = root.clone();
        take(
            &mut g,
            if paid {
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 2],
                }
            } else {
                Action::DeclineResolutionMana
            },
        );
        finish_resolution(&mut g);
        assert_eq!(
            g.observe(p).players[p.index()].mana[5],
            if paid { 0 } else { 2 }
        );
        reach_action(&mut g, Action::FinishBlockers);
        assert_eq!(
            g.legal_actions().contains(&Action::Block {
                blocker,
                attacker: source
            }),
            !paid
        );
        assert!(g.legal_actions().contains(&Action::Block {
            blocker,
            attacker: ally
        }));
        take(&mut g, Action::FinishBlockers);
        let arrange = Action::ArrangeLibrary {
            card: own_top,
            destination: LibraryDestination::Bottom,
        };
        reach_action(&mut g, arrange.clone());
        let view = g.observe(p);
        assert_eq!(view.players[p.index()].life, 21);
        assert_eq!(view.players[p.other().index()].life, 16);
        assert_eq!(g.object_view(enemy_top).zone, Zone::Graveyard);
        assert!(view.library_choice.is_some());
        assert!(g.observe(p.other()).library_choice.is_none());
        assert!(g.observe(p.other()).objects.iter().all(|o| o.id != own_top));
        take(&mut g, arrange);
        finish_resolution(&mut g);
        assert_eq!(
            g.state.players[p.index()].library.first().copied(),
            Some(own_top)
        );
    }
}

#[test]
fn shessra_forces_only_possible_blocks_and_the_end_step_draw_requires_a_death_and_payment() {
    let p = Player::P1;
    let mut root = scenario(p);
    let target_blocker = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    let ground = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut root, p, "Spectral Sailor", Zone::Battlefield);
    let shessra = staged(&mut root, p, 8650, Zone::Hand);
    cast(&mut root, shessra, None);
    reach_action(&mut root, target(target_blocker));
    take(&mut root, target(target_blocker));
    finish_resolution(&mut root);
    for attacker in [ground, flyer] {
        let mut g = root.clone();
        attackers(&mut g, &[attacker]);
        let block = Action::Block {
            blocker: target_blocker,
            attacker,
        };
        reach(&mut g, |v| {
            v.step == Step::Blockers
                && (v.actions.contains(&block) || v.actions.contains(&Action::FinishBlockers))
        });
        if attacker == ground {
            reject(&mut g, Action::FinishBlockers);
            take(&mut g, block);
        } else {
            reject(&mut g, block);
        }
        take(&mut g, Action::FinishBlockers);
        let end = reach(&mut g, |v| v.step == Step::End && v.decision == "priority");
        assert_eq!(end.stack.len(), usize::from(attacker == ground));
        if attacker == flyer {
            continue;
        }
        assert_eq!(g.object_view(ground).zone, Zone::Graveyard);
        for life in [1, 2, 8] {
            let mut choice = g.clone();
            choice.state.players[p.index()].life = life;
            let v = reach(&mut choice, |v| {
                v.actions.contains(&Action::DeclineResolutionLife)
                    || (v.stack.is_empty() && v.resolving.is_none() && v.decision == "priority")
            });
            assert_eq!(v.actions.contains(&Action::PayResolutionLife), life >= 2);
            if v.actions.contains(&Action::DeclineResolutionLife) {
                let mut refused = choice.clone();
                take(&mut refused, Action::DeclineResolutionLife);
                finish_resolution(&mut refused);
                assert_eq!(refused.observe(p).players[p.index()].life, life);
                assert_eq!(
                    refused.observe(p).players[p.index()].cards_drawn_this_turn,
                    0
                );
            }
            if life >= 2 {
                take(&mut choice, Action::PayResolutionLife);
                if life == 2 {
                    assert!(choice.outcome().is_some());
                } else {
                    finish_resolution(&mut choice);
                    assert_eq!(choice.observe(p).players[p.index()].life, life - 2);
                    assert_eq!(
                        choice.observe(p).players[p.index()].cards_drawn_this_turn,
                        1
                    );
                }
            }
        }
    }
}

#[test]
fn skeletal_swarming_requires_each_able_skeleton_and_checks_for_a_death_when_its_trigger_resolves()
{
    let p = Player::P0;
    let mut g = scenario(p);
    let skeleton = put(&mut g, p, "Reassembling Skeleton", Zone::Battlefield);
    let changer = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    let rival = put(
        &mut g,
        p.other(),
        "Reassembling Skeleton",
        Zone::Battlefield,
    );
    let base = [skeleton, changer, rival].map(|id| g.object_view(id).power);
    staged(&mut g, p, 8651, Zone::Battlefield);
    for (i, id) in [skeleton, changer, rival].into_iter().enumerate() {
        assert_eq!(g.object_view(id).power, base[i] + i128::from(id != rival));
        assert_eq!(
            g.object_view(id).keywords.contains(Keywords::TRAMPLE),
            id != rival
        );
    }
    let mut kindred = g.clone();
    let core = put(&mut kindred, p, "Firdoch Core", Zone::Battlefield);
    assert!(!kindred.is_creature(core));
    assert!(
        kindred
            .object_view(core)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    assert_eq!(kindred.object_view(skeleton).power, base[0] + 2);
    let rival_core = put(&mut kindred, p.other(), "Firdoch Core", Zone::Battlefield);
    assert!(
        !kindred
            .object_view(rival_core)
            .keywords
            .contains(Keywords::TRAMPLE)
    );
    assert_eq!(kindred.object_view(skeleton).power, base[0] + 2);
    for able in [false, true] {
        let mut branch = g.clone();
        branch.state.objects[changer as usize].tapped = !able;
        reach_action(&mut branch, Action::Attack { card: skeleton });
        reject(&mut branch, Action::FinishAttackers);
        take(&mut branch, Action::Attack { card: skeleton });
        if able {
            reject(&mut branch, Action::FinishAttackers);
            take(&mut branch, Action::Attack { card: changer });
        }
        take(&mut branch, Action::FinishAttackers);
        assert_eq!(
            branch.observe(p.other()).attackers.len(),
            1 + usize::from(able)
        );
    }
    let mut end = scenario(p);
    end.state.step = Step::Main2;
    let provider = staged(&mut end, p, 8651, Zone::Battlefield);
    let victim = put(&mut end, p.other(), "Llanowar Elves", Zone::Battlefield);
    pass_pair(&mut end);
    assert_eq!(
        end.observe(p.other()).stack[0].source().unwrap().id,
        provider
    );
    for death in [false, true] {
        let mut branch = end.clone();
        if death {
            let hit = put(&mut branch, p, "Shock", Zone::Hand);
            branch.state.players[p.index()].mana[3] = 1;
            cast(&mut branch, hit, Some(Target::Card(victim)));
        }
        finish_resolution(&mut branch);
        let created = tokens(&branch, p, 8684);
        assert_eq!(created.len(), 1 + usize::from(death));
        for id in created {
            assert!(branch.object_view(id).tapped);
            assert!(branch.object_view(id).keywords.contains(Keywords::TRAMPLE));
            assert_eq!(stats(&branch, id), (1 + i128::from(death), 1));
        }
    }
}
