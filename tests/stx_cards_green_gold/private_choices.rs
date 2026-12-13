use super::*;
use crate::support::{put, reject, scenario};

fn secret(g: &Game, viewer: Player, ids: &[CardId]) {
    assert!(
        g.observe(viewer)
            .objects
            .iter()
            .all(|o| !ids.contains(&o.id))
    );
}
fn select(g: &mut Game, id: CardId) {
    act(g, Action::SelectLibrary { card: id });
    checked(g, Action::FinishLibrarySelection);
}

#[test]
fn lands_drawn_in_response_window_can_enter_on_the_other_players_turn_without_a_land_play() {
    let q = Player::P1;
    let p = q.other();
    let mut g = scenario(q);
    let hand = put(&mut g, p, "Mountain", Zone::Hand);
    let top = put(&mut g, p, "Thornwood Falls", Zone::Library);
    let nonland = put(&mut g, p, "Shock", Zone::Library);
    let spell = put(&mut g, p, "Eureka Moment", Zone::Hand);
    priority(&mut g, p);
    begin_cast(&mut g, spell, None, None, &[]);
    resolve_top(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    secret(&g, q, &[hand, top, nonland]);
    let bad = g.object_ref(nonland);
    reject(&mut g, Action::PutHandLand { object: bad });
    for selected in [None, Some(hand), Some(top)] {
        let mut b = g.clone();
        let action = selected.map_or(Action::DeclineHandEntry, |id| Action::PutHandLand {
            object: b.object_ref(id),
        });
        checked(&mut b, action);
        finish(&mut b);
        assert!(!b.state.land_played);
        for id in [hand, top] {
            assert_eq!(
                b.object_view(id).zone,
                if selected == Some(id) {
                    Zone::Battlefield
                } else {
                    Zone::Hand
                }
            );
        }
        assert_eq!(b.object_view(top).tapped, selected == Some(top));
        assert_eq!(
            b.state.players[p.index()].life,
            20 + i128::from(selected == Some(top))
        );
    }
}

#[test]
fn a_private_three_card_partition_grants_only_the_one_exiled_play_until_cleanup() {
    let p = Player::P1;
    let mut g = scenario(p);
    let outside = put(&mut g, p, "Swamp", Zone::Library);
    let cards = ["Divination", "Mountain", "Hill Giant"].map(|n| put(&mut g, p, n, Zone::Library));
    let spell = put(&mut g, p, "Expressive Iteration", Zone::Hand);
    begin_cast(&mut g, spell, None, None, &[]);
    resolve_top(&mut g);
    assert!(g.observe(p.other()).library_selection.is_none());
    reject(&mut g, Action::SelectLibrary { card: outside });
    reject(&mut g, Action::FinishLibrarySelection);
    for &hand in &cards {
        for &bottom in cards.iter().filter(|&&id| id != hand) {
            let mut b = g.clone();
            select(&mut b, hand);
            select(&mut b, bottom);
            finish(&mut b);
            let exiled = *cards
                .iter()
                .find(|&&id| id != hand && id != bottom)
                .unwrap();
            assert_eq!(b.object_view(hand).zone, Zone::Hand);
            assert_eq!(b.state.players[p.index()].library[0], bottom);
            assert_eq!(b.object_view(exiled).zone, Zone::Exile);
            secret(&b, p.other(), &[hand, bottom]);
            assert!(b.observe(p.other()).objects.iter().any(|o| o.id == exiled));
            let mut expired = b.clone();
            next_main(&mut expired);
            assert!(!expired.can_play_exiled(p, exiled));
            if exiled == cards[1] {
                let mut spent = b.clone();
                let land = put(&mut spent, p, "Island", Zone::Hand);
                act(&mut spent, Action::PlayLand { card: land });
                reject(&mut spent, Action::PlayLand { card: exiled });
                checked(&mut b, Action::PlayLand { card: exiled });
                assert_eq!(b.object_view(exiled).zone, Zone::Battlefield);
            } else {
                let mut broke = b.clone();
                broke.state.players[p.index()].mana = [0; 6];
                reject(&mut broke, Action::AnnounceExile { card: exiled });
                act(&mut b, Action::AnnounceExile { card: exiled });
                pay(&mut b);
                finish(&mut b);
                if exiled == cards[0] {
                    assert_eq!(b.state.players[p.index()].cards_drawn_this_turn, 2);
                } else {
                    assert_eq!(b.object_view(exiled).zone, Zone::Battlefield);
                }
            }
        }
    }
}

#[test]
fn revealed_nonland_discard_and_the_controlled_counter_are_two_independent_choices() {
    let p = Player::P1;
    for nonlands in [false, true] {
        let mut g = scenario(p);
        let recipient = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        let other = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let land = put(&mut g, p.other(), "Mountain", Zone::Hand);
        let discard = nonlands.then(|| put(&mut g, p.other(), "Divination", Zone::Hand));
        let spell = put(&mut g, p, "Humiliate", Zone::Hand);
        secret(&g, p, &[land]);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p),
            },
        );
        act(
            &mut g,
            Action::ChooseTarget {
                target: Target::Player(p.other()),
            },
        );
        pay(&mut g);
        resolve_top(&mut g);
        assert!(g.observe(p).known_hand.contains(&g.object_ref(land)));
        if let Some(id) = discard {
            let bad = g.object_ref(land);
            reject(&mut g, Action::ChooseRevealedDiscard { object: bad });
            let yes = g.object_ref(id);
            checked(&mut g, Action::ChooseRevealedDiscard { object: yes });
            assert_eq!(g.object_view(id).zone, Zone::Graveyard);
        }
        let bad = g.object_ref(other);
        reject(&mut g, Action::ChooseEffectObject { object: bad });
        let object = g.object_ref(recipient);
        checked(&mut g, Action::ChooseEffectObject { object });
        finish(&mut g);
        assert_eq!(g.counter_count(recipient, CounterKind::PlusOne), 1);
        assert_eq!(g.object_view(land).zone, Zone::Hand);
    }
}

