//! Private looks, public reveals, and green and multicolor graveyard abilities.
use crate::{jou_green_cards::*, support::*};
use rustmage_core::{cards::*, engine::*};

#[test]
fn disciple_trades_only_a_nonland_for_a_revealed_card_of_equal_mana_value() {
    for (discard, candidate) in [
        ("Fire // Ice", "Day of Judgment"),
        ("Stonecoil Serpent", "Island"),
    ] {
        let mut g = scenario(P);
        let source = put(&mut g, P, "Disciple of Deceit", Zone::Battlefield);
        let paid = put(&mut g, P, discard, Zone::Hand);
        let land = put(&mut g, P, "Swamp", Zone::Hand);
        let found = put(&mut g, P, candidate, Zone::Library);
        let wrong = put(&mut g, P, "Bear Cub", Zone::Library);
        g.untap_active_player();
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
        g.state.objects[source as usize].tapped = true;
        g.untap_active_player();
        g.prepare_triggers();
        assert_eq!(g.state.stack.len(), 1);
        g.move_object(source, Zone::Graveyard);
        passes(&mut g);
        let object = g.object_ref(land);
        reject(&mut g, Action::ChooseAdditionalCost { object });
        let mut declined = g.clone();
        let seed = g.state.rng.0;
        fork(&mut declined, Action::DeclineResolutionMana);
        assert_eq!(declined.state.rng.0, seed);
        assert_eq!(declined.object_view(paid).zone, Zone::Hand);
        assert!(declined.state.resolving.is_none());
        let object = g.object_ref(paid);
        fork(&mut g, Action::ChooseAdditionalCost { object });
        assert!(
            g.observe(Q)
                .resolution_payment
                .unwrap()
                .selected_objects
                .is_empty()
        );
        fork(&mut g, Action::PayResolutionMana { payment: [0; 6] });
        assert_eq!(g.object_view(paid).zone, Zone::Graveyard);
        assert!(g.observe(P).search_choice.is_some());
        assert!(g.observe(Q).search_choice.is_none());
        reject(&mut g, Action::ChooseSearch { card: wrong });
        let mut missed = g.clone();
        fork(&mut missed, Action::FinishSearch);
        assert_ne!(missed.state.rng.0, seed);
        assert_eq!(missed.object_view(found).zone, Zone::Library);
        fork(&mut g, Action::ChooseSearch { card: found });
        fork(&mut g, Action::FinishSearch);
        assert_ne!(g.state.rng.0, seed);
        assert_eq!(g.object_view(found).zone, Zone::Hand);
        assert!(g.observe(Q).known_hand.contains(&g.object_ref(found)));
        assert_eq!(g.object_view(land).zone, Zone::Hand);
    }
}

#[test]
fn nyx_weaver_mills_on_its_controllers_upkeep_and_exiles_as_a_cost() {
    let mut g = scenario(P);
    let weaver = put(&mut g, P, "Nyx Weaver", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Island", Zone::Graveyard);
    let third = put(&mut g, P, "Swamp", Zone::Library);
    let land = put(&mut g, P, "Island", Zone::Library);
    let spell = put(&mut g, P, "Divination", Zone::Library);
    assert_eq!(stats(&g, weaver), (2, 3));
    assert!(g.keywords(weaver).contains(Keywords::REACH));
    let mut off_turn = g.clone();
    off_turn.state.active = Q;
    off_turn.begin_step(Step::Upkeep);
    off_turn.prepare_triggers();
    assert!(off_turn.state.stack.is_empty());
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    assert_eq!(g.state.players[0].library.last(), Some(&third));
    g.state.players[0].mana = [0, 0, 1, 0, 0, 2];
    reject(&mut g, activation(weaver, 0));
    g.state.players[0].mana = [0, 0, 1, 0, 1, 1];
    act(&mut g, activation(weaver, 0));
    reject(&mut g, target(enemy));
    fork(&mut g, target(land));
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.object_view(weaver).zone, Zone::Exile);
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    let mut changed = g.clone();
    changed.move_object(land, Zone::Hand);
    changed.move_object(land, Zone::Graveyard);
    settle(&mut changed);
    assert_eq!(changed.object_view(land).zone, Zone::Graveyard);
    assert_eq!(changed.object_view(weaver).zone, Zone::Exile);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Hand);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

fn finish_spell(g: &mut Game) {
    if g.legal_actions().contains(&Action::FinishTargets) {
        act(g, Action::FinishTargets);
    }
    pay(g);
}

