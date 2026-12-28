use super::{activate, pass_pair};
use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn mind_rot_uses_the_target_players_private_hand_and_allows_self_target() {
    let player = Player::P0;
    for target in [player, player.other()] {
        let mut game = scenario(player);
        let spell = put(&mut game, player, "Mind Rot", Zone::Hand);
        let first = put(&mut game, target, "Island", Zone::Hand);
        let second = put(&mut game, target, "Swamp", Zone::Hand);
        let remaining = put(&mut game, target, "Plains", Zone::Hand);
        let other = put(&mut game, target.other(), "Mountain", Zone::Hand);
        cast(&mut game, spell, Some(Target::Player(target)));
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(target));
        reject(&mut game, Action::Discard { card: other });
        let save = game.snapshot();
        let discard = Action::Discard { card: first };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == discard)
            .unwrap();
        let mut indexed = game.clone();
        indexed.apply_index(target, game.revision(), index).unwrap();
        act(&mut game, discard);
        assert_eq!(game.snapshot(), indexed.snapshot());
        assert!(game.observe(target.other()).effect_discards.is_empty());
        act(&mut game, Action::Discard { card: second });
        assert_eq!(game.object_view(first).zone, Zone::Graveyard);
        assert_eq!(game.object_view(second).zone, Zone::Graveyard);
        assert_eq!(game.object_view(remaining).zone, Zone::Hand);
        indexed.restore(&save).unwrap();
        assert_eq!(indexed.object_view(first).zone, Zone::Hand);
    }
}

#[test]
fn miscast_excludes_creatures_and_the_target_controller_can_pay_exactly_three() {
    let active = Player::P0;
    for pay_tax in [false, true] {
        let mut game = scenario(active);
        let opposing = active.other();
        let creature = put(&mut game, active, "Grizzly Bears", Zone::Hand);
        let spell = put(&mut game, active, "Shock", Zone::Hand);
        let counter = put(&mut game, opposing, "Miscast", Zone::Hand);
        cast(&mut game, creature, None);
        cast(&mut game, spell, Some(Target::Player(opposing)));
        act(&mut game, Action::Pass);
        game.state.players[active.index()].mana = [0, 0, 0, 0, 0, 3];
        act(&mut game, Action::AnnounceCast { card: counter });
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(creature),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Spell(spell),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        pass_pair(&mut game);
        assert_eq!(game.actor(), Some(active));
        if pay_tax {
            act(
                &mut game,
                Action::PayResolutionMana {
                    payment: [0, 0, 0, 0, 0, 3],
                },
            );
            assert_eq!(game.state.players[active.index()].mana, [0; 6]);
        } else {
            act(&mut game, Action::DeclineResolutionMana);
        }
        settle(&mut game);
        assert_eq!(game.object_view(creature).zone, Zone::Battlefield);
        assert_eq!(
            game.state.players[opposing.index()].life,
            if pay_tax { 18 } else { 20 }
        );
    }
}

#[test]
fn mistral_singer_has_flying_and_only_its_controllers_noncreature_cast_triggers_prowess() {
    let player = Player::P0;
    let mut game = scenario(player);
    let singer = put(&mut game, player, "Mistral Singer", Zone::Hand);
    let bear = put(&mut game, player, "Grizzly Bears", Zone::Hand);
    let draw = put(&mut game, player, "Quick Study", Zone::Hand);
    cast(&mut game, singer, None);
    settle(&mut game);
    assert!(game.object_view(singer).keywords.contains(Keywords::FLYING));
    cast(&mut game, bear, None);
    settle(&mut game);
    assert_eq!(stats(&game, singer), (2, 2));
    cast(&mut game, draw, None);
    settle(&mut game);
    assert_eq!(stats(&game, singer), (3, 3));
}

#[test]
fn mystic_skyfish_gains_flying_for_the_second_draw_even_on_the_opponents_turn() {
    let owner = Player::P0;
    for active in [owner, owner.other()] {
        let mut game = scenario(active);
        let skyfish = put(&mut game, owner, "Mystic Skyfish", Zone::Battlefield);
        assert!(
            !game
                .object_view(skyfish)
                .keywords
                .contains(Keywords::FLYING)
        );
        if active != owner {
            act(&mut game, Action::Pass);
        }
        let draw = put(&mut game, owner, "Quick Study", Zone::Hand);
        cast(&mut game, draw, None);
        pass_pair(&mut game);
        assert_eq!(game.state.stack.len(), 1);
        assert_eq!(game.state.stack[0].source.unwrap().id, skyfish);
        settle(&mut game);
        assert!(
            game.object_view(skyfish)
                .keywords
                .contains(Keywords::FLYING)
        );
    }
}

