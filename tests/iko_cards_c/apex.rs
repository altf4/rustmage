use super::*;

#[test]
fn brokkos_casts_again_only_by_mutating_from_the_graveyard() {
    let p = Player::P1;
    let mut g = scenario(p);
    let card = put(&mut g, p, "Brokkos, Apex of Forever", Zone::Graveyard);
    let other = put(&mut g, p, "Migratory Greathorn", Zone::Graveyard);
    let cost = [0, 1, 0, 0, 2, 0];
    assert!(
        !g.legal_actions()
            .contains(&mutate_action(&g, card, 2, cost))
    );
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    reject(&mut g, Action::AnnounceCast { card });
    let invalid = mutate_action(&g, other, 2, [0, 0, 0, 0, 1, 0]);
    reject(&mut g, invalid);
    mutate(&mut g, card, host, 2, cost, true);
    assert!(g.keywords(host).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&g, host), (6, 6));
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, sweep, None);
    resolve(&mut g);
    let order = g.observe(p).merge_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Graveyard);
    let first = *order.components.iter().find(|o| o.card == card).unwrap();
    branch(&mut g, Action::ChooseMergeOrder { first });
    settle(&mut g);
    for id in [host, card] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let next = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let action = mutate_action(&g, card, 2, [0, 0, 1, 0, 2, 0]);
    branch(&mut g, action);
    aim(&mut g, Target::Card(next));
    pay(&mut g);
    assert_eq!(
        g.state.stack.last().unwrap().cast.unwrap().origin,
        Zone::Graveyard
    );
    let response = put(&mut g, p, "Unsummon", Zone::Hand);
    cast(&mut g, response, Some(Target::Card(next)));
    settle(&mut g);
    assert!(g.on_battlefield(card));
    assert_eq!(g.mutation_count(g.object_ref(card)), 0);
    assert_eq!(g.object_view(next).zone, Zone::Hand);
}

#[test]
fn illuna_exiles_through_one_nonland_permanent_then_makes_the_destination_public() {
    let p = Player::P0;
    for hit in [true, false] {
        let mut g = scenario(p);
        let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let part = put(&mut g, p, "Illuna, Apex of Wishes", Zone::Hand);
        let stop = put(&mut g, p, "Island", Zone::Library);
        let entry = hit.then(|| put(&mut g, p, "Honey Mammoth", Zone::Library));
        let miss = put(&mut g, p, "Divination", Zone::Library);
        let land = put(&mut g, p, "Evolving Wilds", Zone::Library);
        let cost = if hit {
            [0, 2, 0, 1, 0, 0]
        } else {
            [0, 2, 0, 0, 1, 0]
        };
        mutate(&mut g, part, host, 3, cost, true);
        assert_eq!(stats(&g, host), (6, 6));
        assert!(
            g.keywords(host)
                .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
        );
        resolve(&mut g);
        for id in [land, miss] {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
        }
        if let Some(id) = entry {
            assert_eq!(g.object_view(id).zone, Zone::Exile);
            assert_eq!(g.top_library_card(p), Some(stop));
            for accept in [true, false] {
                let mut child = g.clone();
                branch(&mut child, Action::ChooseOptional { accept });
                settle(&mut child);
                assert_eq!(
                    child.object_view(id).zone,
                    if accept {
                        Zone::Hand
                    } else {
                        Zone::Battlefield
                    }
                );
                assert_eq!(
                    child
                        .observe(p.other())
                        .known_hand
                        .contains(&child.object_ref(id)),
                    accept
                );
                assert_eq!(
                    child.state.players[p.index()].life_gained_this_turn,
                    if accept { 0 } else { 4 }
                );
            }
        } else {
            settle(&mut g);
            assert_eq!(g.top_library_card(p), None);
            assert_eq!(g.object_view(stop).zone, Zone::Exile);
        }
    }
}

