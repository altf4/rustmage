use super::*;

#[test]
fn impulse_and_stampede_reveal_only_the_picks_and_leave_the_bottom_order_private() {
    let p = Player::P0;
    for (name, sample, choices) in [
        (
            "Adventurous Impulse",
            &["Island", "Bear Cub", "Shock"][..],
            &[0_u8, 1, 2][..],
        ),
        (
            "Lead the Stampede",
            &["Bear Cub", "Hill Giant", "Island", "Honey Mammoth", "Shock"][..],
            &[0, 1, 3, 11][..],
        ),
    ] {
        for &mask in choices {
            let mut g = scenario(p);
            let spell = put(&mut g, p, name, Zone::Hand);
            let deeper = put(&mut g, p, "Bear Cub", Zone::Library);
            let seen: Vec<_> = sample
                .iter()
                .map(|name| put(&mut g, p, name, Zone::Library))
                .collect();
            cast(&mut g, spell, None);
            resolve(&mut g);
            let view = g.observe(p).library_selection.unwrap();
            assert_eq!(view.remaining.len(), seen.len());
            assert_eq!(view.candidates.len(), if seen.len() == 3 { 2 } else { 3 });
            assert!(g.observe(p.other()).library_selection.is_none());
            reject(&mut g, Action::SelectLibrary { card: deeper });
            reject(
                &mut g,
                Action::SelectLibrary {
                    card: *seen.last().unwrap(),
                },
            );
            if seen.len() == 5 {
                reject(&mut g, Action::SelectLibrary { card: seen[2] });
            }
            let mut bottom = vec![];
            for (i, &card) in seen.iter().enumerate() {
                if mask & (1 << i) != 0 {
                    act(&mut g, Action::SelectLibrary { card });
                    reject(&mut g, Action::SelectLibrary { card });
                    if seen.len() == 3 {
                        reject(&mut g, Action::SelectLibrary { card: seen[1 - i] });
                    }
                } else {
                    bottom.push(card);
                }
            }
            assert!(g.observe(p.other()).library_selection.is_none());
            branch(&mut g, Action::FinishLibrarySelection);
            bottom.rotate_left(1);
            for &card in &bottom {
                assert!(g.observe(p.other()).library_selection.is_none());
                act(&mut g, Action::OrderLibraryBottom { card });
            }
            settle(&mut g);
            bottom.reverse();
            assert_eq!(&g.state.players[p.index()].library[..bottom.len()], &bottom);
            assert_eq!(g.top_library_card(p), Some(deeper));
            for id in seen {
                let known = g.observe(p.other()).known_hand.contains(&g.object_ref(id));
                assert_eq!(known, !bottom.contains(&id));
                assert_eq!(
                    g.object_view(id).zone,
                    if known { Zone::Hand } else { Zone::Library }
                );
            }
        }
    }
}

#[test]
fn fertilid_spends_the_last_counter_before_the_targeted_player_searches() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Fertilid", Zone::Hand);
    cast(&mut g, source, None);
    settle(&mut g);
    assert_eq!(stats(&g, source), (2, 2));
    assert_eq!(g.counter_count(source, CounterKind::PlusOne), 2);
    for (who, remaining) in [(p, 1), (p.other(), 0)] {
        let basic = put(&mut g, who, "Plains", Zone::Library);
        let nonbasic = put(&mut g, who, "Evolving Wilds", Zone::Library);
        let foreign = put(&mut g, who.other(), "Plains", Zone::Library);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
        reject(&mut g, activation(source, 0));
        act(
            &mut g,
            Action::AnnounceActivate {
                card: source,
                ability: 0,
                counter_payment: Counters::of(CounterKind::PlusOne, 1),
            },
        );
        aim(&mut g, Target::Player(who));
        pay(&mut g);
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.counter_count(source, CounterKind::PlusOne), remaining);
        assert_eq!(g.on_battlefield(source), remaining == 1);
        resolve(&mut g);
        assert_eq!(g.actor(), Some(who));
        assert!(g.observe(who.other()).search_choice.is_none());
        for card in [nonbasic, foreign] {
            reject(&mut g, Action::ChooseSearch { card });
        }
        let mut miss = g.clone();
        let rng = miss.state.rng;
        act(&mut miss, Action::FinishSearch);
        settle(&mut miss);
        assert_ne!(miss.state.rng, rng);
        assert_eq!(miss.object_view(basic).zone, Zone::Library);
        branch(&mut g, Action::ChooseSearch { card: basic });
        act(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert!(g.on_battlefield(basic));
        assert_eq!(g.object_view(basic).controller, who);
        assert!(g.object_view(basic).tapped);
    }
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
}

#[test]
fn mythos_checks_both_actual_colors_then_can_recover_the_searched_card() {
    let p = Player::P1;
    for mana in [
        [0, 1, 1, 0, 2, 0],
        [0, 1, 0, 0, 2, 1],
        [0, 0, 1, 0, 2, 1],
        [0, 0, 0, 0, 2, 2],
    ] {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Mythos of Brokkos", Zone::Hand);
        let land = put(&mut g, p, "Island", Zone::Graveyard);
        let instant = put(&mut g, p, "Shock", Zone::Graveyard);
        let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
        let fuel = put(&mut g, p, "Bear Cub", Zone::Library);
        let other = put(&mut g, p, "Opt", Zone::Library);
        g.state.players[p.index()].mana = mana;
        cast(&mut g, spell, None);
        let rng = g.state.rng;
        resolve(&mut g);
        let search = mana[1] == 1 && mana[2] == 1;
        if search {
            reject(&mut g, Action::FinishSearch);
            assert!(
                g.legal_actions()
                    .contains(&Action::ChooseSearch { card: other })
            );
            act(&mut g, Action::ChooseSearch { card: fuel });
            assert!(g.observe(p.other()).search_choice.is_none());
            assert_eq!(g.object_view(fuel).zone, Zone::Library);
            branch(&mut g, Action::FinishSearch);
            assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
        }
        assert_eq!(g.state.rng != rng, search);
        for card in [instant, foreign] {
            let bad = recover(&g, card);
            reject(&mut g, bad);
        }
        let mut none = g.clone();
        act(&mut none, Action::FinishGraveyardReturn);
        settle(&mut none);
        assert_eq!(none.hand_count(p), 0);
        if search {
            let pick = recover(&g, fuel);
            act(&mut g, pick);
            assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
        }
        let pick = recover(&g, land);
        act(&mut g, pick);
        if g.legal_actions().contains(&Action::FinishGraveyardReturn) {
            act(&mut g, Action::FinishGraveyardReturn);
        }
        settle(&mut g);
        assert_eq!(g.object_view(land).zone, Zone::Hand);
        assert_eq!(
            g.object_view(fuel).zone,
            if search { Zone::Hand } else { Zone::Library }
        );
    }
}