#[test]
fn the_four_draws_precede_the_private_choice_of_one_qualified_card_or_any_two() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ids =
        ["Island", "Hill Giant", "Shock", "Divination"].map(|n| put(&mut g, p, n, Zone::Library));
    let spell = put(&mut g, p, "Practical Research", Zone::Hand);
    begin_cast(&mut g, spell, None, None, &[]);
    resolve_top(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 4);
    secret(&g, p.other(), &ids);
    assert!(g.observe(p.other()).effect_choice.is_none());
    for &id in &ids[..2] {
        reject(&mut g, Action::Discard { card: id });
    }
    for &id in &ids[2..] {
        let mut b = g.clone();
        checked(&mut b, Action::Discard { card: id });
        finish(&mut b);
        assert_eq!(b.state.players[p.index()].cards_discarded_this_turn, 1);
        assert_eq!(b.object_view(id).zone, Zone::Graveyard);
    }
    checked(&mut g, Action::DeclineEffectPayment);
    act(&mut g, Action::Discard { card: ids[0] });
    assert_eq!(g.object_view(ids[0]).zone, Zone::Hand);
    act(&mut g, Action::Discard { card: ids[2] });
    finish(&mut g);
    assert_eq!(g.state.players[p.index()].cards_discarded_this_turn, 2);
    assert_eq!(g.object_view(ids[0]).zone, Zone::Graveyard);
}

#[test]
fn looking_for_a_land_reveals_only_the_choice_and_leaves_the_rest_in_its_owners_order() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Quandrix Apprentice", Zone::Battlefield);
    let cards = ["Island", "Grizzly Bears", "Mountain"].map(|n| put(&mut g, p, n, Zone::Library));
    let trigger = put(&mut g, p, "Shock", Zone::Hand);
    begin_cast(&mut g, trigger, None, None, &[Target::Player(p.other())]);
    reach(&mut g, |g| g.observe(p).library_selection.is_some());
    assert!(g.observe(p.other()).library_selection.is_none());
    secret(&g, p.other(), &cards);
    reject(&mut g, Action::SelectLibrary { card: cards[1] });
    for chosen in [None, Some(cards[0]), Some(cards[2])] {
        let mut b = g.clone();
        if let Some(id) = chosen {
            act(&mut b, Action::SelectLibrary { card: id });
        }
        checked(&mut b, Action::FinishLibrarySelection);
        let rest: Vec<_> = cards
            .iter()
            .copied()
            .filter(|id| Some(*id) != chosen)
            .collect();
        for &id in rest.iter().rev() {
            if b.legal_actions()
                .contains(&Action::OrderLibraryBottom { card: id })
            {
                act(&mut b, Action::OrderLibraryBottom { card: id });
            }
        }
        finish(&mut b);
        let bottom = &b.state.players[p.index()].library[..rest.len()];
        assert_eq!(bottom, rest);
        secret(&b, p.other(), &rest);
        if let Some(id) = chosen {
            assert!(b.observe(p.other()).known_hand.contains(&b.object_ref(id)));
            assert_eq!(b.object_view(id).zone, Zone::Hand);
        }
        assert_eq!(b.state.players[p.other().index()].life, 18);
    }
}

