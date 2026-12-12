//! Two optional target roles are evaluated in order before one damage event.
use crate::support::*;
use rustmage_core::cards::authored::CardRules;
use rustmage_core::{cards::*, engine::*};

const TAKEOVER: CardRules = CardRules {
    effect: Effect::Spell(
        TargetPlan::Groups(&[
            TargetSpec {
                rule: TargetRule::Creature,
                min: 0,
                max: 1,
            },
            TargetSpec {
                rule: TargetRule::Grouped {
                    base: &TargetRule::Creature,
                    constraint: TargetGroupConstraint::OtherThanGroup(0),
                },
                min: 0,
                max: 1,
            },
        ]),
        &[
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(1),
                toughness: Some(1),
            },
            Instruction::SelectGroup(1),
            Instruction::SetBaseStats {
                subject: Subject::Targets,
                power: Some(4),
                toughness: Some(4),
            },
            Instruction::DamageBattlefield {
                filters: &[BattlefieldFilter {
                    kinds: 1,
                    relation: -1,
                    nonland: false,
                    tapped: None,
                    without: Keywords::NONE,
                    subtype: None,
                    max_mana: u32::MAX,
                }],
                players: None,
                amount: 3,
            },
        ],
    ),
    ..CardRules::EMPTY
};

fn target(card: CardId) -> Action {
    Action::ChooseTarget {
        target: Target::Card(card),
    }
}

fn announce_takeover(game: &mut Game, player: Player) {
    let spell = put(game, player, "Divination", Zone::Hand);
    act(game, Action::AnnounceCast { card: spell });
}

#[test]
fn distinct_targets_receive_fixed_bases_before_the_damage_batch() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TAKEOVER)]);
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let small = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let large = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        let unrelated = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let land = put(&mut game, player.other(), "Forest", Zone::Battlefield);
        game.add_counter(small, CounterKind::PlusOne, 1);
        game.add_counter(large, CounterKind::PlusOne, 1);

        announce_takeover(&mut game, player);
        act(&mut game, target(small));
        reject(&mut game, target(small));
        let saved = game.snapshot();
        let mut indexed = scenario(player);
        indexed.restore(&saved).unwrap();
        let choice = target(large);
        let index = indexed
            .legal_actions()
            .iter()
            .position(|action| *action == choice)
            .unwrap();
        act(&mut game, choice);
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        for branch in [&mut game, &mut indexed] {
            pay(branch);
            settle(branch);
            assert_eq!(branch.object_view(small).zone, Zone::Graveyard);
            assert_eq!(branch.object_view(unrelated).zone, Zone::Graveyard);
            assert!(branch.on_battlefield(large));
            assert_eq!(stats(branch, large), (5, 5));
            assert_eq!(branch.object_view(large).damage, 3);
            assert_eq!(branch.object_view(land).damage, 0);
        }
        assert_eq!(game.snapshot(), indexed.snapshot());
        game.begin_step(Step::End);
        game.give_priority();
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        assert_eq!(stats(&game, large), (3, 3));
        assert_eq!(game.object_view(large).damage, 0);
    }
}

#[test]
fn zero_targets_still_deal_damage_and_either_group_can_be_omitted() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TAKEOVER)]);
    let player = Player::P0;
    for (first, second) in [(false, false), (true, false), (false, true)] {
        let mut game = scenario(player);
        let small = put(&mut game, player, "Hill Giant", Zone::Battlefield);
        let large = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
        game.add_counter(small, CounterKind::PlusOne, 1);
        announce_takeover(&mut game, player);
        if first {
            act(&mut game, target(small));
        } else {
            act(&mut game, Action::FinishTargets);
        }
        if second {
            act(&mut game, target(large));
        } else {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.on_battlefield(small), !first);
        assert_eq!(game.on_battlefield(large), second);
        if second {
            assert_eq!(stats(&game, large), (4, 4));
        }
    }
}

#[test]
fn one_stale_role_is_skipped_but_all_illegal_targets_stop_the_whole_spell() {
    let _rules = fixture_rules::activate(&[(Card::Divination, &TAKEOVER)]);
    let player = Player::P0;
    let mut game = scenario(player);
    let small = put(&mut game, player, "Hill Giant", Zone::Battlefield);
    let large = put(&mut game, player.other(), "Bear Cub", Zone::Battlefield);
    let unrelated = put(&mut game, player, "Bear Cub", Zone::Battlefield);
    announce_takeover(&mut game, player);
    act(&mut game, target(small));
    act(&mut game, target(large));
    pay(&mut game);

    let mut all_illegal = game.clone();
    for card in [small, large] {
        all_illegal.move_object(card, Zone::Hand);
    }
    settle(&mut all_illegal);
    assert!(all_illegal.on_battlefield(unrelated));
    assert_eq!(all_illegal.object_view(unrelated).damage, 0);

    game.move_object(small, Zone::Exile);
    game.move_object(small, Zone::Battlefield);
    game.add_counter(small, CounterKind::PlusOne, 1);
    settle(&mut game);
    assert!(game.on_battlefield(small));
    assert_eq!(stats(&game, small), (4, 4));
    assert_eq!(game.object_view(small).damage, 3);
    assert!(game.on_battlefield(large));
    assert_eq!(stats(&game, large), (4, 4));
    assert_eq!(game.object_view(large).damage, 3);
    assert_eq!(game.object_view(unrelated).zone, Zone::Graveyard);
}
