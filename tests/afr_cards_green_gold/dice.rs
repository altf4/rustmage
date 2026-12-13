use crate::interoperability::{apply_observed, continue_decision, finish_resolution};
use crate::support::{scenario, spawn};
use rustmage_core::rng::Rng;
use rustmage_core::{cards::*, engine::*};

// Fixed first d20 outcomes spanning both sides of the decision boundaries.
const ROLLS: [(u64, u16); 5] = [(29, 1), (9, 9), (34, 10), (4, 19), (17, 20)];

#[test]
fn a_replayed_roll_has_one_public_receipt_and_only_its_rollers_observer_responds() {
    let player = Player::P0;
    let observer = Card::from_catalogue_id(8640);
    let mut root = scenario(player);
    let own = spawn(&mut root, player, observer, Zone::Battlefield);
    let opposing = spawn(&mut root, player.other(), observer, Zone::Battlefield);
    let attacker = spawn(
        &mut root,
        player,
        Card::from_catalogue_id(8625),
        Zone::Battlefield,
    );
    root.state.step = Step::Attackers;
    root.state.pending = Pending::Attackers;
    for (seed, face) in ROLLS {
        let mut game = root.clone();
        game.state.rng = Rng(seed);
        for action in [Action::Attack { card: attacker }, Action::FinishAttackers] {
            let view = game.observe(player);
            let index = view.actions.iter().position(|a| *a == action).unwrap();
            apply_observed(&mut game, &view, index);
        }
        assert!(!game.object_view(attacker).tapped);
        let public = game.observe(player);
        assert!(public.last_dice_roll.is_none());
        assert_eq!(public.stack.last().unwrap().source().unwrap().id, attacker);
        let original = game.snapshot();
        let mut replay = game.clone();
        finish_resolution(&mut game);
        finish_resolution(&mut replay);
        assert_eq!(game.snapshot(), replay.snapshot());
        replay.restore(&original).unwrap();
        assert!(replay.observe(player.other()).last_dice_roll.is_none());
        let ours = game.observe(player);
        let theirs = game.observe(player.other());
        let event = ours.last_dice_roll.unwrap();
        assert_eq!(theirs.last_dice_roll.as_ref(), Some(&event));
        assert_eq!((event.sequence, event.player, event.sides), (1, player, 20));
        assert_eq!(event.kept, [face]);
        assert!(event.ignored.is_empty());
        assert_eq!(
            ours.players[player.index()].life,
            20 + match face {
                1..=9 => 1,
                10..=19 => 2,
                _ => 5,
            }
        );
        assert_eq!(
            ours.players[player.index()].cards_drawn_this_turn,
            u64::from(face >= 10)
        );
        assert_eq!(
            ours.players[player.other().index()].cards_drawn_this_turn,
            0
        );
        assert!(
            game.object_view(own)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::MENACE))
        );
        assert!(
            !game
                .object_view(opposing)
                .keywords
                .contains(Keywords::FLYING)
        );
        assert!(
            theirs
                .objects
                .iter()
                .all(|o| o.owner != player || o.zone != Zone::Hand)
        );
        game.finish_cleanup();
        assert!(!game.object_view(own).keywords.contains(Keywords::FLYING));
    }
}

#[test]
fn paid_graveyard_ability_and_its_die_result_move_only_the_activated_object() {
    let player = Player::P1;
    let physical = Card::from_catalogue_id(8612);
    let mut root = scenario(player);
    let one = spawn(&mut root, player, physical, Zone::Graveyard);
    let other = spawn(&mut root, player, physical, Zone::Graveyard);
    let wrong_zone = spawn(&mut root, player, physical, Zone::Battlefield);
    root.state.players[player.index()].mana = [0, 0, 0, 0, 1, 3];
    let is_activation = |action: &Action, id: CardId| matches!(action, Action::Activate { card, .. } | Action::AnnounceActivate { card, .. } if *card == id);
    let initial = root.observe(player);
    assert!(!initial.actions.iter().any(|a| is_activation(a, wrong_zone)));
    assert!(initial.actions.iter().any(|a| is_activation(a, other)));
    let selected = initial
        .actions
        .iter()
        .position(|a| is_activation(a, one))
        .unwrap();
    apply_observed(&mut root, &initial, selected);
    for _ in 0..8 {
        let view = root.observe(root.actor().unwrap());
        if !view.stack.is_empty() {
            break;
        }
        continue_decision(&mut root, &view);
    }
    let awaiting = root.observe(player);
    assert_eq!(
        awaiting.stack.last().unwrap().source().unwrap().object,
        root.object_ref(one)
    );
    assert_eq!(awaiting.players[player.index()].mana, [0; 6]);
    for (seed, face) in ROLLS {
        let mut branch = root.clone();
        branch.state.rng = Rng(seed);
        finish_resolution(&mut branch);
        let view = branch.observe(player.other());
        assert_eq!(view.last_dice_roll.unwrap().kept, [face]);
        assert!(
            view.objects
                .iter()
                .any(|o| o.id == other && o.zone == Zone::Graveyard)
        );
        match face {
            1..=9 => assert_eq!(branch.top_library_card(player), Some(one)),
            10..=19 => assert!(
                branch
                    .observe(player)
                    .objects
                    .iter()
                    .any(|o| o.id == one && o.zone == Zone::Hand)
            ),
            _ => assert!(
                view.objects
                    .iter()
                    .any(|o| o.id == one && o.zone == Zone::Battlefield && o.tapped)
            ),
        }
        assert_eq!(root.object_view(one).zone, Zone::Graveyard);
    }
}