#[test]
fn the_entry_search_can_be_declined_or_fail_after_opening_and_accepts_basic_forest_or_island() {
    let p = Player::P1;
    let mut g = scenario(p);
    let allowed = ["Island", "Forest"].map(|n| put(&mut g, p, n, Zone::Library));
    let wrong = ["Swamp", "Breeding Pool"].map(|n| put(&mut g, p, n, Zone::Library));
    let card = put(&mut g, p, "Quandrix Cultivator", Zone::Hand);
    begin_cast(&mut g, card, None, None, &[]);
    reach(&mut g, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: false })
    });
    let mut declined = g.clone();
    checked(&mut declined, Action::ChooseOptional { accept: false });
    finish(&mut declined);
    assert_eq!(
        g.state.players[p.index()].library,
        declined.state.players[p.index()].library
    );
    checked(&mut g, Action::ChooseOptional { accept: true });
    assert!(g.observe(p.other()).actions.is_empty());
    for id in wrong {
        reject(&mut g, Action::ChooseSearch { card: id });
    }
    for id in allowed {
        let mut b = g.clone();
        act(&mut b, Action::ChooseSearch { card: id });
        if b.legal_actions().contains(&Action::FinishSearch) {
            act(&mut b, Action::FinishSearch);
        }
        finish(&mut b);
        assert_eq!(
            (b.object_view(id).zone, b.object_view(id).tapped),
            (Zone::Battlefield, false)
        );
    }
    checked(&mut g, Action::FinishSearch);
    finish(&mut g);
    assert_ne!(
        g.state.players[p.index()].library,
        declined.state.players[p.index()].library
    );
}

#[test]
fn the_life_gain_happens_before_the_optional_two_card_discard_and_three_draws() {
    let p = Player::P0;
    for count in 0..=3 {
        let mut g = scenario(p);
        let hand: Vec<_> = (0..count)
            .map(|_| put(&mut g, p, "Mountain", Zone::Hand))
            .collect();
        let card = put(&mut g, p, "Thrilling Discovery", Zone::Hand);
        begin_cast(&mut g, card, None, None, &[]);
        resolve_top(&mut g);
        assert_eq!(g.state.players[p.index()].life, 22);
        secret(&g, p.other(), &hand);
        if count >= 2 {
            let mut declined = g.clone();
            checked(&mut declined, Action::DeclineEffectPayment);
            finish(&mut declined);
            assert_eq!(declined.state.players[p.index()].cards_drawn_this_turn, 0);
            checked(&mut g, Action::Discard { card: hand[0] });
            assert_eq!(g.object_view(hand[0]).zone, Zone::Hand);
            reject(&mut g, Action::Discard { card: hand[0] });
            let mut partial = g.clone();
            checked(&mut partial, Action::DeclineEffectPayment);
            finish(&mut partial);
            assert_eq!(
                partial.state.players[p.index()].cards_discarded_this_turn,
                0
            );
            assert_eq!(partial.state.players[p.index()].cards_drawn_this_turn, 0);
            assert!(
                hand.iter()
                    .all(|&id| partial.object_view(id).zone == Zone::Hand)
            );
            checked(&mut g, Action::Discard { card: hand[1] });
        }
        finish(&mut g);
        assert_eq!(
            g.state.players[p.index()].cards_drawn_this_turn,
            if count >= 2 { 3 } else { 0 }
        );
        assert_eq!(
            g.state.players[p.index()].cards_discarded_this_turn,
            if count >= 2 { 2 } else { 0 }
        );
    }
}

#[test]
fn a_new_seer_can_tap_for_a_private_scry_and_its_departure_leaves_the_choice_intact() {
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Oggyar Battle-Seer", Zone::Hand);
    begin_cast(&mut g, card, None, None, &[]);
    finish(&mut g);
    assert!(g.keywords(card).contains(Keywords::HASTE));
    let top = put(&mut g, p, "Divination", Zone::Library);
    act(&mut g, ability(card, 0));
    pay(&mut g);
    assert!(g.object_view(card).tapped);
    reject(&mut g, ability(card, 0));
    let bounce = put(&mut g, p, "Unsummon", Zone::Hand);
    begin_cast(&mut g, bounce, None, None, &[Target::Card(card)]);
    reach(&mut g, |g| g.observe(p).library_choice.is_some());
    assert_eq!(g.object_view(card).zone, Zone::Hand);
    assert!(g.observe(p.other()).library_choice.is_none());
    secret(&g, p.other(), &[top]);
    for destination in [LibraryDestination::Bottom, LibraryDestination::Top] {
        let mut b = g.clone();
        checked(
            &mut b,
            Action::ArrangeLibrary {
                card: top,
                destination,
            },
        );
        finish(&mut b);
        let lib = &b.state.players[p.index()].library;
        assert_eq!(
            if destination == LibraryDestination::Top {
                *lib.last().unwrap()
            } else {
                lib[0]
            },
            top
        );
    }
}