#[test]
fn illunas_unattached_aura_can_go_to_hand_or_remain_in_exile() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Aegis Turtle", Zone::Battlefield);
    let apex = put(&mut g, p, "Illuna, Apex of Wishes", Zone::Hand);
    let aura = put(&mut g, p, "Mightstone's Animation", Zone::Library);
    mutate(&mut g, apex, host, 3, [0, 2, 0, 1, 0, 0], true);
    resolve(&mut g);
    let exiled = g.object_ref(aura);
    let mut hand = g.clone();
    branch(&mut hand, Action::ChooseOptional { accept: true });
    settle(&mut hand);
    assert_eq!(hand.object_view(aura).zone, Zone::Hand);
    assert!(
        hand.observe(p.other())
            .known_hand
            .contains(&hand.object_ref(aura))
    );

    // The Ikoria release notes cover an Aura with no legal attachment.
    // Choosing entry leaves it in its original exile incarnation (CR 303.4g).
    branch(&mut g, Action::ChooseOptional { accept: false });
    settle(&mut g);
    assert_eq!(g.object_view(aura).zone, Zone::Exile);
    assert_eq!(g.object_ref(aura), exiled);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 0);
}

#[test]
fn nethroi_can_take_zero_or_many_and_rechecks_the_surviving_total() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Nethroi, Apex of Death", Zone::Hand);
    for _ in 0..7 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let variable = put(&mut g, p, "Ashaya, Soul of the Wild", Zone::Graveyard);
    let fixed = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let zeros = [0; 2].map(|_| put(&mut g, p, "Brokers Initiate", Zone::Graveyard));
    let excess = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    let wrong = put(&mut g, p, "Island", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    mutate(&mut g, part, host, 4, [1, 0, 2, 0, 0, 0], true);
    assert!(
        g.keywords(host)
            .contains(Keywords::DEATHTOUCH.union(Keywords::LIFELINK))
    );
    assert_eq!(stats(&g, host), (5, 5));
    let mut none = g.clone();
    act(&mut none, Action::FinishTargets);
    settle(&mut none);
    assert_eq!(none.object_view(fixed).zone, Zone::Graveyard);
    for id in [foreign, wrong] {
        reject(&mut g, target(id));
    }
    let group = [variable, fixed, zeros[0], zeros[1]];
    for id in group {
        act(&mut g, target(id));
    }
    for id in [excess, zeros[0]] {
        reject(&mut g, target(id));
    }
    branch(&mut g, Action::FinishTargets);
    let mut over = g.clone();
    put(&mut over, p, "Forest", Zone::Battlefield);
    assert_eq!(over.stats(variable).power, 8);
    let mut reduced = over.clone();
    reduced.move_object(fixed, Zone::Exile);
    reduced.move_object(fixed, Zone::Graveyard);
    for child in [&mut g, &mut over, &mut reduced] {
        settle(child);
    }
    for id in group {
        assert!(g.on_battlefield(id));
        assert_eq!(over.object_view(id).zone, Zone::Graveyard);
        assert_eq!(reduced.on_battlefield(id), id != fixed);
    }
}

#[test]
fn snapdax_combines_inherited_lifelink_with_separate_life_gain_and_double_strike() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    let part = put(&mut g, p, "Snapdax, Apex of the Hunt", Zone::Hand);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 6);
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    mutate(&mut g, part, host, 2, [2, 0, 1, 0, 0, 0], true);
    assert_eq!(stats(&g, host), (3, 5));
    assert!(
        g.keywords(host)
            .contains(Keywords::DOUBLE_STRIKE.union(Keywords::LIFELINK))
    );
    for id in [host, land] {
        reject(&mut g, target(id));
    }
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    let mut planeswalker = g.clone();
    aim(&mut planeswalker, Target::Card(walker));
    settle(&mut planeswalker);
    assert_eq!(planeswalker.counter_count(walker, CounterKind::Loyalty), 2);
    assert_eq!(
        planeswalker.state.players[p.index()].life_gained_this_turn,
        8
    );
    aim(&mut g, Target::Card(foe));
    let mut fizzled = g.clone();
    fizzled.move_object(foe, Zone::Hand);
    settle(&mut fizzled);
    assert_eq!(fizzled.state.players[p.index()].life_gained_this_turn, 0);
    let mut shield = g.clone();
    shield.add_counter(foe, CounterKind::Shield, 1);
    settle(&mut shield);
    assert!(shield.on_battlefield(foe));
    assert_eq!(shield.counter_count(foe, CounterKind::Shield), 0);
    assert_eq!(shield.state.players[p.index()].life_gained_this_turn, 4);
    settle(&mut g);
    assert_eq!(g.object_view(foe).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life_gained_this_turn, 8);
    attack(&mut g, &[host]);
    resolve(&mut g);
    act(&mut g, Action::FinishBlockers);
    resolve(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 17);
    resolve(&mut g);
    assert_eq!(g.state.players[p.other().index()].life, 14);
    assert_eq!(g.state.players[p.index()].life_gained_this_turn, 14);
}

