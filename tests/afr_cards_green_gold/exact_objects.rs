use crate::interoperability::{apply_observed, continue_decision, finish_resolution};
use crate::support::{cast, put, scenario, spawn};
use rustmage_core::{cards::*, engine::*};

fn take(game: &mut Game, action: Action) {
    let view = game.observe(game.actor().unwrap());
    let at = view
        .actions
        .iter()
        .position(|a| *a == action)
        .unwrap_or_else(|| panic!("missing {action:?} during {}", view.decision));
    apply_observed(game, &view, at);
}

#[test]
fn library_search_hides_rejected_names_and_reveals_only_successful_hand_moves() {
    let dragon = Card::from_catalogue_id(8654);
    let player = Player::P1;
    let mut g = scenario(player);
    let spell = spawn(&mut g, player, dragon, Zone::Hand);
    let same_name = spawn(&mut g, player, dragon, Zone::Library);
    let first = put(&mut g, player, "Dragon Whelp", Zone::Library);
    let second = put(&mut g, player, "Dragon Whelp", Zone::Library);
    let changeling = put(&mut g, player, "Three Tree Mascot", Zone::Library);
    let wrong_type = put(&mut g, player, "Grizzly Bears", Zone::Library);
    cast(&mut g, spell, None);
    for _ in 0..12 {
        let view = g.observe(g.actor().unwrap());
        if view.search_choice.is_some() {
            break;
        }
        continue_decision(&mut g, &view);
    }
    let choice = g.observe(player);
    assert!(choice.search_choice.is_some());
    let others = g.observe(player.other());
    assert!(others.search_choice.is_none() && others.actions.is_empty());
    for card in [same_name, wrong_type] {
        let action = Action::ChooseSearch { card };
        assert!(!choice.actions.contains(&action));
        let saved = g.snapshot();
        assert_eq!(g.apply(player, action), Err(Error::IllegalAction));
        assert_eq!(g.snapshot(), saved);
    }
    let root = g.snapshot();
    for select in [false, true] {
        let mut branch = g.clone();
        if select {
            take(&mut branch, Action::ChooseSearch { card: first });
            assert!(
                !branch
                    .observe(player)
                    .actions
                    .contains(&Action::ChooseSearch { card: second })
            );
            take(&mut branch, Action::ChooseSearch { card: changeling });
        }
        take(&mut branch, Action::FinishSearch);
        finish_resolution(&mut branch);
        for viewer in [player, player.other()] {
            let view = branch.observe(viewer);
            for id in [same_name, first, second, changeling, wrong_type] {
                let found = select && [first, changeling].contains(&id);
                assert_eq!(
                    view.objects
                        .iter()
                        .any(|o| o.id == id && o.zone == Zone::Hand),
                    found
                );
                if !found {
                    assert!(view.objects.iter().all(|o| o.id != id));
                }
            }
        }
        assert_eq!(g.snapshot(), root);

        let blink = put(&mut branch, player, "Scrollshift", Zone::Hand);
        cast(&mut branch, blink, Some(Target::Card(spell)));
        for _ in 0..16 {
            let view = branch.observe(branch.actor().unwrap());
            assert!(
                view.search_choice.is_none(),
                "uncast entry offered a new search"
            );
            if view.decision == "priority" && view.stack.is_empty() && view.resolving.is_none() {
                break;
            }
            continue_decision(&mut branch, &view);
        }
        assert_ne!(g.object_ref(spell), branch.object_ref(spell));
        assert_eq!(branch.object_view(spell).zone, Zone::Battlefield);
    }
}

#[test]
fn spell_copy_keeps_x_and_separate_entry_objects_without_charging_for_another_cast() {
    let copier = Card::from_catalogue_id(8657);
    let creature = Card::from_catalogue_id(8616);
    let player = Player::P0;
    for (owner, zone, copied) in [
        (player, Zone::Battlefield, false),
        (player, Zone::Graveyard, false),
        (player.other(), Zone::Graveyard, true),
        (player, Zone::Hand, true),
    ] {
        let mut g = scenario(player);
        spawn(&mut g, player, copier, Zone::Battlefield);
        put(&mut g, owner, "Scavenging Ooze", zone);
        let spell = spawn(&mut g, player, creature, Zone::Hand);
        g.state.players[player.index()].mana = [0, 0, 0, 0, 1, 3];
        take(&mut g, Action::AnnounceCast { card: spell });
        take(&mut g, Action::ChooseX { value: 3 });
        take(
            &mut g,
            Action::PayCosts {
                payment: [0, 0, 0, 0, 1, 3],
            },
        );
        let mut saw_copy = false;
        for _ in 0..32 {
            let view = g.observe(g.actor().unwrap());
            for packet in &view.stack {
                if packet.kind == StackKind::Spell
                    && packet
                        .source_identity()
                        .is_some_and(|(_, card)| card == creature)
                {
                    assert_eq!(packet.x, Some(3));
                    saw_copy |= packet.is_copy;
                }
            }
            if view.decision == "priority" && view.stack.is_empty() && view.resolving.is_none() {
                break;
            }
            continue_decision(&mut g, &view);
        }
        assert_eq!(saw_copy, copied, "{zone:?} {owner:?}");
        for viewer in [player, player.other()] {
            let final_view = g.observe(viewer);
            let entrants: Vec<_> = final_view
                .objects
                .iter()
                .filter(|object| {
                    object.zone == Zone::Battlefield
                        && object.controller == player
                        && object.card == creature
                })
                .collect();
            assert_eq!(entrants.len(), 1 + usize::from(copied));
            assert!(
                entrants
                    .iter()
                    .all(|o| o.counters.get(CounterKind::PlusOne) == 3)
            );
            assert!(entrants.iter().any(|o| o.id == spell));
            if copied {
                assert_ne!(entrants[0].reference, entrants[1].reference);
            }
            assert_eq!(final_view.players[player.index()].mana, [0; 6]);
            assert_eq!(final_view.players[player.index()].spells_cast_this_turn, 1);
        }
    }
}