#[test]
fn melody_can_choose_either_mode_or_both_with_distinct_or_shared_targets() {
    for mode in [0, 1, 2] {
        let mut g = scenario(P);
        let unit = put(&mut g, P, "Grizzly Bears", Zone::Graveyard);
        let anthem = put(&mut g, P, "Glorious Anthem", Zone::Graveyard);
        let both = put(&mut g, P, "Nyx Weaver", Zone::Graveyard);
        let enemy = put(&mut g, Q, "Nyx Weaver", Zone::Graveyard);
        let card = put(&mut g, P, "Reviving Melody", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card });
        fork(&mut g, Action::ChooseMode { mode });
        if mode == 2 {
            let mut single = g.clone();
            act(&mut single, target(both));
            act(&mut single, target(both));
            finish_spell(&mut single);
            settle(&mut single);
            assert_eq!(single.object_view(both).zone, Zone::Hand);
            assert_eq!(single.object_view(unit).zone, Zone::Graveyard);
            assert_eq!(single.object_view(anthem).zone, Zone::Graveyard);
        }
        if mode != 1 {
            reject(&mut g, target(enemy));
            reject(&mut g, target(anthem));
            act(&mut g, target(unit));
        }
        if mode != 0 {
            reject(&mut g, target(enemy));
            reject(&mut g, target(unit));
            act(&mut g, target(anthem));
        }
        finish_spell(&mut g);
        if mode == 2 {
            for (gone, legal) in [(unit, anthem), (anthem, unit)] {
                let mut partial = g.clone();
                partial.move_object(gone, Zone::Exile);
                settle(&mut partial);
                assert_eq!(partial.object_view(gone).zone, Zone::Exile);
                assert_eq!(partial.object_view(legal).zone, Zone::Hand);
            }
        }
        settle(&mut g);
        assert_eq!(
            g.object_view(unit).zone,
            if mode == 1 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
        assert_eq!(
            g.object_view(anthem).zone,
            if mode == 0 {
                Zone::Graveyard
            } else {
                Zone::Hand
            }
        );
        assert_eq!(g.object_view(both).zone, Zone::Graveyard);
    }
}

#[test]
fn chimera_reveals_the_post_scry_top_and_keeps_its_power_until_cleanup() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Stormchaser Chimera", Zone::Battlefield);
    let split = put(&mut g, P, "Fire // Ice", Zone::Library);
    let top = put(&mut g, P, "Forest", Zone::Library);
    assert!(g.keywords(source).contains(Keywords::FLYING));
    g.state.players[0].mana = [0, 1, 0, 0, 0, 3];
    reject(&mut g, activation(source, 0));
    g.state.players[0].mana = [0, 1, 0, 1, 0, 2];
    activate(&mut g, source, 0, &[]);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    passes(&mut g);
    assert!(g.observe(Q).known_library_top[0].is_none());
    for (destination, revealed, power) in [
        (LibraryDestination::Top, top, 2),
        (LibraryDestination::Bottom, split, 6),
    ] {
        let mut branch = g.clone();
        fork(
            &mut branch,
            Action::ArrangeLibrary {
                card: top,
                destination,
            },
        );
        assert_eq!(branch.state.players[0].library.last(), Some(&revealed));
        assert_eq!(
            branch.observe(Q).known_library_top[0].unwrap().card,
            branch.object_view(revealed).card
        );
        branch.move_object(revealed, Zone::Graveyard);
        assert_eq!(stats(&branch, source), (power, 3));
        end_turn(&mut branch);
        assert_eq!(stats(&branch, source), (2, 3));
    }
}

fn check_private_selection(g: &mut Game, top: &[CardId], eligible: &[CardId]) {
    let view = g.observe(P).library_selection.unwrap();
    assert_eq!(
        view.remaining.iter().map(|row| row.id).collect::<Vec<_>>(),
        top
    );
    assert!(g.observe(Q).library_selection.is_none());
    let outside = g.state.players[0].library[0];
    reject(g, Action::SelectLibrary { card: outside });
    for &card in top {
        if !eligible.contains(&card) {
            reject(g, Action::SelectLibrary { card });
        }
    }
    for selected in eligible.iter().copied().map(Some).chain([None]) {
        let mut branch = g.clone();
        if let Some(card) = selected {
            fork(&mut branch, Action::SelectLibrary { card });
        }
        if branch
            .legal_actions()
            .contains(&Action::FinishLibrarySelection)
        {
            fork(&mut branch, Action::FinishLibrarySelection);
        }
        assert!(branch.observe(Q).library_selection.is_none());
        let mut remainder: Vec<_> = top
            .iter()
            .copied()
            .filter(|&id| Some(id) != selected)
            .collect();
        remainder.rotate_left(1);
        for &card in &remainder {
            act(&mut branch, Action::OrderLibraryBottom { card });
        }
        settle(&mut branch);
        remainder.reverse();
        assert_eq!(
            &branch.state.players[0].library[..remainder.len()],
            &remainder[..]
        );
        assert_eq!(branch.state.players[0].cards_drawn_this_turn, 0);
        for &id in top {
            let chosen = Some(id) == selected;
            assert_eq!(
                branch.object_view(id).zone,
                if chosen { Zone::Hand } else { Zone::Library }
            );
            assert_eq!(
                branch
                    .observe(Q)
                    .known_hand
                    .contains(&branch.object_ref(id)),
                chosen
            );
        }
    }
}