#[test]
fn onakke_ogre_trades_with_a_bear_in_combat() {
    let player = Player::P0;
    let mut game = scenario(player);
    let ogre = put(&mut game, player, "Onakke Ogre", Zone::Battlefield);
    let bear = put(
        &mut game,
        player.other(),
        "Grizzly Bears",
        Zone::Battlefield,
    );
    assert_eq!(stats(&game, ogre), (4, 2));
    game.begin_step(Step::BeginCombat);
    pass_pair(&mut game);
    act(&mut game, Action::Attack { card: ogre });
    act(&mut game, Action::FinishAttackers);
    pass_pair(&mut game);
    act(
        &mut game,
        Action::Block {
            blocker: bear,
            attacker: ogre,
        },
    );
    act(&mut game, Action::FinishBlockers);
    pass_pair(&mut game);
    assert_eq!(game.object_view(ogre).zone, Zone::Graveyard);
    assert_eq!(game.object_view(bear).zone, Zone::Graveyard);
}

#[test]
fn pitchburn_devils_deal_three_from_the_graveyard_and_do_not_trigger_on_exile() {
    let player = Player::P0;
    for destination in [Zone::Exile, Zone::Graveyard] {
        let mut game = scenario(player);
        let devils = put(&mut game, player, "Pitchburn Devils", Zone::Battlefield);
        game.move_object(devils, destination);
        game.prepare_triggers();
        if destination == Zone::Graveyard {
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Player(player.other()),
                },
            );
        }
        settle(&mut game);
        assert_eq!(
            game.state.players[player.other().index()].life,
            if destination == Zone::Graveyard {
                17
            } else {
                20
            }
        );
    }
}

#[test]
fn palladium_myr_and_radiant_fountain_produce_their_exact_colorless_amounts() {
    let player = Player::P0;
    for (name, amount) in [("Palladium Myr", 2), ("Radiant Fountain", 1)] {
        let mut game = scenario(player);
        let card = put(&mut game, player, name, Zone::Hand);
        if amount == 1 {
            act(&mut game, Action::PlayLand { card });
            assert_eq!(game.state.players[player.index()].life, 20);
            settle(&mut game);
            assert_eq!(game.state.players[player.index()].life, 22);
        } else {
            cast(&mut game, card, None);
            settle(&mut game);
            assert!(!game.legal_actions().iter().any(|action| matches!(action, Action::ActivateMana { card: source, .. } if *source == card)));
            game.state.objects[card as usize].summoning_sick = false;
        }
        game.state.players[player.index()].mana = [0; 6];
        choose(
            &mut game,
            |action| matches!(action, Action::ActivateMana { card: source, .. } if *source == card),
        );
        assert!(game.object_view(card).tapped);
        assert_eq!(
            game.state.players[player.index()].mana,
            [0, 0, 0, 0, 0, amount]
        );
    }
}

#[test]
fn prismite_converts_two_even_while_tapped_and_summoning_sick() {
    let player = Player::P0;
    let mut game = scenario(player);
    let prismite = put(&mut game, player, "Prismite", Zone::Battlefield);
    game.state.objects[prismite as usize].tapped = true;
    game.state.objects[prismite as usize].summoning_sick = true;
    game.state.players[player.index()].mana = [0; 6];
    let mana = Action::ActivateMana {
        card: prismite,
        ability: 0,
        payment: [0, 0, 0, 0, 0, 2],
        counter_payment: Counters::default(),
        production: [0, 0, 0, 0, 1, 0],
    };
    reject(&mut game, mana.clone());
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 2];
    act(&mut game, mana);
    assert_eq!(game.state.players[player.index()].mana, [0, 0, 0, 0, 1, 0]);
    assert!(game.object_view(prismite).tapped);
}

