use crate::support::*;
use rustmage_core::{cards::*, engine::*};

#[test]
fn offering_equipment_on_attack_creates_a_targeted_ability_from_the_attacker() {
    for (name, damage) in [("Spare Dagger", 1), ("Sunfire Torch", 2)] {
        let gear = Card::from_name(name).unwrap();
        for player in [Player::P0, Player::P1] {
            let mut g = scenario(player);
            let attacker = put(&mut g, player, "Healer's Hawk", Zone::Battlefield);
            let original = g.object_ref(attacker);
            let a = spawn(&mut g, player, gear, Zone::Battlefield);
            let b = spawn(&mut g, player, gear, Zone::Battlefield);
            for id in [a, b] {
                assert!(g.attach_equipment(g.object_ref(id), original));
            }
            g.state.step = Step::Attackers;
            g.state.pending = Pending::Attackers;
            act(&mut g, Action::Attack { card: attacker });
            act(&mut g, Action::FinishAttackers);
            while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
                choose(&mut g, |action| matches!(action, Action::PutTrigger { .. }));
            }
            assert_eq!(g.state.stack.len(), 2);
            let offered = g
                .state
                .stack
                .last()
                .unwrap()
                .attachment_trigger
                .as_ref()
                .unwrap()
                .grantor;
            let other = if offered.card == a { b } else { a };
            g.move_object(attacker, Zone::Graveyard);
            act(&mut g, Action::Pass);
            act(&mut g, Action::Pass);
            let unoffered = g.object_ref(other);
            reject(&mut g, Action::Sacrifice { object: unoffered });
            act(&mut g, Action::Sacrifice { object: offered });
            assert_eq!(g.state.players[player.other().index()].life, 20);
            assert_eq!(g.object_view(offered.card).zone, Zone::Graveyard);
            act(
                &mut g,
                Action::ChooseTarget {
                    target: Target::Player(player.other()),
                },
            );
            let reflexive = g.state.stack.last().unwrap();
            assert_eq!(reflexive.source.unwrap().object, original);
            assert_eq!(reflexive.targets.len(), 1);
            let sacrifice = reflexive
                .reflexive_subject
                .as_ref()
                .expect("sacrificed equipment");
            assert_eq!(sacrifice.object, offered, "{name}");
            assert_eq!(
                sacrifice.additional_objects,
                [g.object_ref(offered.card)],
                "{name}"
            );
            for _ in 0..2 {
                act(&mut g, Action::Pass);
            }
            assert_eq!(g.state.players[player.other().index()].life, 20 - damage);
            assert_eq!(g.state.players[player.index()].life, 20 + damage);
            for _ in 0..2 {
                act(&mut g, Action::Pass);
            }
            act(&mut g, Action::DeclineEffectPayment);
            assert!(g.on_battlefield(other));
            assert!(g.state.stack.is_empty());
        }
    }
}

#[test]
fn combat_choice_uses_the_equipped_creature_or_a_name_under_the_trigger_controllers_control() {
    let gear = Card::from_name("Hand of Vecna").unwrap();
    for player in [Player::P0, Player::P1] {
        let mut g = scenario(player);
        let equipment = spawn(&mut g, player, gear, Zone::Battlefield);
        let bearer = put(&mut g, player.other(), "Grizzly Bears", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(equipment), g.object_ref(bearer)));
        let other = put(&mut g, player, "Bear Cub", Zone::Battlefield);
        let mut named = Vec::new();
        for controller in [player, player.other()] {
            named.push(g.state.objects.len() as CardId);
            g.stage_copy_creation(
                controller,
                CopyRecipe {
                    overrides: Some(CopyOverrides {
                        name: Some("Vecna"),
                        ..CopyOverrides::NONE
                    }),
                    ..CopyRecipe::new(Card::GrizzlyBears)
                },
                1,
            );
            assert!(!g.advance_entries());
        }
        put(&mut g, player, "Forest", Zone::Hand);
        g.begin_step(Step::BeginCombat);
        g.give_priority();
        put(&mut g, player, "Island", Zone::Hand);
        for _ in 0..6 {
            if matches!(g.state.pending, Pending::EffectChoice { .. }) {
                break;
            }
            choose(&mut g, |a| {
                matches!(a, Action::PutTrigger { .. } | Action::Pass)
            });
        }
        assert!(matches!(g.state.pending, Pending::EffectChoice { .. }));
        for id in [other, named[1]] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseEffectObject { object });
        }
        for id in [bearer, named[0]] {
            let mut branch = g.clone();
            let object = branch.object_ref(id);
            act(&mut branch, Action::ChooseEffectObject { object });
            settle(&mut branch);
            assert_eq!(stats(&branch, id), (4, 4));
            branch.finish_cleanup();
            assert_eq!(stats(&branch, id), (2, 2));
        }
    }
}
