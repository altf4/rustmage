use crate::{
    combat::declare, finish_targets, pass_pair, pay_if_offered, replay_observed_choice, support::*,
    tokens,
};
use rustmage_core::{
    cards::{Card, Counters, Keywords},
    engine::*,
    rng::Rng,
};

const BEHOLDER: Card = Card::from_catalogue_id(8510);
const EARTH_CULT: Card = Card::from_catalogue_id(8561);
const PLUNDERER: Card = Card::from_catalogue_id(8578);
const RUST_MONSTER: Card = Card::from_catalogue_id(8581);
const GNOLL_CAMP: Card = Card::from_catalogue_id(8588);
const TREASURE: Card = Card::from_catalogue_id(5302);

#[test]
fn beholder_lets_the_opponent_choose_the_enchantment_or_gives_menace_to_the_existing_team() {
    let player = Player::P1;
    let enemy = player.other();
    let mut root = scenario(player);
    let beholder = spawn(&mut root, player, BEHOLDER, Zone::Hand);
    let ally = spawn(&mut root, player, RUST_MONSTER, Zone::Battlefield);
    let rival = spawn(&mut root, enemy, RUST_MONSTER, Zone::Battlefield);
    const CLASS: Card = Card::from_catalogue_id(8551);
    let our_class = spawn(&mut root, player, CLASS, Zone::Battlefield);
    let first = spawn(&mut root, enemy, CLASS, Zone::Battlefield);
    let second = spawn(&mut root, enemy, CLASS, Zone::Battlefield);
    cast(&mut root, beholder, None);
    pass_pair(&mut root);
    for mode in [0, 1] {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseMode { mode });
        if mode == 0 {
            pass_pair(&mut game);
            assert_eq!(game.actor(), Some(enemy));
            for invalid in [rival, our_class] {
                let object = game.object_ref(invalid);
                reject(&mut game, Action::Sacrifice { object });
            }
            let object = game.object_ref(second);
            replay_observed_choice(&mut game, Action::Sacrifice { object });
            settle(&mut game);
            assert_eq!(game.object_view(first).zone, Zone::Battlefield);
            assert_eq!(game.object_view(second).zone, Zone::Graveyard);
            assert!(!game.object_view(ally).keywords.contains(Keywords::MENACE));
        } else {
            settle(&mut game);
            let late = spawn(&mut game, player, RUST_MONSTER, Zone::Hand);
            cast(&mut game, late, None);
            settle(&mut game);
            for (id, menace) in [
                (ally, true),
                (beholder, true),
                (rival, false),
                (late, false),
            ] {
                assert_eq!(
                    game.object_view(id).keywords.contains(Keywords::MENACE),
                    menace
                );
            }
            assert_eq!(game.object_view(second).zone, Zone::Battlefield);
        }
    }
}

#[test]
fn earth_cult_rolls_choose_the_required_permanents_in_turn_order_and_sacrifice_together() {
    let player = Player::P0;
    let other = player.other();
    let mut root = scenario(player);
    let elemental = spawn(&mut root, player, EARTH_CULT, Zone::Hand);
    let land = put(&mut root, player, "Mountain", Zone::Battlefield);
    let enemy_land = put(&mut root, other, "Swamp", Zone::Battlefield);
    let enemy_creature = spawn(&mut root, other, RUST_MONSTER, Zone::Battlefield);
    let spare = put(&mut root, other, "Forest", Zone::Battlefield);
    cast(&mut root, elemental, None);
    pass_pair(&mut root);
    for (seed, face, each, amount) in [(7, 8, true, 1), (4, 19, false, 1), (17, 20, false, 2)] {
        let mut game = root.clone();
        game.state.rng = Rng(seed);
        pass_pair(&mut game);
        assert_eq!(game.observe(other).last_dice_roll.unwrap().kept, [face]);
        if each {
            assert_eq!(game.actor(), Some(player));
            let object = game.object_ref(land);
            replay_observed_choice(&mut game, Action::Sacrifice { object });
            assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        }
        assert_eq!(game.actor(), Some(other));
        let friendly = game.object_ref(land);
        reject(&mut game, Action::Sacrifice { object: friendly });
        let object = game.object_ref(enemy_land);
        replay_observed_choice(&mut game, Action::Sacrifice { object });
        if amount == 2 {
            assert_eq!(game.object_view(enemy_land).zone, Zone::Battlefield);
            reject(&mut game, Action::Sacrifice { object });
            let object = game.object_ref(enemy_creature);
            replay_observed_choice(&mut game, Action::Sacrifice { object });
        }
        settle(&mut game);
        for (id, sacrificed) in [
            (land, each),
            (enemy_land, true),
            (enemy_creature, amount == 2),
            (elemental, false),
            (spare, false),
        ] {
            assert_eq!(
                game.object_view(id).zone,
                if sacrificed {
                    Zone::Graveyard
                } else {
                    Zone::Battlefield
                }
            );
        }
    }
}