#[test]
fn rain_of_revelation_draws_three_then_requires_one_private_discard() {
    let player = Player::P0;
    let mut game = scenario(player);
    let spell = put(&mut game, player, "Rain of Revelation", Zone::Hand);
    let top = put(&mut game, player, "Grizzly Bears", Zone::Library);
    cast(&mut game, spell, None);
    pass_pair(&mut game);
    assert_eq!(game.state.players[player.index()].cards_drawn_this_turn, 3);
    assert_eq!(game.object_view(top).zone, Zone::Hand);
    assert!(
        game.observe(player.other())
            .objects
            .iter()
            .all(|object| object.id != top)
    );
    reject(&mut game, Action::Pass);
    act(&mut game, Action::Discard { card: top });
    assert_eq!(game.object_view(top).zone, Zone::Graveyard);
}

#[test]
fn rangers_guile_grows_an_own_creature_and_invalidates_the_pending_opposing_spell() {
    let active = Player::P0;
    let defender = active.other();
    let mut game = scenario(active);
    let bear = put(&mut game, defender, "Grizzly Bears", Zone::Battlefield);
    let shock = put(&mut game, active, "Shock", Zone::Hand);
    let protection = put(&mut game, defender, "Ranger's Guile", Zone::Hand);
    cast(&mut game, shock, Some(Target::Card(bear)));
    act(&mut game, Action::Pass);
    cast(&mut game, protection, Some(Target::Card(bear)));
    settle(&mut game);
    let protected = game.object_view(bear);
    assert_eq!(
        (protected.power, protected.toughness, protected.damage),
        (3, 3, 0)
    );
    assert!(protected.keywords.contains(Keywords::HEXPROOF));
}

#[test]
fn rise_again_returns_only_an_exact_own_creature_card() {
    for name in ["Rise Again", "Zombify"] {
        let player = Player::P0;
        let mut game = scenario(player);
        let own = put(&mut game, player, "Grizzly Bears", Zone::Graveyard);
        let land = put(&mut game, player, "Forest", Zone::Graveyard);
        let enemy = put(&mut game, player.other(), "Grizzly Bears", Zone::Graveyard);
        let spell = put(&mut game, player, name, Zone::Hand);
        let original = game.object_ref(own);
        act(&mut game, Action::AnnounceCast { card: spell });
        for wrong in [land, enemy] {
            reject(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(wrong),
                },
            );
        }
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(own),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        assert_eq!(game.object_view(own).zone, Zone::Battlefield);
        assert_ne!(game.object_ref(own), original);
    }
}

#[test]
fn selfless_savior_pays_itself_before_protecting_another_creature_and_equipment_moves() {
    let player = Player::P0;
    let mut game = scenario(player);
    let savior = put(&mut game, player, "Selfless Savior", Zone::Battlefield);
    let wearer = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let other = put(&mut game, player, "Grizzly Bears", Zone::Battlefield);
    let sword = put(&mut game, player, "Short Sword", Zone::Battlefield);
    activate(&mut game, sword, 0, Some(Target::Card(wearer)));
    settle(&mut game);
    assert_eq!(stats(&game, wearer), (3, 3));
    activate(&mut game, sword, 0, Some(Target::Card(other)));
    settle(&mut game);
    assert_eq!(stats(&game, wearer), (2, 2));
    assert_eq!(stats(&game, other), (3, 3));

    act(
        &mut game,
        Action::AnnounceActivate {
            card: savior,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    reject(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(savior),
        },
    );
    act(
        &mut game,
        Action::ChooseTarget {
            target: Target::Card(wearer),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(&mut game, Action::FinishTargets);
    }
    if matches!(game.state.pending, Pending::PayCosts { .. }) {
        pay(&mut game);
    }
    assert_eq!(game.object_view(savior).zone, Zone::Graveyard);
    settle(&mut game);
    assert!(
        game.object_view(wearer)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn silent_dart_taps_and_sacrifices_itself_to_deal_three_to_a_creature() {
    let player = Player::P0;
    let mut game = scenario(player);
    let dart = put(&mut game, player, "Silent Dart", Zone::Battlefield);
    let creature = put(&mut game, player.other(), "Hill Giant", Zone::Battlefield);
    game.state.players[player.index()].mana = [0, 0, 0, 0, 0, 4];
    activate(&mut game, dart, 0, Some(Target::Card(creature)));
    assert_eq!(game.state.players[player.index()].mana, [0; 6]);
    assert_eq!(game.object_view(dart).zone, Zone::Graveyard);
    settle(&mut game);
    assert_eq!(game.object_view(creature).zone, Zone::Graveyard);
}
