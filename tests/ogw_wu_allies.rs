//! Cohort, Ally searches and Equipment rewards.
use crate::ogw_wu_support::*;

fn help(g: &mut Game, source: CardId, helper: CardId) {
    let object = g.object_ref(helper);
    branch(g, Action::ChooseAdditionalCost { object });
    pay_if_needed(g);
    assert!(g.object_view(source).tapped && g.object_view(helper).tapped);
    assert_eq!(g.state.stack.len(), 1);
}

#[test]
fn new_knight_allies_can_help_the_cleric_but_cannot_replace_its_tap_symbol() {
    let mut g = scenario(P);
    let source = named(&mut g, P, "Ondu War Cleric", Zone::Battlefield);
    let wrong = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Affa Protector", Zone::Battlefield);
    reject(&mut g, activate(source));
    cast_from_hand(&mut g, "Allied Reinforcements", None);
    settle(&mut g);
    let tokens: Vec<_> = g.controlled_token_ids(P).collect();
    assert_eq!(tokens.len(), 2);
    for &id in &tokens {
        let token = g.object_view(id);
        assert!(token.has_subtype("Knight") && token.has_subtype("Ally"));
        assert_eq!(
            (token.power, token.toughness, token.colors),
            (2, 2, colors::WHITE)
        );
        assert!(!token.card.has_rules_abilities());
        assert!(g.state.objects[id as usize].summoning_sick);
    }
    g.state.objects[source as usize].summoning_sick = true;
    reject(&mut g, activate(source));
    g.state.objects[source as usize].summoning_sick = false;
    g.state.objects[tokens[1] as usize].tapped = true;
    branch(&mut g, activate(source));
    for id in [source, wrong, foe, tokens[1]] {
        let object = g.object_ref(id);
        reject(&mut g, Action::ChooseAdditionalCost { object });
    }
    help(&mut g, source, tokens[0]);
    assert_eq!(g.state.players[0].life, 20);
    settle(&mut g);
    assert_eq!(g.state.players[0].life, 22);
}

#[test]
fn vanguard_supports_the_whole_current_army_including_both_tapped_allies() {
    let mut g = scenario(Q);
    let source = named(&mut g, Q, "Munda's Vanguard", Zone::Battlefield);
    let enemy = put(&mut g, P, "Makindi Aeronaut", Zone::Battlefield);
    reject(&mut g, activate(source));
    let helper = put(&mut g, Q, "Universal Automaton", Zone::Battlefield);
    act(&mut g, activate(source));
    help(&mut g, source, helper);
    let late = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    settle(&mut g);
    for id in [source, helper, late] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    assert_eq!(g.counter_count(enemy, CounterKind::PlusOne), 0);
}

#[test]
fn spawnbinder_targets_before_tapping_two_allies_and_can_target_either_of_them() {
    let mut g = scenario(P);
    let source = named(&mut g, P, "Spawnbinder Mage", Zone::Battlefield);
    let helper = put(&mut g, P, "Kor Sky Climber", Zone::Battlefield);
    let foe = put(&mut g, Q, "Hill Giant", Zone::Battlefield);
    act(&mut g, activate(source));
    let object = g.object_ref(helper);
    reject(&mut g, Action::ChooseAdditionalCost { object });
    for id in [source, helper, foe] {
        let mut child = g.clone();
        act(&mut child, target(id));
        finish_targets(&mut child);
        help(&mut child, source, helper);
        assert!(!child.object_view(foe).tapped);
        settle(&mut child);
        assert_eq!(child.object_view(foe).tapped, id == foe);
    }
}

