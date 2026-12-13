use crate::interoperability::{apply_observed, continue_decision, finish_resolution};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

#[test]
fn queued_entries_preserve_the_original_controller_and_exact_factory_after_source_removal() {
    let player = Player::P1;
    for (id, life, draws, token) in [
        (8602, 0, 0, Some(5412)),
        (8607, 3, 0, None),
        (8618, 0, 1, None),
        (8619, 0, 0, Some(5302)),
        (8639, 0, 0, Some(8688)),
        (8644, 0, 0, Some(5302)),
        (8646, 0, 0, Some(8687)),
    ] {
        let physical = Card::from_catalogue_id(id);
        let mut root = scenario(player);
        let card = spawn(&mut root, player, physical, Zone::Hand);
        cast(&mut root, card, None);
        for _ in 0..12 {
            let view = root.observe(root.actor().unwrap());
            if view.stack.iter().any(|item| {
                matches!(item.kind, StackKind::TriggeredAbility { .. })
                    && item
                        .source()
                        .is_some_and(|s| s.object == root.object_ref(card))
            }) {
                break;
            }
            continue_decision(&mut root, &view);
        }
        let entry = root.object_ref(card);
        let view = root.observe(player.other());
        let queued = view.stack.last().unwrap();
        assert!(matches!(queued.kind, StackKind::TriggeredAbility { .. }));
        assert_eq!(queued.source_identity(), Some((entry, physical)));
        assert_eq!(queued.controller, player);
        for remove_source in [false, true] {
            let mut g = root.clone();
            if remove_source {
                if g.actor() != Some(player.other()) {
                    let view = g.observe(player);
                    let at = view
                        .actions
                        .iter()
                        .position(|a| *a == Action::Pass)
                        .unwrap();
                    apply_observed(&mut g, &view, at);
                }
                let response = put(&mut g, player.other(), "Unsummon", Zone::Hand);
                cast(&mut g, response, Some(Target::Card(card)));
            }
            finish_resolution(&mut g);
            for viewer in [player, player.other()] {
                let after = g.observe(viewer);
                assert_eq!(
                    after.players[player.index()].life,
                    20 + life,
                    "{physical:?}"
                );
                assert_eq!(
                    after.players[player.index()].cards_drawn_this_turn,
                    draws,
                    "{physical:?}"
                );
                assert_eq!(after.players[player.other().index()].life, 20);
                let tokens: Vec<_> = after
                    .objects
                    .iter()
                    .filter(|o| o.zone == Zone::Battlefield && o.is_token())
                    .map(|o| (o.card, o.controller, o.owner))
                    .collect();
                let expected: Vec<_> = token
                    .into_iter()
                    .map(|id| (Card::from_catalogue_id(id), player, player))
                    .collect();
                assert_eq!(tokens, expected, "{physical:?}");
                if viewer == player.other() && draws > 0 {
                    assert!(after.objects.iter().all(|o| o.owner != player
                        || o.zone != Zone::Hand
                        || after.known_hand.contains(&o.reference)));
                }
            }
            assert_eq!(
                g.object_view(card).zone,
                if remove_source {
                    Zone::Hand
                } else {
                    Zone::Battlefield
                }
            );
            assert_eq!(root.object_ref(card), entry);
        }
    }
}

#[test]
fn separate_life_gain_events_reach_only_their_controllers_private_choices_and_permanents() {
    let roper = Card::from_catalogue_id(8614);
    let watcher = Card::from_catalogue_id(8655);
    let class = Card::from_catalogue_id(8600);
    for active in [Player::P0, Player::P1] {
        let mut root = scenario(active);
        let objects = [Player::P0, Player::P1].map(|owner| {
            spawn(&mut root, owner, class, Zone::Battlefield);
            let tapped = spawn(&mut root, owner, roper, Zone::Battlefield);
            root.state.objects[tapped as usize].tapped = true;
            (tapped, spawn(&mut root, owner, watcher, Zone::Battlefield))
        });
        for amount in [1, 3] {
            let mut game = root.clone();
            if amount == 1 {
                let land = put(&mut game, active, "Forest", Zone::Hand);
                let view = game.observe(active);
                let index = view
                    .actions
                    .iter()
                    .position(|a| *a == Action::PlayLand { card: land })
                    .unwrap();
                apply_observed(&mut game, &view, index);
            } else {
                let entrant = spawn(&mut game, active, Card::from_catalogue_id(8607), Zone::Hand);
                cast(&mut game, entrant, None);
            }
            let mut saw_private = false;
            for _ in 0..40 {
                let actor = game.actor().unwrap();
                let view = game.observe(actor);
                if view.library_choice.is_some() {
                    assert_eq!(actor, active);
                    assert!(game.observe(actor.other()).library_choice.is_none());
                    saw_private = true;
                }
                if view.decision == "priority" && view.stack.is_empty() && view.resolving.is_none()
                {
                    break;
                }
                continue_decision(&mut game, &view);
            }
            assert!(saw_private);
            let view = game.observe(active.other());
            for owner in [Player::P0, Player::P1] {
                let gained = owner == active;
                let (tapped, watcher) = objects[owner.index()];
                assert_eq!(
                    view.players[owner.index()].life,
                    20 + if gained { amount } else { 0 }
                );
                assert_eq!(
                    view.players[owner.index()].life_gain_events_this_turn,
                    u64::from(gained)
                );
                let roper = view.objects.iter().find(|o| o.id == tapped).unwrap();
                assert_eq!(roper.tapped, !gained);
                let permanent = view.objects.iter().find(|o| o.id == watcher).unwrap();
                assert_eq!(
                    permanent.counters.get(CounterKind::PlusOne),
                    u64::from(gained)
                );
            }
        }
    }
}
