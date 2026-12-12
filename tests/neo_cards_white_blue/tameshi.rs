use super::*;

#[test]
fn funded_x_starts_at_the_cheapest_own_target_and_requires_returning_a_land() {
    for player in [Player::P0, Player::P1] {
        let mut game = scenario(player);
        let source = put(
            &mut game,
            player,
            "Tameshi, Reality Architect",
            Zone::Battlefield,
        );
        let begin = Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::default(),
        };
        let target = |card| Action::ChooseTarget {
            target: Target::Card(card),
        };
        let enemy = put(
            &mut game,
            player.other(),
            "Swiftfoot Boots",
            Zone::Graveyard,
        );
        let wrong = put(&mut game, player, "Hill Giant", Zone::Graveyard);
        let land = put(&mut game, player, "Plains", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
        game.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
        reject(&mut game, begin.clone());
        let boots = put(&mut game, player, "Swiftfoot Boots", Zone::Graveyard);
        let mut missing_cost = game.clone();
        missing_cost.move_object(land, Zone::Hand);
        reject(&mut missing_cost, begin.clone());
        let mut short = game.clone();
        short.state.players[player.index()].mana[5] = 1;
        reject(&mut short, begin.clone());
        let mut more = game.clone();
        more.state.players[player.index()].mana[5] = 4;
        act(&mut more, begin.clone());
        assert_eq!(
            more.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 2,
                maximum: 4
            }]
        );
        act(&mut more, Action::ChooseX { value: 4 });
        assert!(more.legal_actions().contains(&target(boots)));

        act(&mut game, begin);
        assert_eq!(
            game.x_choice().unwrap().intervals,
            [XInterval {
                minimum: 2,
                maximum: 2
            }]
        );
        for x in [0, 1, 3] {
            reject(&mut game, Action::ChooseX { value: x });
        }
        let saved = game.snapshot();
        let select = Action::ChooseX { value: 2 };
        let index = game
            .legal_actions()
            .iter()
            .position(|action| *action == select)
            .unwrap();
        let mut indexed = game.clone();
        indexed
            .apply_index(player, indexed.revision(), index)
            .unwrap();
        act(&mut game, select);
        assert_eq!(game.snapshot(), indexed.snapshot());
        reject(&mut game, target(enemy));
        reject(&mut game, target(wrong));
        act(&mut game, target(boots));
        for _ in 0..10 {
            if game.state.announcing.is_none() {
                break;
            }
            let actions = game.legal_actions();
            if actions.contains(&Action::FinishTargets) {
                act(&mut game, Action::FinishTargets);
            } else if actions.contains(&Action::BeginOrderedCosts) {
                act(&mut game, Action::BeginOrderedCosts);
            } else if let Some(action) = actions
                .iter()
                .find(|a| matches!(a, Action::ChooseCastCost { .. }))
            {
                act(&mut game, action.clone());
            } else if matches!(game.state.pending, Pending::AdditionalCost { .. }) {
                let object = game.object_ref(land);
                act(&mut game, Action::ChooseAdditionalCost { object });
            } else {
                pay(&mut game);
            }
        }
        assert!(game.state.stack.iter().any(|item| matches!(
            item.kind,
            StackKind::ActivatedAbility { ability: 0 }
        ) && item.x == Some(2)));
        assert_eq!(game.object_view(land).zone, Zone::Hand);
        assert_eq!(game.state.players[player.index()].mana, [0; 6]);
        let mut stale = game.clone();
        stale.move_object(boots, Zone::Exile);
        stale.move_object(boots, Zone::Graveyard);
        settle(&mut stale);
        assert_eq!(stale.object_view(boots).zone, Zone::Graveyard);
        settle(&mut game);
        assert!(game.on_battlefield(boots));
        game.restore(&saved).unwrap();
        assert_eq!(game.object_view(land).zone, Zone::Battlefield);
        assert_eq!(game.object_view(boots).zone, Zone::Graveyard);
    }
}

#[test]
fn grouped_hand_returns_use_predeparture_types_and_once_per_incarnation() {
    let p = Player::P1;
    let mut game = scenario(p);
    let source = spawn(
        &mut game,
        p,
        Card::from_name("Tameshi, Reality Architect").unwrap(),
        Zone::Battlefield,
    );
    let creature = put(&mut game, p.other(), "Gingerbrute", Zone::Battlefield);
    let first = put(&mut game, p.other(), "Island", Zone::Battlefield);
    let second = put(&mut game, p, "Forest", Zone::Battlefield);
    game.move_object(creature, Zone::Hand);
    let wrong_origin = put(&mut game, p, "Mountain", Zone::Graveyard);
    game.move_object(wrong_origin, Zone::Hand);
    assert!(game.state.pending_triggers.is_empty());

    let mut simultaneous = game.clone();
    let events = simultaneous.move_objects_raw(&[source, first, second], Zone::Hand);
    simultaneous.finish_zone_events(&events, &[]);
    assert_eq!(simultaneous.state.pending_triggers.len(), 1);
    assert_eq!(simultaneous.state.pending_triggers[0].controller, p);
    assert_eq!(simultaneous.object_view(source).zone, Zone::Hand);
    assert!(game.on_battlefield(source));

    game.move_object(first, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(second, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 1);
    game.move_object(source, Zone::Hand);
    game.move_object(source, Zone::Battlefield);
    let last = put(&mut game, p.other(), "Mountain", Zone::Battlefield);
    game.move_object(last, Zone::Hand);
    assert_eq!(game.state.pending_triggers.len(), 2);
}
