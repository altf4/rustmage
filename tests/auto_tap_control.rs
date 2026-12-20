//! Payment bounds and real interaction after spending or reserving a land.
use crate::support::*;
use rustmage::{AutoTapOptions, AutoTapStatus};
use rustmage_core::engine::*;

fn pay_with_exact_budget(game: &mut Game, steps: usize) {
    let actor = game.actor().unwrap();
    let view = game.observe(actor);
    let id = view.attempt.unwrap().attempt_id;
    let start = view.revision;
    let options = AutoTapOptions::default();
    let before = game.snapshot();
    let plan = game.plan_mana_payment(actor, start, id, &options).unwrap();
    assert_eq!(plan.status, AutoTapStatus::Completed);
    assert_eq!(plan.actions.len(), steps);
    for limit in [0, 1, steps - 1] {
        assert_eq!(
            game.auto_pay_mana_with_limit(actor, start, id, &options, limit),
            Err(Error::StepLimitExceeded)
        );
        assert_eq!(game.revision(), start);
        assert_eq!(game.snapshot(), before);
        assert_eq!(
            serde_json::to_value(game.observe(actor)).unwrap(),
            serde_json::to_value(&view).unwrap()
        );
    }
    let mut manual = game.clone();
    for action in &plan.actions {
        act(&mut manual, action.clone());
    }
    let result = game
        .auto_pay_mana_with_limit(actor, start, id, &options, steps)
        .unwrap();
    assert_eq!(result, plan);
    assert_eq!(game.snapshot(), manual.snapshot());
    assert_eq!(game.revision(), start + steps as u64);
    assert_eq!(
        game.auto_pay_mana_with_limit(actor, start, id, &options, steps),
        Err(Error::StaleRevision)
    );
    assert_eq!(game.snapshot(), manual.snapshot());
}

#[test]
fn gigantosaurus_needs_five_taps_and_one_payment_or_commits_nothing() {
    let p = Player::P0;
    let mut game = scenario(p);
    game.state.players[p.index()].mana = [0; 6];
    let forests = [(); 5].map(|()| put(&mut game, p, "Forest", Zone::Battlefield));
    let card = put(&mut game, p, "Gigantosaurus", Zone::Hand);
    act(&mut game, Action::AnnounceCast { card });
    pay_with_exact_budget(&mut game, 6);
    assert!(forests.into_iter().all(|id| game.object_view(id).tapped));
    assert_eq!(game.object_view(card).zone, Zone::Stack);
    settle(&mut game);
    assert_eq!(stats(&game, card), (10, 10));
}

fn targeted_cast(game: &mut Game, card: CardId, target: CardId) {
    act(game, Action::AnnounceCast { card });
    act(
        game,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    if game.legal_actions().contains(&Action::FinishTargets) {
        act(game, Action::FinishTargets);
    }
    pay_with_exact_budget(game, 2);
}

#[test]
fn holding_the_plains_lets_shardmages_rescue_answer_stab() {
    let p = Player::P0;
    let mut root = scenario(p);
    for seat in &mut root.state.players {
        seat.mana = [0; 6];
    }
    let first = put(&mut root, p, "Savannah Lions", Zone::Battlefield);
    let second = put(&mut root, p, "Savannah Lions", Zone::Hand);
    let rescue = put(&mut root, p, "Shardmage's Rescue", Zone::Hand);
    let plains = put(&mut root, p, "Plains", Zone::Battlefield);
    let stab = put(&mut root, p.other(), "Stab", Zone::Hand);
    put(&mut root, p.other(), "Swamp", Zone::Battlefield);
    for hold in [true, false] {
        let mut game = root.clone();
        if !hold {
            act(&mut game, Action::AnnounceCast { card: second });
            pay_with_exact_budget(&mut game, 2);
            settle(&mut game);
        }
        assert_eq!(game.object_view(plains).tapped, !hold);
        act(&mut game, Action::Pass);
        targeted_cast(&mut game, stab, first);
        act(&mut game, Action::Pass);
        if hold {
            targeted_cast(&mut game, rescue, first);
        } else {
            reject(&mut game, Action::AnnounceCast { card: rescue });
        }
        settle(&mut game);
        assert_eq!(game.object_view(stab).zone, Zone::Graveyard);
        assert_eq!(game.on_battlefield(first), hold);
        assert_eq!(game.on_battlefield(second), !hold);
        assert_eq!(game.on_battlefield(rescue), hold);
    }
}