#[test]
fn vadrok_requires_a_legal_target_then_offers_a_free_cast_with_normal_destination() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Vadrok, Apex of Thunder", Zone::Hand);
    let spell = put(&mut g, p, "Divination", Zone::Graveyard);
    let land = put(&mut g, p, "Forest", Zone::Graveyard);
    let four = put(&mut g, p, "Day of Judgment", Zone::Graveyard);
    let creature = put(&mut g, p, "Gingerbrute", Zone::Graveyard);
    let enemy = put(&mut g, p.other(), "Shock", Zone::Graveyard);
    mutate(&mut g, part, host, 1, [0, 1, 0, 2, 0, 0], true);
    assert_eq!(stats(&g, host), (3, 3));
    assert!(
        g.keywords(host)
            .contains(Keywords::FLYING.union(Keywords::FIRST_STRIKE))
    );
    reject(&mut g, Action::FinishTargets);
    for id in [four, creature, enemy] {
        reject(&mut g, target(id));
    }
    let mut blank = g.clone();
    aim(&mut blank, Target::Card(land));
    resolve(&mut blank);
    let invalid = free(&blank, land);
    reject(&mut blank, invalid);
    act(&mut blank, Action::FinishResolutionCasts);
    assert_eq!(blank.object_view(land).zone, Zone::Graveyard);
    aim(&mut g, Target::Card(spell));
    let mut stale = g.clone();
    stale.move_object(spell, Zone::Exile);
    stale.move_object(spell, Zone::Graveyard);
    settle(&mut stale);
    assert_eq!(stale.hand_count(p), 0);
    g.state.players[p.index()].mana = [0; 6];
    resolve(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::FinishResolutionCasts);
    assert_eq!(decline.object_view(spell).zone, Zone::Graveyard);
    let action = free(&g, spell);
    branch(&mut g, action);
    pay(&mut g);
    finish_casts(&mut g);
    let receipt = g.state.stack.last().unwrap().cast.unwrap();
    assert_eq!(
        (receipt.method, receipt.origin, receipt.payment),
        (CastMethod::Free, Zone::Graveyard, [0; 6])
    );
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}

#[test]
fn vadrok_never_waives_a_mandatory_additional_cost() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Vadrok, Apex of Thunder", Zone::Hand);
    let spell = put(&mut g, p, "Demand Answers", Zone::Graveyard);
    mutate(&mut g, part, host, 1, [1, 0, 0, 2, 0, 0], false);
    aim(&mut g, Target::Card(spell));
    let mut blocked = g.clone();
    resolve(&mut blocked);
    let cast = free(&g, spell);
    reject(&mut blocked, free(&g, spell));
    let fuel = put(&mut g, p, "Short Bow", Zone::Battlefield);
    let object = g.object_ref(fuel);
    resolve(&mut g);
    act(&mut g, cast);
    act(&mut g, Action::ChooseAdditionalCost { object });
    if matches!(g.state.pending, Pending::CastCosts { .. }) {
        choose(&mut g, |action| {
            matches!(action, Action::ChooseCastCost { .. })
        });
    }
    pay(&mut g);
    finish_casts(&mut g);
    assert_eq!(g.object_view(fuel).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
}