#[test]
fn warden_counts_its_controllers_forests_at_resolution_and_can_reveal_one_creature() {
    let mut g = scenario(P);
    let source = put(&mut g, P, "Nessian Game Warden", Zone::Hand);
    let bear = put(&mut g, P, "Bear Cub", Zone::Library);
    let land = put(&mut g, P, "Forest", Zone::Library);
    let aura = put(&mut g, P, "Pacifism", Zone::Library);
    put(&mut g, Q, "Forest", Zone::Battlefield);
    cast(&mut g, source, None);
    passes(&mut g);
    assert_eq!(stats(&g, source), (4, 5));
    assert_eq!(g.state.stack.len(), 1);
    let mut none = g.clone();
    settle(&mut none);
    assert_eq!(none.state.players[0].library, g.state.players[0].library);
    put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, P, "Forest", Zone::Battlefield);
    put(&mut g, P, "Breeding Pool", Zone::Battlefield);
    put(&mut g, P, "Island", Zone::Battlefield);
    passes(&mut g);
    check_private_selection(&mut g, &[aura, land, bear], &[bear]);
}

fn ajani_in_play(g: &mut Game) -> CardId {
    let ajani = put(g, P, "Ajani, Mentor of Heroes", Zone::Hand);
    cast(g, ajani, None);
    settle(g);
    assert_eq!(g.counter_count(ajani, CounterKind::Loyalty), 4);
    ajani
}

fn finish_loyalty(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
}

#[test]
fn ajani_looks_four_for_an_aura_creature_or_planeswalker_and_orders_the_rest() {
    let mut g = scenario(P);
    let ajani = ajani_in_play(&mut g);
    let bear = put(&mut g, P, "Bear Cub", Zone::Library);
    let walker = put(&mut g, P, "Vivien, Arkbow Ranger", Zone::Library);
    let aura = put(&mut g, P, "Pacifism", Zone::Library);
    let anthem = put(&mut g, P, "Glorious Anthem", Zone::Library);
    act(&mut g, activation(ajani, 1));
    finish_loyalty(&mut g);
    assert_eq!(g.counter_count(ajani, CounterKind::Loyalty), 5);
    passes(&mut g);
    check_private_selection(&mut g, &[anthem, aura, walker, bear], &[aura, bear, walker]);
}

#[test]
fn ajani_divides_three_among_own_targets_or_spends_eight_for_one_hundred_life() {
    let mut initial = scenario(P);
    let ajani = ajani_in_play(&mut initial);
    let enemy = put(&mut initial, Q, "Bear Cub", Zone::Battlefield);
    reject(&mut initial, activation(ajani, 0));
    reject(&mut initial, activation(ajani, 2));
    let mut ultimate = initial.clone();
    ultimate.add_counter(ajani, CounterKind::Loyalty, 4);
    act(&mut ultimate, activation(ajani, 2));
    finish_loyalty(&mut ultimate);
    assert_eq!(ultimate.state.players[0].life, 20);
    assert_eq!(ultimate.object_view(ajani).zone, Zone::Graveyard);
    settle(&mut ultimate);
    assert_eq!(ultimate.state.players[0].life, 120);
    assert_eq!(ultimate.state.players[1].life, 20);

    let allies = [(); 3].map(|_| put(&mut initial, P, "Grizzly Bears", Zone::Battlefield));
    for amounts in [&[3][..], &[1, 2], &[1, 1, 1]] {
        let mut g = initial.clone();
        act(&mut g, activation(ajani, 0));
        reject(&mut g, Action::FinishTargets);
        reject(&mut g, target(enemy));
        for &id in &allies[..amounts.len()] {
            act(&mut g, target(id));
        }
        if g.legal_actions().contains(&Action::FinishTargets) {
            act(&mut g, Action::FinishTargets);
        }
        reject(&mut g, Action::AllocateTargetAmount { amount: 0 });
        for &amount in amounts {
            fork(&mut g, Action::AllocateTargetAmount { amount });
        }
        finish_loyalty(&mut g);
        assert_eq!(g.counter_count(ajani, CounterKind::Loyalty), 5);
        if amounts.len() == 2 {
            let mut partial = g.clone();
            partial.move_object(allies[0], Zone::Hand);
            settle(&mut partial);
            assert_eq!(partial.counter_count(allies[1], CounterKind::PlusOne), 2);
        }
        settle(&mut g);
        reject(&mut g, activation(ajani, 1));
        for (index, &id) in allies.iter().enumerate() {
            assert_eq!(
                g.counter_count(id, CounterKind::PlusOne),
                amounts.get(index).copied().unwrap_or(0)
            );
        }
    }
}
