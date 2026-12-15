use super::*;

#[test]
fn each_pair_of_hybrid_symbols_accepts_all_three_exact_payments() {
    let p = Player::P0;
    for (name, generic, left, right, body) in [
        ("Boneyard Lurker", 2, 2, 4, (4, 4)),
        ("Lore Drakkis", 0, 1, 3, (2, 3)),
        ("Necropanther", 2, 0, 2, (3, 3)),
        ("Regal Leosaur", 1, 3, 0, (2, 2)),
        ("Trumpeting Gnarr", 3, 4, 1, (3, 3)),
    ] {
        let mut seed = scenario(p);
        let host = put(&mut seed, p, "Bear Cub", Zone::Battlefield);
        let card = put(&mut seed, p, name, Zone::Hand);
        let routes: Vec<_> = seed
            .legal_actions()
            .into_iter()
            .filter(|action| matches!(action,Action::AnnounceMutate{card:id,..} if *id==card))
            .collect();
        assert_eq!(routes.len(), 3, "{name}");
        let bogus = mutate_action(&seed, card, generic + 2, [0; 6]);
        reject(&mut seed, bogus);
        for i in 0..=2 {
            let mut g = seed.clone();
            let mut colored = [0; 6];
            colored[left] = i;
            colored[right] = 2 - i;
            assert!(routes.contains(&mutate_action(&g, card, generic, colored)));
            g.state.players[p.index()].mana = colored;
            g.state.players[p.index()].mana[5] = generic;
            mutate(&mut g, card, host, generic, colored, true);
            settle(&mut g);
            assert_eq!(g.state.players[p.index()].mana, [0; 6]);
            assert_eq!(stats(&g, host), body);
        }
    }
}

#[test]
fn the_three_graveyard_mutators_recheck_distinct_filters_and_card_identity() {
    let p = Player::P1;
    for (name, generic, cost, legal, illegal, destination) in [
        (
            "Boneyard Lurker",
            2,
            [0, 0, 1, 0, 1, 0],
            ["Island", "Doubling Season"],
            ["Shock", "Divination"],
            Zone::Hand,
        ),
        (
            "Lore Drakkis",
            0,
            [0, 1, 0, 1, 0, 0],
            ["Shock", "Divination"],
            ["Island", "Bear Cub"],
            Zone::Hand,
        ),
        (
            "Necropanther",
            2,
            [1, 0, 1, 0, 0, 0],
            ["Glowstone Recluse", "Bear Cub"],
            ["Gemrazer", "Shock"],
            Zone::Battlefield,
        ),
    ] {
        let mut g = scenario(p);
        let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let part = put(&mut g, p, name, Zone::Hand);
        let targets = legal.map(|card| put(&mut g, p, card, Zone::Graveyard));
        let excluded = illegal.map(|card| put(&mut g, p, card, Zone::Graveyard));
        let opposing = put(&mut g, p.other(), legal[0], Zone::Graveyard);
        mutate(&mut g, part, body, generic, cost, true);
        reject(&mut g, Action::FinishTargets);
        for bad in [opposing, excluded[0], excluded[1]] {
            reject(&mut g, target(bad));
        }
        for id in targets {
            let mut child = g.clone();
            aim(&mut child, Target::Card(id));
            let mut stale = child.clone();
            stale.move_object(id, Zone::Exile);
            stale.move_object(id, Zone::Graveyard);
            settle(&mut stale);
            assert_eq!(stale.object_view(id).zone, Zone::Graveyard);
            settle(&mut child);
            assert_eq!(child.object_view(id).zone, destination);
            if destination == Zone::Battlefield {
                assert!(!child.object_view(id).tapped);
                assert!(child.state.objects[id as usize].summoning_sick);
            }
        }
    }
}

#[test]
fn leosaur_bonuses_are_frozen_on_other_friendly_creatures_at_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let cat = put(&mut g, p, "Regal Leosaur", Zone::Hand);
    mutate(&mut g, cat, body, 1, [1, 0, 0, 1, 0, 0], false);
    let early = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    settle(&mut g);
    let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for id in [body, enemy, late] {
        assert_eq!(stats(&g, id), (2, 2));
    }
    for id in [ally, early] {
        assert_eq!(stats(&g, id), (4, 3));
    }
    g.finish_cleanup();
    assert_eq!(stats(&g, ally), (2, 2));
}

#[test]
fn gnarr_creates_a_beast_on_each_merge_but_none_on_normal_entry() {
    let p = Player::P1;
    let mut g = scenario(p);
    let body = put(&mut g, p, "Trumpeting Gnarr", Zone::Hand);
    cast(&mut g, body, None);
    settle(&mut g);
    assert!(tokens(&g, p).is_empty());
    for count in 1..=2 {
        let part = put(&mut g, p, "Parcelbeast", Zone::Hand);
        mutate(&mut g, part, body, 0, [0, 1, 0, 0, 1, 0], true);
        settle(&mut g);
        let beasts = tokens(&g, p);
        assert_eq!(beasts.len(), count);
        for beast in beasts {
            assert!(beast.has_subtype("Beast"));
            assert_eq!(beast.colors, 16);
            assert!(!beast.tapped);
            assert_eq!(stats(&g, beast.id), (3, 3));
        }
    }
}
