use super::*;

#[test]
fn statue_adds_colored_mana_and_an_omen_then_untaps_transforms_and_supplies_its_first_main() {
    let p = Player::P0;
    let mut g = scenario(p);
    let statue = put(&mut g, p, "Foreboding Statue", Zone::Battlefield);
    let original = g.object_ref(statue);
    for i in 0..3 {
        g.state.objects[statue as usize].tapped = false;
        let mut color = [0; 6];
        color[i] = 1;
        let previous = g.state.players[p.index()].mana[i];
        act(
            &mut g,
            Action::ActivateMana {
                card: statue,
                ability: 0,
                payment: [0; 6],
                counter_payment: Counters::default(),
                production: color,
            },
        );
        assert_eq!(g.counter_count(statue, CounterKind::Omen), i as u64 + 1);
        assert_eq!(g.state.players[p.index()].mana[i], previous + 1);
        g.begin_step(Step::End);
        g.prepare_triggers();
        if i < 2 {
            assert!(g.state.stack.is_empty());
        }
        settle(&mut g);
    }
    assert_eq!(g.object_ref(statue), original);
    let back = g.object_view(statue);
    assert_eq!(
        (back.card.name(), back.power, back.toughness, back.tapped),
        ("Forsaken Thresher", 5, 5, false)
    );
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    pair(&mut g);
    let mut green = [0; 6];
    green[4] = 1;
    let before = g.state.players[p.index()].mana[4];
    act(&mut g, Action::ChooseMana { production: green });
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana[4], before + 1);
}

#[test]
fn the_estate_pays_life_only_for_vampire_mana_and_uses_all_controlled_vampires_for_blood() {
    let p = Player::P1;
    let mut g = scenario(p);
    let land = put(&mut g, p, "Voldaren Estate", Zone::Battlefield);
    let vampire = put(&mut g, p, "Vampire Spawn", Zone::Hand);
    let normal = put(&mut g, p, "Mindleech Ghoul", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
    let mut unrestricted = g.clone();
    act(
        &mut unrestricted,
        Action::ActivateMana {
            card: land,
            ability: 0,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 0, 0, 0, 1],
        },
    );
    assert_eq!(unrestricted.state.players[p.index()].mana[5], 3);
    assert_eq!(unrestricted.state.players[p.index()].life, 20);
    act(
        &mut g,
        Action::ActivateMana {
            card: land,
            ability: 1,
            payment: [0; 6],
            counter_payment: Counters::default(),
            production: [0, 0, 1, 0, 0, 0],
        },
    );
    assert_eq!(g.state.players[p.index()].life, 19);
    assert!(
        g.legal_actions().iter().all(
            |a| !matches!(a,Action::Cast{card,..}|Action::AnnounceCast{card} if *card==normal)
        )
    );
    cast(&mut g, vampire, None);
    settle(&mut g);
    put(&mut g, p, "Vampire Nighthawk", Zone::Battlefield);
    put(&mut g, p.other(), "Vampire Spawn", Zone::Battlefield);
    g.state.objects[land as usize].tapped = false;
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 3];
    start(&mut g, land, 2);
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    assert_eq!(tokens(&g, p, "Blood").len(), 1);
}

#[test]
fn skull_skaab_only_rewards_nontoken_exploitation_and_torens_gives_the_soldier_training() {
    let p = Player::P1;
    for token in [false, true] {
        let mut g = scenario(p);
        let victim = if token {
            g.create_token_batch_capture(p, Card::from_catalogue_id(5258), 1, false, None, true)[0]
                .card
        } else {
            put(&mut g, p, "Hill Giant", Zone::Battlefield)
        };
        let skaab = cast_hand(&mut g, p, "Skull Skaab");
        pair(&mut g);
        pair(&mut g);
        let object = g.object_ref(victim);
        act(&mut g, Action::Sacrifice { object });
        settle(&mut g);
        assert_eq!(tokens(&g, p, "Zombie").len(), usize::from(!token));
        assert!(g.on_battlefield(skaab));
    }
    let mut g = scenario(p);
    let torens = put(&mut g, p, "Torens, Fist of the Angels", Zone::Battlefield);
    let giant = cast_hand(&mut g, p, "Hill Giant");
    settle(&mut g);
    let soldiers = tokens(&g, p, "Soldier");
    assert_eq!(soldiers.len(), 1);
    let soldier = soldiers[0];
    for id in [giant, soldier] {
        g.state.objects[id as usize].summoning_sick = false;
    }
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    for card in [torens, giant, soldier] {
        act(&mut g, Action::Attack { card });
    }
    act(&mut g, Action::FinishAttackers);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(g.counter_count(torens, CounterKind::PlusOne), 1);
    assert_eq!(g.counter_count(soldier, CounterKind::PlusOne), 1);
}

#[test]
fn spider_counts_its_own_sacrifice_and_milled_creature_and_servitor_makes_blood() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spider = put(&mut g, p, "Vilespawn Spider", Zone::Battlefield);
    assert!(g.keywords(spider).contains(Keywords::REACH));
    let milled = put(&mut g, p, "Hill Giant", Zone::Library);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(g.object_view(milled).zone, Zone::Graveyard);
    reject(
        &mut g,
        Action::AnnounceActivate {
            card: spider,
            ability: 0,
            counter_payment: Counters::default(),
        },
    );
    g.begin_step(Step::Main1);
    g.prepare_triggers();
    g.state.players[p.index()].mana = [0, 1, 0, 0, 1, 4];
    start(&mut g, spider, 0);
    pay(&mut g);
    assert_eq!(g.object_view(spider).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(tokens(&g, p, "Insect").len(), 2);
    g.state.players[p.index()].mana[5] = 3;
    cast_hand(&mut g, p, "Blood Servitor");
    settle(&mut g);
    assert_eq!(tokens(&g, p, "Blood").len(), 1);
}

#[test]
fn wandering_mind_looks_at_six_and_bottoms_only_the_other_looked_cards() {
    let p = Player::P1;
    let mut g = scenario(p);
    let outside = put(&mut g, p, "Divination", Zone::Library);
    let looked: Vec<_> = ["Forest", "Hill Giant", "Island", "Plains", "Shock", "Swamp"]
        .into_iter()
        .map(|s| put(&mut g, p, s, Zone::Library))
        .collect();
    let mind = cast_hand(&mut g, p, "Wandering Mind");
    pair(&mut g);
    pair(&mut g);
    assert!(g.keywords(mind).contains(Keywords::FLYING));
    for card in [outside, looked[0], looked[1]] {
        reject(&mut g, Action::SelectLibrary { card });
    }
    let mut skip = g.clone();
    act(&mut skip, Action::FinishLibrarySelection);
    settle(&mut skip);
    assert_eq!(skip.top_library_card(p), Some(outside));
    act(&mut g, Action::SelectLibrary { card: looked[4] });
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.object_view(looked[4]).zone, Zone::Hand);
    assert_eq!(g.top_library_card(p), Some(outside));
}
