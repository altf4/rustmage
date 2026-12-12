use super::*;

#[test]
fn a_cast_aura_retains_x_and_its_counter_trigger_can_reach_a_noncreature_host() {
    let aura = Card::from_name("Awakened Awareness").unwrap();
    for player in [Player::P0, Player::P1] {
        for (host_name, creature) in [("Hill Giant", true), ("Broadcast Rambler", false)] {
            let mut game = scenario(player);
            let host = put(&mut game, player.other(), host_name, Zone::Battlefield);
            let original = stats(&game, host);
            let source = spawn(&mut game, player, aura, Zone::Hand);
            act(&mut game, Action::AnnounceCast { card: source });
            act(&mut game, Action::ChooseX { value: 2 });
            act(
                &mut game,
                Action::ChooseTarget {
                    target: Target::Card(host),
                },
            );
            pay(&mut game);
            act(&mut game, Action::Pass);
            act(&mut game, Action::Pass);
            assert_eq!(game.state.stack.last().unwrap().x, Some(2));
            assert_eq!(game.is_creature(host), creature);
            assert!(
                game.object_view(host)
                    .has_subtype(if creature { "Giant" } else { "Vehicle" })
            );
            if creature {
                assert_eq!(stats(&game, host), (1, 1));
            } else {
                assert_eq!(stats(&game, host), original);
            }

            let mut departed = game.clone();
            departed.move_object(source, Zone::Graveyard);
            let mut blinked = departed.clone();
            blinked.move_object(host, Zone::Exile);
            blinked.move_object(host, Zone::Battlefield);
            settle(&mut blinked);
            assert_eq!(blinked.counter_count(host, CounterKind::PlusOne), 0);
            settle(&mut departed);
            assert_eq!(departed.counter_count(host, CounterKind::PlusOne), 2);

            settle(&mut game);
            assert_eq!(game.counter_count(host, CounterKind::PlusOne), 2);
            if !creature {
                game.change_object_form(
                    game.object_ref(host),
                    AnimationSpec {
                        artifact: true,
                        creature_types: AnimationCreatureTypes::Unchanged,
                        base: None,
                        keywords: Keywords::NONE,
                        duration: AnimationDuration::EndOfTurn,
                    },
                    rustmage_core::engine::characteristic_layers::AnimationTypeMode::AddCreature,
                );
            }
            assert_eq!(stats(&game, host), (3, 3));
            game.move_object(source, Zone::Graveyard);
            let (power, toughness) = Card::from_name(host_name)
                .unwrap()
                .vehicle_stats()
                .unwrap_or(original);
            assert_eq!(stats(&game, host), (power + 2, toughness + 2));
        }
    }
}