#[test]
fn acolyte_looks_at_four_privately_and_reveals_only_the_equipment_it_takes() {
    let mut g = scenario(P);
    let source = named(&mut g, P, "Stoneforge Acolyte", Zone::Battlefield);
    let helper = put(&mut g, P, "Affa Protector", Zone::Battlefield);
    let below = put(&mut g, P, "Short Bow", Zone::Library);
    let [a, b, c, pick] = ["Island", "Bear Cub", "Short Bow", "Swiftfoot Boots"]
        .map(|name| put(&mut g, P, name, Zone::Library));
    act(&mut g, activate(source));
    help(&mut g, source, helper);
    passes(&mut g);
    assert_eq!(g.observe(P).library_selection.unwrap().remaining.len(), 4);
    assert!(g.observe(Q).library_selection.is_none());
    for card in [a, b, below] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    for take in [false, true] {
        let mut child = g.clone();
        if take {
            branch(&mut child, Action::SelectLibrary { card: pick });
        }
        if child
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            act(&mut child, Action::FinishLibrarySelection);
        }
        let order = if take {
            vec![b, c, a]
        } else {
            vec![a, pick, c, b]
        };
        for &card in &order {
            act(&mut child, Action::OrderLibraryBottom { card });
        }
        settle(&mut child);
        let expected: Vec<_> = order.iter().rev().copied().collect();
        assert_eq!(&child.state.players[0].library[..expected.len()], expected);
        assert_eq!(child.top_library_card(P), Some(below));
        assert_eq!(child.hand_count(P), usize::from(take));
        let known = child.observe(Q).known_hand;
        assert_eq!(known.len(), usize::from(take));
        if take {
            assert!(known.contains(&child.object_ref(pick)));
        }
    }
}

#[test]
fn tazri_search_is_optional_and_counts_distinct_colors_of_ally_creatures_at_resolution() {
    let mut g = scenario(P);
    let ally = put(&mut g, P, "Affa Protector", Zone::Library);
    let wrong = put(&mut g, P, "Bear Cub", Zone::Library);
    let tazri = cast_from_hand(&mut g, "General Tazri", None);
    passes(&mut g);
    passes(&mut g);
    let mut decline = g.clone();
    let rng = g.state.rng;
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.state.rng, rng);
    assert_eq!(decline.object_view(ally).zone, Zone::Library);
    act(&mut g, Action::ChooseOptional { accept: true });
    reject(&mut g, Action::ChooseSearch { card: wrong });
    branch(&mut g, Action::ChooseSearch { card: ally });
    act(&mut g, Action::FinishSearch);
    settle(&mut g);
    assert_ne!(g.state.rng, rng);
    assert!(g.observe(Q).known_hand.contains(&g.object_ref(ally)));
    cast(&mut g, ally, None);
    settle(&mut g);
    let clear = put(&mut g, P, "Universal Automaton", Zone::Battlefield);
    let green = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let black = put(&mut g, Q, "Vampire Envoy", Zone::Battlefield);
    g.state.players[0].mana = [1, 1, 1, 1, 0, 1];
    reject(&mut g, activate(tazri));
    g.state.players[0].mana = [1, 1, 1, 1, 1, 0];
    act(&mut g, activate(tazri));
    pay(&mut g);
    let red = put(&mut g, P, "Wartime Protestors", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(stats(&g, tazri), (5, 6));
    assert_eq!(stats(&g, red), (6, 6));
    assert_eq!(stats(&g, ally), (3, 6));
    assert_eq!(stats(&g, green), (2, 2));
    assert_eq!(stats(&g, black), (1, 4));
    g.move_object(red, Zone::Exile);
    let late = put(&mut g, P, "Tajuru Pathwarden", Zone::Battlefield);
    assert_eq!(stats(&g, late), (5, 4));
    assert_eq!(stats(&g, clear), (3, 3));
    g.finish_cleanup();
    assert_eq!(stats(&g, clear), (1, 1));
}

#[test]
fn outfitter_bonuses_once_and_draws_for_each_equipped_friendly_death_including_itself() {
    let mut g = scenario(P);
    let source = cast_from_hand(&mut g, "Stone Haven Outfitter", None);
    settle(&mut g);
    let ally = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    cast_from_hand(&mut g, "Knight's Pledge", Some(Target::Card(other)));
    settle(&mut g);
    for (controller, id) in [(Q, source), (P, ally), (P, ally), (P, foe)] {
        let gear = put(&mut g, controller, "Short Bow", Zone::Battlefield);
        assert!(g.attach_equipment(g.object_ref(gear), g.object_ref(id)));
    }
    assert_eq!(stats(&g, source), (4, 4));
    assert_eq!(stats(&g, ally), (5, 5));
    assert_eq!(stats(&g, foe), (3, 3));
    assert_eq!(stats(&g, other), (4, 4));
    cast_from_hand(&mut g, "Day of Judgment", None);
    passes(&mut g);
    order_triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}
