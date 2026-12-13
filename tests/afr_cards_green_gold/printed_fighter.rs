use crate::interoperability::{finish_resolution, take};
use crate::observed::{activate, attackers, pay, reach, reach_action, target};
use crate::support::{cast, put, reject, scenario, stats};
use rustmage_core::{cards::*, engine::*};

fn gain_level(game: &mut Game, class: CardId, slot: u16) {
    take(
        game,
        Action::AnnounceActivate {
            card: class,
            ability: slot,
            counter_payment: Counters::default(),
        },
    );
    pay(game);
    finish_resolution(game);
}

#[test]
fn fighter_class_finds_and_reveals_equipment_then_reduces_its_equip_payment() {
    let p = Player::P0;
    let mut game = scenario(p);
    let class = put(&mut game, p, "Fighter Class", Zone::Hand);
    let bear = put(&mut game, p, "Grizzly Bears", Zone::Battlefield);
    let mace = put(&mut game, p, "+2 Mace", Zone::Library);
    let other = put(&mut game, p, "Treasure Chest", Zone::Library);
    cast(&mut game, class, None);
    let find = Action::ChooseSearch { card: mace };
    reach_action(&mut game, find);
    assert!(game.observe(p.other()).search_choice.is_none());
    reject(&mut game, Action::ChooseSearch { card: other });
    let rng = game.state.rng;
    let mut decline = game.clone();
    take(&mut decline, Action::FinishSearch);
    finish_resolution(&mut decline);
    assert_eq!(decline.object_view(mace).zone, Zone::Library);
    assert_ne!(decline.state.rng, rng);

    take(&mut game, Action::ChooseSearch { card: mace });
    if game.legal_actions().contains(&Action::FinishSearch) {
        take(&mut game, Action::FinishSearch);
    }
    finish_resolution(&mut game);
    assert_ne!(game.state.rng, rng);
    let revealed = game.observe(p.other());
    assert!(
        revealed
            .objects
            .iter()
            .any(|o| o.id == mace && o.zone == Zone::Hand)
    );
    assert!(revealed.objects.iter().all(|o| o.id != other));
    cast(&mut game, mace, None);
    finish_resolution(&mut game);
    let mut first_level = game.clone();
    first_level.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    reject(&mut first_level, activate(mace));

    gain_level(&mut game, class, 0);
    game.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
    take(&mut game, activate(mace));
    take(&mut game, target(bear));
    assert_eq!(game.mana_payment_domain().unwrap().generic, 1);
    pay(&mut game);
    finish_resolution(&mut game);
    assert_eq!(game.observe(p).players[p.index()].mana, [0; 6]);
    assert_eq!(
        game.object_view(mace).attached_to,
        Some(game.object_ref(bear))
    );
    assert_eq!(stats(&game, bear), (4, 4));
}

#[test]
fn fighter_class_can_require_a_targeted_creature_to_block_each_attacker_if_able() {
    let p = Player::P1;
    let mut root = scenario(p);
    let class = put(&mut root, p, "Fighter Class", Zone::Battlefield);
    let ground = put(&mut root, p, "Grizzly Bears", Zone::Battlefield);
    let flyer = put(&mut root, p, "Spectral Sailor", Zone::Battlefield);
    let blocker = put(&mut root, p.other(), "Hill Giant", Zone::Battlefield);
    gain_level(&mut root, class, 0);
    let mut before = root.clone();
    attackers(&mut before, &[ground]);
    let before_choice = reach(&mut before, |v| {
        v.actions.contains(&target(blocker)) || v.actions.contains(&Action::FinishBlockers)
    });
    assert!(before_choice.actions.contains(&Action::FinishBlockers));

    gain_level(&mut root, class, 1);
    for attacker in [ground, flyer] {
        let mut trigger = root.clone();
        attackers(&mut trigger, &[attacker]);
        reach_action(&mut trigger, target(blocker));
        assert!(trigger.legal_actions().contains(&target(attacker)));
        reject(&mut trigger, target(class));
        for choose_blocker in [false, true] {
            let mut run = trigger.clone();
            if choose_blocker {
                take(&mut run, target(blocker));
            }
            if run.legal_actions().contains(&Action::FinishTargets) {
                take(&mut run, Action::FinishTargets);
            }
            let block = Action::Block { blocker, attacker };
            let choice = reach(&mut run, |v| {
                v.actions.contains(&block) || v.actions.contains(&Action::FinishBlockers)
            });
            assert_eq!(choice.actions.contains(&block), attacker == ground);
            if choose_blocker && attacker == ground {
                reject(&mut run, Action::FinishBlockers);
                take(&mut run, block);
            }
            take(&mut run, Action::FinishBlockers);
        }
    }
}

#[test]
fn two_fighter_class_attack_triggers_keep_their_respective_attackers() {
    let player = Player::P0;
    let mut root = scenario(player);
    let class = put(&mut root, player, "Fighter Class", Zone::Battlefield);
    let left = put(&mut root, player, "Grizzly Bears", Zone::Battlefield);
    let right = put(&mut root, player, "Bear Cub", Zone::Battlefield);
    let blocker = put(&mut root, player.other(), "Hill Giant", Zone::Battlefield);
    gain_level(&mut root, class, 0);
    gain_level(&mut root, class, 1);
    attackers(&mut root, &[left, right]);
    let waiting = root.observe(player).waiting_triggers;
    assert_eq!(waiting.len(), 2);
    for (chosen, other) in [(left, right), (right, left)] {
        let mut game = root.clone();
        let packet = waiting
            .iter()
            .find(|p| {
                p.event_object
                    .as_ref()
                    .is_some_and(|e| e.object == game.object_ref(chosen))
            })
            .unwrap();
        take(&mut game, Action::PutTrigger { id: packet.id });
        take(&mut game, target(blocker));
        let other_ref = game.object_ref(other);
        reach(&mut game, |view| {
            view.actions.contains(&Action::FinishTargets)
                && view
                    .announcing
                    .as_ref()
                    .and_then(|p| p.event_object.as_ref())
                    .is_some_and(|e| e.object == other_ref)
        });
        take(&mut game, Action::FinishTargets);
        let must_block = Action::Block {
            blocker,
            attacker: chosen,
        };
        reach_action(&mut game, must_block.clone());
        reject(
            &mut game,
            Action::Block {
                blocker,
                attacker: other,
            },
        );
        reject(&mut game, Action::FinishBlockers);
        take(&mut game, must_block);
        take(&mut game, Action::FinishBlockers);
        assert_eq!(game.observe(player).blocks, [(blocker, chosen)]);
    }
}
