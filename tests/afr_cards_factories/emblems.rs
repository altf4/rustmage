use crate::support::*;
use rustmage_core::{cards::*, engine::*};

fn pass_pair(game: &mut Game) {
    act(game, Action::Pass);
    act(game, Action::Pass);
}

fn attack(game: &mut Game, ids: &[CardId]) {
    game.state.step = Step::Attackers;
    game.state.pending = Pending::Attackers;
    for &card in ids {
        act(game, Action::Attack { card });
    }
    act(game, Action::FinishAttackers);
    pass_pair(game);
    act(game, Action::FinishBlockers);
    pass_pair(game);
}

#[test]
fn combat_damage_emblem_groups_sources_and_rechecks_gross_life_loss_on_resolution() {
    for player in [Player::P0, Player::P1] {
        let opponent = player.other();
        let mut game = scenario(player);
        game.create_emblem(player, Card::from_catalogue_id(8690));
        let attackers = [
            put(&mut game, player, "Bear Cub", Zone::Battlefield),
            put(&mut game, player, "Grizzly Bears", Zone::Battlefield),
        ];
        attack(&mut game, &attackers);
        assert_eq!(game.state.stack.len(), 1);
        let trigger = game.state.stack.last().unwrap();
        assert_eq!(trigger.event_player, Some(opponent));
        assert_eq!(game.state.players[opponent.index()].life, 16);
        let mut gained = game.clone();
        gained.gain_life(opponent, 3);
        pass_pair(&mut gained);
        assert_eq!(gained.state.players[opponent.index()].life, 15);
        let mut enough = game.clone();
        enough.lose_life(opponent, 5);
        pass_pair(&mut enough);
        assert_eq!(enough.state.players[opponent.index()].life, 11);
        pass_pair(&mut game);
        assert_eq!(game.state.players[opponent.index()].life, 12);
    }
}

#[test]
fn end_of_first_combat_emblem_untaps_its_exact_target_and_schedules_only_one_extra_combat() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        game.create_emblem(player, Card::from_catalogue_id(8692));
        let target = put(&mut game, player, "Bear Cub", Zone::Battlefield);
        let enemy = put(
            &mut game,
            player.other(),
            "Grizzly Bears",
            Zone::Battlefield,
        );
        game.begin_step(Step::BeginCombat);
        game.state.objects[target as usize].tapped = true;
        game.begin_step(Step::EndCombat);
        game.give_priority();
        game.prepare_triggers();
        reject(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(enemy),
            },
        );
        act(
            &mut game,
            Action::ChooseTarget {
                target: Target::Card(target),
            },
        );
        if game.legal_actions().contains(&Action::FinishTargets) {
            act(&mut game, Action::FinishTargets);
        }
        let mut stale = game.clone();
        stale.move_object(target, Zone::Graveyard);
        stale.move_object(target, Zone::Battlefield);
        pass_pair(&mut stale);
        assert_eq!(stale.observe(player).additional_combats, 0);
        pass_pair(&mut game);
        assert!(!game.object_view(target).tapped);
        assert_eq!(game.observe(player).additional_combats, 1);
        pass_pair(&mut game);
        assert_eq!(game.state.step, Step::BeginCombat);
        game.begin_step(Step::EndCombat);
        game.give_priority();
        game.prepare_triggers();
        assert_eq!(game.state.pending, Pending::Priority);
        assert!(game.state.stack.is_empty());
    }
}
