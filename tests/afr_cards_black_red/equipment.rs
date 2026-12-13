use crate::{replay_observed_choice, support::*, tokens};
use rustmage_core::{
    cards::{Card, Counters, Keywords},
    engine::*,
    rng::Rng,
};

const VETERAN: Card = Card::from_catalogue_id(8550);
const TALISMAN: Card = Card::from_catalogue_id(8538);
const TOOLS: Card = Card::from_catalogue_id(8543);
const VORPAL_SWORD: Card = Card::from_catalogue_id(8544);
const BOOTS: Card = Card::from_catalogue_id(8553);
const RAPIER: Card = Card::from_catalogue_id(8560);
const MORNINGSTAR: Card = Card::from_catalogue_id(8565);
const PRISONERS: Card = Card::from_catalogue_id(8589);

#[test]
fn vorpal_sword_grants_the_game_loss_only_after_the_eight_mana_ability_resolves() {
    use crate::{combat::declare, pass_pair};
    for player in [Player::P0, Player::P1] {
        let mut root = scenario(player);
        let sword = spawn(&mut root, player, VORPAL_SWORD, Zone::Battlefield);
        let bearer = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
        let answer = put(&mut root, player, "Disenchant", Zone::Hand);
        root.state.players[player.index()].mana = [0, 0, 2, 0, 0, 0];
        equip(&mut root, sword, bearer);
        let ability = Action::AnnounceActivate {
            card: sword,
            ability: 0,
            counter_payment: Counters::default(),
        };
        root.state.players[player.index()].mana = [0, 0, 2, 0, 0, 6];
        reject(&mut root, ability.clone());
        root.state.players[player.index()].mana = [0, 0, 3, 0, 0, 5];
        for granted in [false, true] {
            let mut game = root.clone();
            if granted {
                act(&mut game, ability.clone());
                pay(&mut game);
                settle(&mut game);
                assert_eq!(game.state.players[player.index()].mana, [0; 6]);
            }
            declare(&mut game, &[bearer]);
            pass_pair(&mut game);
            act(&mut game, Action::FinishBlockers);
            pass_pair(&mut game);
            let view = game.observe(player);
            assert_eq!(view.players[player.other().index()].life, 16);
            assert_eq!(view.stack.len(), usize::from(granted));
            assert!(game.outcome().is_none());
            if granted {
                let packet = &view.stack[0];
                assert_eq!(packet.source().unwrap().object, game.object_ref(sword));
                assert_eq!(packet.damage_event.unwrap().player, player.other());
                game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 1];
                cast(&mut game, answer, Some(Target::Card(sword)));
                pass_pair(&mut game);
                assert_eq!(game.object_view(sword).zone, Zone::Graveyard);
                act(&mut game, Action::Pass);
                replay_observed_choice(&mut game, Action::Pass);
                assert_eq!(game.outcome(), Some(Outcome::Winner(player)));
            }
        }
    }
}

fn equip(game: &mut Game, source: CardId, recipient: CardId) {
    choose(
        game,
        |a| matches!(a, Action::AnnounceActivate { card, .. } if *card == source),
    );
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(recipient),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay(game);
    settle(game);
}

#[test]
fn equipment_grants_follow_the_attached_recipient_and_end_after_targeted_destruction() {
    let player = Player::P0;
    for (equipment, power, keyword) in [
        (BOOTS, 3, Keywords::HASTE),
        (RAPIER, 4, Keywords::NONE),
        (MORNINGSTAR, 3, Keywords::TRAMPLE),
        (TOOLS, 2, Keywords::NONE),
        (TALISMAN, 2, Keywords::NONE),
        (VORPAL_SWORD, 4, Keywords::DEATHTOUCH),
    ] {
        let mut game = scenario(player);
        let recipient = spawn(&mut game, player, VETERAN, Zone::Battlefield);
        let source = spawn(&mut game, player, equipment, Zone::Battlefield);
        let answer = spawn(&mut game, player.other(), PRISONERS, Zone::Hand);
        game.state.players[player.index()].mana = [0, 0, 2, 1, 0, 4];
        assert!(
            !game
                .observe(player)
                .objects
                .iter()
                .find(|o| o.id == recipient)
                .unwrap()
                .keywords
                .contains(Keywords::MENACE)
        );
        equip(&mut game, source, recipient);
        let view = game.observe(player.other());
        let bearer = view.objects.iter().find(|o| o.id == recipient).unwrap();
        let attached = view.objects.iter().find(|o| o.id == source).unwrap();
        assert_eq!(attached.attached_to, Some(bearer.reference));
        assert_eq!(bearer.power, power);
        assert!(bearer.keywords.contains(Keywords::MENACE));
        if keyword != Keywords::NONE {
            assert!(bearer.keywords.contains(keyword));
        }
        act(&mut game, Action::Pass);
        act(&mut game, Action::AnnounceCast { card: answer });
        replay_observed_choice(&mut game, Action::ChooseMode { mode: 0 });
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(source),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        pay(&mut game);
        settle(&mut game);
        let removed = game.observe(player);
        let bearer = removed.objects.iter().find(|o| o.id == recipient).unwrap();
        assert_eq!(
            removed
                .objects
                .iter()
                .find(|o| o.id == source)
                .unwrap()
                .zone,
            Zone::Graveyard
        );
        assert_eq!(bearer.power, 2);
        assert!(!bearer.keywords.contains(Keywords::MENACE));
        if keyword != Keywords::NONE {
            assert!(!bearer.keywords.contains(keyword));
        }
    }
}

