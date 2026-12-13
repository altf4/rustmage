use crate::interoperability::{PHYSICAL_IDS, apply_observed, continue_decision, finish_resolution};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

fn activate(action: &Action, object: CardId, slot: u16) -> bool {
    matches!(action, Action::Activate { card, ability, .. } | Action::AnnounceActivate { card, ability, .. }
        if *card == object && *ability == slot)
}

fn level(game: &Game, viewer: Player, card: CardId) -> u8 {
    game.observe(viewer)
        .objects
        .iter()
        .find(|o| o.id == card)
        .unwrap()
        .class_level
        .unwrap()
}

#[test]
fn every_class_levels_only_its_paid_incarnation_at_sorcery_timing() {
    let classes: Vec<_> = PHYSICAL_IDS
        .map(Card::from_catalogue_id)
        .filter(|physical| physical.has_subtype("Class"))
        .collect();
    assert_eq!(classes.len(), 7);
    for (index, physical) in classes.into_iter().enumerate() {
        let player = [Player::P0, Player::P1][index % 2];
        let mut game = scenario(player);
        let card = spawn(&mut game, player, physical, Zone::Battlefield);
        let other_copy = spawn(&mut game, player, physical, Zone::Battlefield);
        let source = game.object_ref(card);
        let land = put(&mut game, player, "Forest", Zone::Battlefield);
        game.state.objects[land as usize].tapped = true;
        for starting_level in [1, 2] {
            let (slot, ability) = physical
                .activations()
                .iter()
                .enumerate()
                .find(|(_, ability)| {
                    ability.guard == ActivationGuard::ClassLevelExactly(starting_level)
                })
                .unwrap_or_else(|| {
                    panic!("{physical:?} has no level ability for {starting_level}")
                });
            let slot = u16::try_from(slot).unwrap();
            game.state.players[player.index()].mana = [0; 6];
            assert!(
                !game
                    .observe(player)
                    .actions
                    .iter()
                    .any(|a| activate(a, card, slot))
            );
            let mut budget = ability.cost.colored;
            budget[5] += ability.cost.generic;
            game.state.players[player.index()].mana = budget;
            let mut at_upkeep = game.clone();
            at_upkeep.state.step = Step::Upkeep;
            assert!(
                !at_upkeep
                    .observe(player)
                    .actions
                    .iter()
                    .any(|a| activate(a, card, slot))
            );

            let view = game.observe(player);
            let choice = view
                .actions
                .iter()
                .position(|a| activate(a, card, slot))
                .unwrap();
            apply_observed(&mut game, &view, choice);
            for _ in 0..8 {
                let view = game.observe(game.actor().unwrap());
                if view.stack.iter().any(|packet| {
                    packet.kind == (StackKind::ActivatedAbility { ability: slot })
                        && packet.source().is_some_and(|s| s.object == source)
                }) {
                    break;
                }
                continue_decision(&mut game, &view);
            }
            let pending = game.observe(player);
            let packet = pending.stack.last().unwrap();
            assert_eq!(packet.kind, StackKind::ActivatedAbility { ability: slot });
            assert_eq!(packet.source().unwrap().object, source);
            assert_eq!(pending.players[player.index()].mana, [0; 6]);
            assert_eq!(level(&game, player.other(), card), starting_level);
            assert!(!pending.actions.iter().any(|a| activate(a, card, slot)));

            let mut blink = game.clone();
            let spell = put(&mut blink, player, "Scrollshift", Zone::Hand);
            blink.state.players[player.index()].mana = [1, 0, 0, 0, 0, 2];
            cast(&mut blink, spell, Some(Target::Card(card)));
            finish_resolution(&mut blink);
            assert_ne!(blink.object_ref(card), source);
            assert_eq!(level(&blink, player, card), 1);
            assert_eq!(level(&blink, player, other_copy), 1);

            finish_resolution(&mut game);
            for viewer in [player, player.other()] {
                assert_eq!(level(&game, viewer, card), starting_level + 1);
                assert_eq!(level(&game, viewer, other_copy), 1);
            }
        }
        game.state.players[player.index()].mana = [5; 6];
        assert!(!game.observe(player).actions.iter().any(|action| {
            physical
                .activations()
                .iter()
                .enumerate()
                .any(|(slot, ability)| {
                    matches!(ability.guard, ActivationGuard::ClassLevelExactly(_))
                        && activate(action, card, u16::try_from(slot).unwrap())
                })
        }));
    }
}
