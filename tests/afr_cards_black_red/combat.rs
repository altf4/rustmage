use super::{replay_observed_choice, support::*, tokens};
use rustmage_core::{
    cards::{Card, CounterKind, Counters, Keywords},
    engine::*,
    rng::Rng,
};

const TREASURE: Card = Card::from_catalogue_id(5302);

pub(super) fn declare(game: &mut Game, attackers: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in attackers {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
}

#[test]
fn attack_rolls_grant_their_own_effect_before_blockers_are_declared() {
    const LIGHTFOOT_ROGUE: Card = Card::from_catalogue_id(8532);
    const CHAOS_CHANNELER: Card = Card::from_catalogue_id(8556);
    const HOARDING_OGRE: Card = Card::from_catalogue_id(8566);
    for identity in [LIGHTFOOT_ROGUE, CHAOS_CHANNELER, HOARDING_OGRE] {
        for (seed, face, quantity) in [(7, 8, 1), (4, 19, 2), (17, 20, 3)] {
            let player = Player::P1;
            let mut game = scenario(player);
            let attacker = spawn(&mut game, player, identity, Zone::Battlefield);
            let library = ["Swamp", "Mountain", "Island"]
                .map(|name| put(&mut game, player, name, Zone::Library));
            declare(&mut game, &[attacker]);
            game.state.rng = Rng(seed);
            act(&mut game, Action::Pass);
            replay_observed_choice(&mut game, Action::Pass);
            let observed = game.observe(player.other());
            assert_eq!(observed.last_dice_roll.as_ref().unwrap().kept, [face]);
            if identity == LIGHTFOOT_ROGUE {
                let rogue = observed.objects.iter().find(|o| o.id == attacker).unwrap();
                assert_eq!(
                    rogue.power,
                    if face == 8 {
                        2
                    } else if face == 19 {
                        3
                    } else {
                        5
                    }
                );
                assert!(rogue.keywords.contains(Keywords::DEATHTOUCH));
                assert_eq!(rogue.keywords.contains(Keywords::FIRST_STRIKE), face == 20);
            } else if identity == CHAOS_CHANNELER {
                let expected = &library[library.len() - quantity..];
                for card in expected {
                    assert!(
                        observed
                            .objects
                            .iter()
                            .any(|o| o.id == *card && o.zone == Zone::Exile)
                    );
                }
                assert_eq!(observed.exile_permissions.len(), quantity);
            } else {
                assert_eq!(tokens(&observed, player, TREASURE).len(), quantity);
            }
        }
    }
}

#[test]
fn player_damage_creates_the_correct_factory_or_counter_count_and_ventures_for_its_dealer() {
    const DRIDER: Card = Card::from_catalogue_id(8519);
    const HOARD_ROBBER: Card = Card::from_catalogue_id(8531);
    const WESTGATE_REGENT: Card = Card::from_catalogue_id(8546);
    const FANG_BLADE: Card = Card::from_catalogue_id(8548);
    const SPIDER: Card = Card::from_catalogue_id(8685);
    const MAD_MAGE: Card = Card::from_catalogue_id(8693);
    for (identity, power) in [
        (DRIDER, 4),
        (HOARD_ROBBER, 1),
        (WESTGATE_REGENT, 4),
        (FANG_BLADE, 2),
    ] {
        let player = Player::P0;
        let mut game = scenario(player);
        let creature = spawn(&mut game, player, identity, Zone::Battlefield);
        declare(&mut game, &[creature]);
        for _ in 0..36 {
            let view = game.observe(player);
            if view.dungeon_choice.is_some() {
                assert_eq!(identity, FANG_BLADE);
                replay_observed_choice(&mut game, Action::ChooseDungeon { dungeon: MAD_MAGE });
            } else if view.step == Step::EndCombat
                && view.stack.is_empty()
                && view.resolving.is_none()
            {
                break;
            } else {
                choose(&mut game, |action| {
                    matches!(
                        action,
                        Action::Pass | Action::FinishBlockers | Action::AssignDamage { .. }
                    )
                });
            }
        }
        let view = game.observe(player.other());
        assert_eq!(view.step, Step::EndCombat);
        assert_eq!(view.players[player.other().index()].life, 20 - power);
        if identity == DRIDER {
            let tokens = tokens(&view, player, SPIDER);
            assert_eq!(tokens.len(), 1);
            assert_eq!((tokens[0].power, tokens[0].toughness), (2, 1));
            assert!(
                tokens[0]
                    .keywords
                    .contains(Keywords::REACH.union(Keywords::MENACE))
            );
        } else if identity == HOARD_ROBBER {
            assert_eq!(tokens(&view, player, TREASURE).len(), 1);
        } else if identity == WESTGATE_REGENT {
            assert_eq!(game.counter_count(creature, CounterKind::PlusOne), 4);
        } else {
            assert_eq!(
                view.dungeons.as_ref().unwrap()[player.index()]
                    .current
                    .unwrap()
                    .dungeon,
                MAD_MAGE
            );
            assert_eq!(view.players[player.index()].life, 21);
        }
    }
}

#[test]
fn a_paid_roll_exposes_one_result_to_both_players_and_only_the_twenty_creates_treasures() {
    const HERALD_OF_HADAR: Card = Card::from_catalogue_id(8529);
    for (seed, face, gain, expected_tokens) in [(7, 8, 0, 0), (4, 19, 2, 0), (17, 20, 2, 2)] {
        let player = Player::P1;
        let mut game = scenario(player);
        let herald = spawn(&mut game, player, HERALD_OF_HADAR, Zone::Battlefield);
        let activate = Action::AnnounceActivate {
            card: herald,
            ability: 0,
            counter_payment: Counters::default(),
        };
        game.state.players[player.index()].mana = [0, 0, 1, 0, 0, 4];
        reject(&mut game, activate.clone());
        game.state.players[player.index()].mana[5] += 1;
        act(&mut game, activate);
        pay(&mut game);
        game.state.rng = Rng(seed);
        act(&mut game, Action::Pass);
        replay_observed_choice(&mut game, Action::Pass);
        for viewer in [player, player.other()] {
            let view = game.observe(viewer);
            assert_eq!(view.last_dice_roll.as_ref().unwrap().kept, [face]);
            assert_eq!(view.players[player.index()].life, 20 + gain);
            assert_eq!(view.players[player.other().index()].life, 18);
            assert_eq!(tokens(&view, player, TREASURE).len(), expected_tokens);
        }
    }
}