#[test]
fn a_goblin_lord_modifies_the_created_goblin_independently_of_whether_equipment_attaches() {
    const BANDIT_LORD: Card = Card::from_catalogue_id(8567);
    const GOBLIN: Card = Card::from_catalogue_id(5324);
    for (seed, attach) in [(7, false), (17, true)] {
        let player = Player::P1;
        let mut game = scenario(player);
        let lord = spawn(&mut game, player, BANDIT_LORD, Zone::Battlefield);
        let equipment = spawn(&mut game, player, MORNINGSTAR, Zone::Hand);
        cast(&mut game, equipment, None);
        act(&mut game, Action::Pass);
        act(&mut game, Action::Pass);
        game.state.rng = Rng(seed);
        act(&mut game, Action::Pass);
        replay_observed_choice(&mut game, Action::Pass);
        settle(&mut game);
        let view = game.observe(player.other());
        let goblins = tokens(&view, player, GOBLIN);
        assert_eq!(goblins.len(), 1);
        let goblin = goblins[0];
        let source = view.objects.iter().find(|o| o.id == equipment).unwrap();
        assert_eq!(source.attached_to, attach.then_some(goblin.reference));
        assert_eq!(
            (goblin.power, goblin.toughness),
            (if attach { 3 } else { 2 }, 2)
        );
        assert_eq!(goblin.keywords.contains(Keywords::TRAMPLE), attach);
        assert_eq!(view.objects.iter().find(|o| o.id == lord).unwrap().power, 2);
    }
}

#[test]
fn attacking_alone_drains_the_defender_for_the_equipment_controller() {
    use crate::{combat::declare, order_triggers};
    for attacking in [Player::P0, Player::P1] {
        let defending = attacking.other();
        let mut root = scenario(attacking);
        let bearer = spawn(&mut root, attacking, VETERAN, Zone::Battlefield);
        let ally = put(&mut root, attacking, "Grizzly Bears", Zone::Battlefield);
        let equipment = spawn(&mut root, attacking, TALISMAN, Zone::Battlefield);
        equip(&mut root, equipment, bearer);
        for controller in [attacking, defending] {
            for alone in [false, true] {
                let mut game = root.clone();
                if controller != attacking {
                    game.record_control(game.object_ref(equipment), controller, None);
                }
                assert_eq!(game.object_view(equipment).controller, controller);
                let attackers = [bearer, ally];
                declare(&mut game, &attackers[..if alone { 1 } else { 2 }]);
                order_triggers(&mut game);
                settle(&mut game);
                for viewer in [attacking, defending] {
                    let view = game.observe(viewer);
                    let stats = &view.players;
                    let object = view.objects.iter().find(|o| o.id == bearer).unwrap();
                    assert!(object.keywords.contains(Keywords::DEATHTOUCH));
                    assert_eq!(
                        stats[defending.index()].life_lost_this_turn,
                        if alone { 2 } else { 0 }
                    );
                    assert_eq!(
                        stats[controller.index()].life_gained_this_turn,
                        if alone { 2 } else { 0 }
                    );
                    assert_eq!(stats[controller.other().index()].life_gained_this_turn, 0);
                }
            }
        }
    }
}