#[test]
fn plunderers_artifact_and_treasure_modes_feed_a_repeatable_artifact_sacrifice() {
    const BOOTS: Card = Card::from_catalogue_id(8553);
    let player = Player::P1;
    let mut root = scenario(player);
    let barbarian = spawn(&mut root, player, PLUNDERER, Zone::Hand);
    let rust = spawn(&mut root, player, RUST_MONSTER, Zone::Battlefield);
    let own = spawn(&mut root, player, BOOTS, Zone::Battlefield);
    let enemy = spawn(&mut root, player.other(), BOOTS, Zone::Battlefield);
    cast(&mut root, barbarian, None);
    pass_pair(&mut root);
    for mode in [0, 1] {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseMode { mode });
        if mode == 0 {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(rust),
                },
            );
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(enemy),
                },
            );
            finish_targets(&mut game);
            settle(&mut game);
            assert_eq!(game.object_view(enemy).zone, Zone::Graveyard);
            assert!(tokens(&game.observe(player), player, TREASURE).is_empty());
        } else {
            settle(&mut game);
            let view = game.observe(player);
            let treasure = tokens(&view, player, TREASURE);
            assert_eq!(treasure.len(), 1);
            for (id, power) in [(treasure[0].id, 4), (own, 6)] {
                act(
                    &mut game,
                    Action::AnnounceActivate {
                        card: rust,
                        ability: 0,
                        counter_payment: Counters::default(),
                    },
                );
                for wrong in [enemy, barbarian] {
                    let object = game.object_ref(wrong);
                    reject(&mut game, Action::ChooseAdditionalCost { object });
                }
                let object = game.object_ref(id);
                replay_observed_choice(&mut game, Action::ChooseAdditionalCost { object });
                pay_if_offered(&mut game);
                assert_eq!(game.object_view(rust).power, power - 2);
                settle(&mut game);
                let attacker = game.object_view(rust);
                assert_eq!((attacker.power, attacker.toughness), (power, 1));
                assert!(attacker.keywords.contains(Keywords::FIRST_STRIKE));
            }
            assert_eq!(game.object_view(enemy).zone, Zone::Battlefield);
            assert_eq!(game.object_view(own).zone, Zone::Graveyard);
            assert!(tokens(&game.observe(player), player, TREASURE).is_empty());
        }
    }
}

#[test]
fn gnoll_camp_targets_zero_one_or_two_blockers_or_pumps_its_single_target() {
    let player = Player::P0;
    let mut root = scenario(player);
    let spell = spawn(&mut root, player, GNOLL_CAMP, Zone::Hand);
    let attacker = put(&mut root, player, "Hill Giant", Zone::Battlefield);
    let blockers = [Card::GrizzlyBears, Card::GoblinPiker, Card::HillGiant]
        .map(|c| spawn(&mut root, player.other(), c, Zone::Battlefield));
    act(&mut root, Action::AnnounceCast { card: spell });
    let mut pump = root.clone();
    replay_observed_choice(&mut pump, Action::ChooseMode { mode: 1 });
    act(
        &mut pump,
        Action::ChooseTarget {
            target: Target::Card(attacker),
        },
    );
    finish_targets(&mut pump);
    pay(&mut pump);
    settle(&mut pump);
    assert_eq!(stats(&pump, attacker), (6, 4));
    for count in 0..=2 {
        let mut game = root.clone();
        replay_observed_choice(&mut game, Action::ChooseMode { mode: 0 });
        for &blocker in &blockers[..count] {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(blocker),
                },
            );
        }
        finish_targets(&mut game);
        pay(&mut game);
        settle(&mut game);
        declare(&mut game, &[attacker]);
        pass_pair(&mut game);
        for (index, &blocker) in blockers.iter().enumerate() {
            let block = Action::Block { blocker, attacker };
            assert_eq!(
                game.observe(player.other()).actions.contains(&block),
                index >= count
            );
            if index < count {
                reject(&mut game, block);
            }
        }
    }
}
