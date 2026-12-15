use super::*;

#[test]
fn eerie_uses_distinct_names_and_stages_all_entries_before_landfall() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Eerie Ultimatum", Zone::Hand);
    let swarm = put(&mut g, p, "Scute Swarm", Zone::Graveyard);
    let twin = put(&mut g, p, "Scute Swarm", Zone::Graveyard);
    let land = put(&mut g, p, "Island", Zone::Graveyard);
    let opposing = put(&mut g, p.other(), "Forest", Zone::Graveyard);
    let instant = put(&mut g, p, "Shock", Zone::Graveyard);
    let aura = put(&mut g, p, "Pacifism", Zone::Graveyard);
    cast(&mut g, spell, None);
    resolve(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishEffectChoice);
    settle(&mut decline);
    assert_eq!(decline.object_view(land).zone, Zone::Graveyard);
    let choose = recover(&g, land);
    act(&mut g, choose);
    let choose = recover(&g, swarm);
    act(&mut g, choose);
    for id in [opposing, twin, instant, aura] {
        let invalid = recover(&g, id);
        reject(&mut g, invalid);
    }
    assert_eq!(g.object_view(land).zone, Zone::Graveyard);
    branch(&mut g, Action::FinishEffectChoice);
    settle(&mut g);
    assert!(g.on_battlefield(land));
    assert!(g.on_battlefield(swarm));
    assert_eq!(tokens(&g, p).len(), 1);
    assert_eq!(g.object_view(twin).zone, Zone::Graveyard);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn genesis_keeps_unchosen_cards_private_and_leaves_an_unattachable_selected_aura() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Genesis Ultimatum", Zone::Hand);
    let deeper = put(&mut g, p, "Island", Zone::Library);
    let secret = put(&mut g, p, "Hill Giant", Zone::Library);
    let instant = put(&mut g, p, "Negate", Zone::Library);
    let swarm = put(&mut g, p, "Scute Swarm", Zone::Library);
    let land = put(&mut g, p, "Evolving Wilds", Zone::Library);
    let aura = put(&mut g, p, "Pacifism", Zone::Library);
    let original = g.object_ref(aura);
    cast(&mut g, spell, None);
    resolve(&mut g);
    assert_eq!(g.observe(p).library_selection.unwrap().remaining.len(), 5);
    assert!(g.observe(p.other()).library_selection.is_none());
    for card in [instant, deeper] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    let mut decline = g.clone();
    act(&mut decline, Action::FinishLibrarySelection);
    settle(&mut decline);
    assert_eq!(decline.top_library_card(p), Some(deeper));
    assert_eq!(decline.hand_count(p), 5);
    assert!(decline.observe(p.other()).known_hand.is_empty());
    for card in [land, swarm, aura] {
        act(&mut g, Action::SelectLibrary { card });
        assert!(g.observe(p.other()).library_selection.is_none());
    }
    branch(&mut g, Action::FinishLibrarySelection);
    assert_eq!(g.object_view(spell).zone, Zone::Exile);
    assert_eq!(g.top_library_card(p), Some(aura));
    assert_eq!(g.object_ref(aura), original);
    assert!(g.observe(p.other()).known_library_top[p.index()].is_none());
    for id in [instant, secret] {
        assert_eq!(g.object_view(id).zone, Zone::Hand);
    }
    assert!(g.observe(p.other()).known_hand.is_empty());
    assert!(g.on_battlefield(land));
    assert!(g.on_battlefield(swarm));
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
    settle(&mut g);
    assert_eq!(tokens(&g, p).len(), 1);
}

