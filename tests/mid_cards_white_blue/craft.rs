use super::*;
#[test]
fn bereaved_survivor_returns_a_small_creature_attacking() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Bereaved Survivor", Zone::Battlefield);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let large = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    g.move_object(foe, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(source).card.name(), "Bereaved Survivor");
    g.move_object(own, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(source).card.name(), "Dauntless Avenger");
    attack(&mut g, source);
    for card in [large, foe] {
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(card),
            },
        );
    }
    trigger_target(&mut g, Target::Card(own));
    settle(&mut g);
    assert_eq!(g.object_view(own).zone, Zone::Battlefield);
    assert!(g.object_view(own).tapped);
    assert!(g.state.attackers.iter().any(|d| d.card == own));
}
#[test]
fn mysterious_tome_alternates_draw_and_tap_with_a_live_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let book = put(&mut g, p, "Mysterious Tome", Zone::Battlefield);
    let land = put(&mut g, p, "Forest", Zone::Battlefield);
    let target = put(&mut g, p.other(), "Goldvein Pick", Zone::Battlefield);
    act(&mut g, activate(book, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    assert!(g.object_view(book).tapped);
    assert_eq!(g.object_view(book).card.name(), "Chilling Chronicle");
    g.untap_active_player();
    g.begin_step(Step::Main1);
    act(&mut g, activate(book, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(land),
        },
    );
    target_card(&mut g, target);
    pay(&mut g);
    let mut gone = g.clone();
    gone.move_object(target, Zone::Hand);
    settle(&mut gone);
    assert_eq!(gone.object_view(book).card.name(), "Chilling Chronicle");
    settle(&mut g);
    assert!(g.object_view(target).tapped);
    assert_eq!(g.object_view(book).card.name(), "Mysterious Tome");
}
#[test]
fn larder_zombie_and_skaab_wrangler_tap_three_distinct_creatures() {
    let p = Player::P0;
    for name in ["Larder Zombie", "Skaab Wrangler"] {
        let mut g = scenario(p);
        let source = put(&mut g, p, name, Zone::Battlefield);
        g.state.objects[source as usize].summoning_sick = true;
        let b = put(&mut g, p, "Bear Cub", Zone::Battlefield);
        let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let gear = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
        reject(&mut g, activate(source, 0));
        let c = put(&mut g, p, "Goldhound", Zone::Battlefield);
        act(&mut g, activate(source, 0));
        if name == "Skaab Wrangler" {
            target_card(&mut g, foe);
        }
        for id in [gear, foe] {
            let object = g.object_ref(id);
            reject(&mut g, Action::ChooseAdditionalCost { object });
        }
        for id in [b, source, c] {
            let object = g.object_ref(id);
            act(&mut g, Action::ChooseAdditionalCost { object });
            if id == b {
                reject(&mut g, Action::ChooseAdditionalCost { object });
            }
        }
        pay(&mut g);
        for id in [b, source, c] {
            assert!(g.object_view(id).tapped);
        }
        resolve_top(&mut g);
        if name == "Larder Zombie" {
            assert!(g.keywords(source).contains(Keywords::DEFENDER));
            let top = *g.state.players[0].library.last().unwrap();
            act(
                &mut g,
                Action::ArrangeLibrary {
                    card: top,
                    destination: LibraryDestination::Graveyard,
                },
            );
            assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        } else {
            assert!(g.object_view(foe).tapped);
        }
        settle(&mut g);
    }
}
#[test]
fn thraben_exorcism_includes_a_kindred_spirit_and_any_enchantment() {
    let p = Player::P0;
    for name in [
        "Firdoch Core",
        "Beloved Beggar",
        "Borrowed Time",
        "Patrician Geist",
    ] {
        let mut g = scenario(p);
        let invalid = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let target = put(&mut g, p, name, Zone::Battlefield);
        let spell = put(&mut g, p, "Thraben Exorcism", Zone::Hand);
        act(&mut g, Action::AnnounceCast { card: spell });
        reject(
            &mut g,
            Action::ChooseTarget {
                target: Target::Card(invalid),
            },
        );
        target_card(&mut g, target);
        pay(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(target).zone, Zone::Exile);
    }
}
#[test]
fn sunset_revelry_compares_each_resource_independently() {
    let p = Player::P1;
    for mask in 0..8 {
        let mut g = scenario(p);
        if mask & 1 != 0 {
            g.state.players[0].life += 1;
        }
        if mask & 2 != 0 {
            put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        }
        if mask & 4 != 0 {
            put(&mut g, p.other(), "Island", Zone::Hand);
        }
        let start = g.state.players[1].life;
        let spell = put(&mut g, p, "Sunset Revelry", Zone::Hand);
        cast(&mut g, spell, None);
        settle(&mut g);
        assert_eq!(
            g.state.players[1].life,
            start + if mask & 1 != 0 { 4 } else { 0 }
        );
        assert_eq!(
            tokens(&g, p, Card(5254)).len(),
            if mask & 2 != 0 { 2 } else { 0 }
        );
        assert_eq!(
            g.state.players[1].cards_drawn_this_turn,
            u64::from(mask & 4 != 0)
        );
    }
}
#[test]
fn search_party_captain_and_vanquish_reduce_only_generic_mana() {
    let p = Player::P0;
    let mut g = scenario(p);
    let first = put(&mut g, p, "Goldhound", Zone::Battlefield);
    let second = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let captain = put(&mut g, p, "Search Party Captain", Zone::Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: captain });
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [first, second] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    g.move_object(first, Zone::Graveyard);
    g.begin_step(Step::Main2);
    cast(&mut g, captain, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 1);
    let mut g = scenario(p);
    let board: Vec<_> = (0..6)
        .map(|i| {
            put(
                &mut g,
                if i % 2 == 0 { p } else { p.other() },
                "Bear Cub",
                Zone::Battlefield,
            )
        })
        .collect();
    let gear = put(&mut g, p, "Goldvein Pick", Zone::Battlefield);
    let wrath = put(&mut g, p, "Vanquish the Horde", Zone::Hand);
    g.state.players[0].mana = [1, 0, 0, 0, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: wrath });
    g.state.players[0].mana = [2, 0, 0, 0, 0, 0];
    cast(&mut g, wrath, None);
    settle(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    for id in board {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    assert_eq!(g.object_view(gear).zone, Zone::Battlefield);
}
#[test]
fn patrician_geist_enhances_other_spirits_and_discount_only_graveyard_spells() {
    let p = Player::P0;
    let mut g = scenario(p);
    let geist = put(&mut g, p, "Patrician Geist", Zone::Battlefield);
    let friendly = put(&mut g, p, "Shipwreck Sifters", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Shipwreck Sifters", Zone::Battlefield);
    assert_eq!(stats(&g, friendly), (2, 3));
    assert_eq!(stats(&g, enemy), (1, 2));
    assert_eq!(stats(&g, geist), (2, 2));
    assert!(g.keywords(geist).contains(Keywords::FLYING));
    let spell = put(&mut g, p, "Otherworldly Gaze", Zone::Graveyard);
    let hand = put(&mut g, p, "Dissipate", Zone::Hand);
    g.state.players[0].mana = [0, 1, 0, 0, 0, 0];
    let mut removed = g.clone();
    removed.move_object(geist, Zone::Hand);
    reject(&mut removed, Action::AnnounceFlashback { card: spell });
    assert_eq!(stats(&removed, friendly), (1, 2));
    act(&mut g, Action::AnnounceFlashback { card: spell });
    pay(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    g.state.players[0].mana = [0, 2, 0, 0, 0, 0];
    reject(&mut g, Action::AnnounceCast { card: hand });
}
#[test]
fn poppet_stitcher_and_factory_change_the_live_abilities_and_sizes_of_tokens() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Poppet Stitcher", Zone::Battlefield);
    let body = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    for _ in 0..3 {
        let blessing = put(&mut g, p, "Blessed Defiance", Zone::Hand);
        cast(&mut g, blessing, Some(Target::Card(body)));
        settle(&mut g);
    }
    let zombies = tokens(&g, p, Card(8111));
    assert_eq!(zombies.len(), 3);
    for &z in &zombies {
        assert!(g.keywords(z).contains(Keywords::DECAYED));
        assert_eq!(stats(&g, z), (2, 2));
    }
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let mut fewer = g.clone();
    fewer.move_object(zombies[0], Zone::Graveyard);
    settle(&mut fewer);
    assert_eq!(fewer.object_view(source).card.name(), "Poppet Stitcher");
    resolve_top(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(source).card.name(), "Poppet Factory");
    for &z in &zombies {
        assert!(!g.keywords(z).contains(Keywords::DECAYED));
        assert_eq!(stats(&g, z), (3, 3));
    }
    g.add_counter(zombies[0], CounterKind::PlusOne, 1);
    assert_eq!(stats(&g, zombies[0]), (4, 4));
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    resolve_top(&mut g);
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.object_view(source).card.name(), "Poppet Stitcher");
    assert!(g.keywords(zombies[0]).contains(Keywords::DECAYED));
    assert_eq!(stats(&g, zombies[0]), (3, 3));
}
#[test]
fn sludge_monster_slimes_other_creatures_but_spares_horrors() {
    let p = Player::P0;
    let mut g = scenario(p);
    let other = put(&mut g, p.other(), "Stormrider Spirit", Zone::Battlefield);
    let horror = put(&mut g, p.other(), "Cruel Witness", Zone::Battlefield);
    let source = put(&mut g, p, "Sludge Monster", Zone::Hand);
    cast(&mut g, source, None);
    resolve_top(&mut g);
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(source),
        },
    );
    target_card(&mut g, other);
    settle(&mut g);
    assert_eq!(g.counter_count(other, CounterKind::Slime), 1);
    assert_eq!(stats(&g, other), (2, 2));
    assert!(!g.keywords(other).contains(Keywords::FLYING));
    g.state.objects[source as usize].summoning_sick = false;
    attack(&mut g, source);
    trigger_target(&mut g, Target::Card(horror));
    settle(&mut g);
    assert_eq!(g.counter_count(horror, CounterKind::Slime), 1);
    assert!(g.keywords(horror).contains(Keywords::FLYING));
    g.move_object(source, Zone::Hand);
    assert_eq!(stats(&g, other), (3, 3));
    assert!(g.keywords(other).contains(Keywords::FLYING));
    assert_eq!(g.counter_count(other, CounterKind::Slime), 1);
}
