//! Focused resolution-time and batched-recipient proofs for Amonkhet.

use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn choose_entrant_trigger_target(game: &mut Game, id: CardId) {
    let target = Action::ChooseTarget {
        target: Target::Card(id),
    };
    for _ in 0..6 {
        let actions = game.legal_actions();
        if actions.contains(&target) {
            act(game, target);
            if game.legal_actions().contains(&Action::FinishTargets) {
                act(game, Action::FinishTargets);
            }
            return;
        }
        if let Some(trigger) = actions
            .into_iter()
            .find(|action| matches!(action, Action::PutTrigger { .. }))
        {
            act(game, trigger);
        } else {
            act(game, Action::Pass);
        }
    }
    panic!("missing entry-trigger target in {:?}", game.state.pending);
}

#[test]
fn cartouche_offers_the_fight_only_if_the_exact_enchanted_creature_can_fight() {
    let player = Player::P0;
    let opponent = player.other();
    let mut game = scenario(player);
    let host = put(&mut game, player, "Llanowar Elves", Zone::Battlefield);
    let opponent_creature = put(&mut game, opponent, "Hill Giant", Zone::Battlefield);
    let cartouche = put(&mut game, player, "Cartouche of Strength", Zone::Hand);
    let shock = put(&mut game, opponent, "Shock", Zone::Hand);
    let disenchant = put(&mut game, opponent, "Disenchant", Zone::Hand);
    cast(&mut game, cartouche, Some(Target::Card(host)));
    choose_entrant_trigger_target(&mut game, opponent_creature);

    for destroy_host in [true, false] {
        let mut branch = game.clone();
        if branch.actor() != Some(opponent) {
            act(&mut branch, Action::Pass);
        }
        let (response, permanent) = if destroy_host {
            (shock, host)
        } else {
            (disenchant, cartouche)
        };
        cast(&mut branch, response, Some(Target::Card(permanent)));
        pass_pair(&mut branch);
        assert_eq!(branch.object_view(permanent).zone, Zone::Graveyard);
        assert!(branch.on_battlefield(opponent_creature));
        pass_pair(&mut branch);

        if destroy_host {
            assert_eq!(branch.state.pending, Pending::Priority);
            assert!(branch.state.stack.is_empty());
            assert_eq!(branch.object_view(opponent_creature).damage, 0);
        } else {
            act(&mut branch, Action::ChooseOptional { accept: true });
            settle(&mut branch);
            assert_eq!(branch.object_view(opponent_creature).damage, 1);
            assert_eq!(branch.object_view(host).zone, Zone::Graveyard);
        }
    }
}