#[test]
fn emergent_shuffles_after_the_opponents_public_choice_then_casts_the_rest_in_either_order() {
    let p = Player::P1;
    for count in 0..=3 {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Emergent Ultimatum", Zone::Hand);
        let cards =
            ["Shock", "Hill Giant", "Bear Cub"].map(|name| put(&mut g, p, name, Zone::Library));
        let twin = put(&mut g, p, "Shock", Zone::Library);
        let multi = put(&mut g, p, "Lore Drakkis", Zone::Library);
        let blank = put(&mut g, p, "Gingerbrute", Zone::Library);
        let other = put(&mut g, p.other(), "Bear Cub", Zone::Library);
        let unrelated = put(&mut g, p, "Bear Cub", Zone::Exile);
        cast(&mut g, spell, None);
        g.state.players[p.index()].mana = [0; 6];
        resolve(&mut g);
        for card in [multi, blank, other, unrelated] {
            reject(&mut g, Action::ChooseSearch { card });
        }
        for &card in &cards[..count] {
            act(&mut g, Action::ChooseSearch { card });
            reject(&mut g, Action::ChooseSearch { card: twin });
            let view = g.observe(p.other());
            assert!(view.search_choice.is_none() && view.zone_reveals.is_empty());
        }
        let mut expected = g.state.players[p.index()].library.clone();
        let mut rng = g.state.rng;
        expected.retain(|c| !cards[..count].contains(c));
        branch(&mut g, Action::FinishSearch);
        if count > 0 {
            assert_eq!(g.actor(), Some(p.other()));
            assert_eq!(g.state.rng, rng);
            assert_eq!(g.object_view(spell).zone, Zone::Stack);
            reject(&mut g, Action::FinishEffectChoice);
            let invalid = pick(&g, unrelated);
            reject(&mut g, invalid);
            for who in [p, p.other()] {
                assert_eq!(
                    g.observe(who).effect_choice.unwrap().candidates,
                    cards[..count]
                        .iter()
                        .map(|&c| g.object_ref(c))
                        .collect::<Vec<_>>()
                );
            }
            let discard = pick(&g, cards[0]);
            branch(&mut g, discard);
            expected.push(cards[0]);
        }
        rng.shuffle(&mut expected);
        assert_eq!(g.state.rng, rng);
        assert_eq!(g.state.players[p.index()].library, expected);
        if count > 1 {
            assert_eq!(g.actor(), Some(p));
            reject(&mut g, Action::Pass);
            for id in [cards[0], unrelated] {
                let invalid = free(&g, id);
                reject(&mut g, invalid);
            }
            if count == 3 {
                for order in [[cards[1], cards[2]], [cards[2], cards[1]]] {
                    let mut child = g.clone();
                    for id in order {
                        let action = free(&child, id);
                        act(&mut child, action);
                        pay(&mut child);
                        let top = child.state.stack.last().unwrap();
                        assert_eq!(top.source.unwrap().id, id);
                        assert_eq!(top.cast.unwrap().payment, [0; 6]);
                    }
                    finish_casts(&mut child);
                    assert_eq!(child.object_view(spell).zone, Zone::Exile);
                    settle(&mut child);
                    for id in order {
                        assert!(child.on_battlefield(id));
                    }
                }
            }
            act(&mut g, Action::FinishResolutionCasts);
        }
        settle(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Exile);
        assert_eq!(g.object_view(cards[0]).zone, Zone::Library);
        for &id in cards[..count].iter().skip(1) {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
    }
}

#[test]
fn inspired_allows_one_player_twice_and_draws_only_if_something_remains_legal() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Inspired Ultimatum", Zone::Hand);
    let enemy = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(enemy));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    let mut same = g.clone();
    act(
        &mut same,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay(&mut same);
    settle(&mut same);
    assert_eq!(same.state.players[q.index()].life_gained_this_turn, 5);
    assert_eq!(same.state.players[q.index()].life_lost_this_turn, 5);
    assert_eq!(same.hand_count(p), 5);
    for victim in [enemy, own] {
        let mut child = g.clone();
        act(&mut child, target(victim));
        pay(&mut child);
        let mut stale = child.clone();
        stale.move_object(victim, Zone::Hand);
        settle(&mut stale);
        assert_eq!(stale.state.players[q.index()].life_gained_this_turn, 5);
        assert_eq!(stale.state.players[p.index()].cards_drawn_this_turn, 5);
        let mut protected = child.clone();
        let ward = put(&mut protected, q, "Surge of Salvation", Zone::Hand);
        act(&mut protected, Action::Pass);
        cast(&mut protected, ward, None);
        settle(&mut protected);
        assert_eq!(protected.state.players[q.index()].life_gained_this_turn, 0);
        assert_eq!(
            protected.state.players[p.index()].cards_drawn_this_turn,
            if victim == enemy { 0 } else { 5 }
        );
        assert_eq!(protected.on_battlefield(victim), victim == enemy);
        settle(&mut child);
        assert_eq!(child.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(child.hand_count(p), 5);
        assert_eq!(child.state.players[q.index()].life, 25);
    }
}

#[test]
fn ruinous_destroys_only_opposing_nonlands_and_respects_indestructible() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let indestructible = put(&mut g, q, "Darksteel Colossus", Zone::Battlefield);
    let land = put(&mut g, q, "Treasure Vault", Zone::Battlefield);
    let victim = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let enchantment = put(&mut g, q, "Phyrexian Arena", Zone::Battlefield);
    let artifact = put(&mut g, q, "Short Bow", Zone::Battlefield);
    let walker = put(&mut g, q, "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    let spell = put(&mut g, p, "Ruinous Ultimatum", Zone::Hand);
    cast(&mut g, spell, None);
    let mut lands = g.clone();
    let ashaya = put(&mut lands, q, "Ashaya, Soul of the Wild", Zone::Battlefield);
    settle(&mut lands);
    assert!(lands.on_battlefield(victim));
    assert!(lands.on_battlefield(ashaya));
    assert!(!lands.on_battlefield(enchantment));
    settle(&mut g);
    for permanent in [mine, indestructible, land] {
        assert!(g.on_battlefield(permanent));
    }
    for dead in [victim, enchantment, artifact, walker] {
        assert_eq!(g.object_view(dead).zone, Zone::Graveyard);
    }
}
