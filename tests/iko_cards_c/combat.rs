use super::*;

#[test]
fn ram_through_uses_live_keywords_marked_damage_and_the_creature_as_dealer() {
    let p = Player::P0;
    let q = p.other();
    let mut g = scenario(p);
    let dealer = put(&mut g, p, "Honey Mammoth", Zone::Battlefield);
    let target_card = put(&mut g, q, "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Ram Through", Zone::Hand);
    g.add_counter(dealer, CounterKind::Lifelink, 1);
    g.state.objects[target_card as usize].damage = 1;
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(target_card));
    act(&mut g, target(dealer));
    reject(&mut g, target(dealer));
    aim(&mut g, Target::Card(target_card));
    pay(&mut g);
    for id in [dealer, target_card] {
        let mut stale = g.clone();
        stale.move_object(id, Zone::Hand);
        stale.move_object(id, Zone::Battlefield);
        settle(&mut stale);
        // Only the returning Mammoth's entry trigger changes life.
        assert_eq!(
            stale.state.players[p.index()].life,
            if id == dealer { 24 } else { 20 }
        );
        assert_eq!(stale.state.players[q.index()].life, 20);
        assert!(stale.on_battlefield(target_card));
        assert_eq!(
            stale.object_view(target_card).damage,
            if id == dealer { 1 } else { 0 }
        );
    }
    let mut plain = g.clone();
    settle(&mut plain);
    assert_eq!(plain.state.players[p.index()].life, 26);
    assert_eq!(plain.state.players[q.index()].life, 20);
    assert_eq!(plain.object_view(target_card).zone, Zone::Graveyard);
    g.add_counter(dealer, CounterKind::Trample, 1);
    let mut shield = g.clone();
    shield.add_counter(target_card, CounterKind::Shield, 1);
    settle(&mut shield);
    assert_eq!(shield.state.players[p.index()].life, 24);
    assert_eq!(shield.state.players[q.index()].life, 16);
    assert_eq!(shield.object_view(target_card).damage, 1);
    let mut deadly = g.clone();
    deadly.add_counter(dealer, CounterKind::Deathtouch, 1);
    settle(&mut deadly);
    assert_eq!(deadly.state.players[q.index()].life, 15);
    assert_eq!(deadly.state.players[p.index()].life, 26);
    settle(&mut g);
    assert_eq!(g.state.players[q.index()].life, 16);
    assert_eq!(g.state.players[p.index()].life, 26);
}

#[test]
fn thwart_prevents_enemy_combat_and_noncombat_creature_damage_but_not_our_damage_or_spells() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let protected = put(&mut g, q, "Bear Cub", Zone::Battlefield);
    let fog = put(&mut g, q, "Thwart the Enemy", Zone::Hand);
    act(&mut g, Action::Pass);
    cast(&mut g, fog, None);
    settle(&mut g);
    let enemy = put(&mut g, p, "Quartzwood Crasher", Zone::Battlefield);
    let shot = put(&mut g, p, "Ram Through", Zone::Hand);
    announce(
        &mut g,
        shot,
        &[Target::Card(enemy), Target::Card(protected)],
    );
    settle(&mut g);
    assert_eq!(g.object_view(protected).damage, 0);
    assert_eq!(g.state.players[q.index()].life, 20);
    assert!(tokens(&g, p).is_empty());
    let shock = put(&mut g, p, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Player(q)));
    settle(&mut g);
    assert_eq!(g.state.players[q.index()].life, 18);
    let ours = put(&mut g, q, "Ram Through", Zone::Hand);
    act(&mut g, Action::Pass);
    announce(
        &mut g,
        ours,
        &[Target::Card(protected), Target::Card(enemy)],
    );
    settle(&mut g);
    assert_eq!(g.object_view(enemy).damage, 2);
    let mut next = g.clone();
    next.finish_cleanup();
    next.state.active = p;
    next.state.priority = p;
    next.state.pending = Pending::Priority;
    for child in [&mut g, &mut next] {
        attack(child, &[enemy]);
        resolve(child);
        act(child, Action::FinishBlockers);
        resolve(child);
        settle(child);
    }
    assert_eq!(g.state.players[q.index()].life, 18);
    assert!(tokens(&g, p).is_empty());
    assert_eq!(next.state.players[q.index()].life, 12);
    assert_eq!(tokens(&next, p).len(), 1);
}

#[test]
fn raptor_boosts_only_our_current_menace_creatures_and_requires_a_sacrifice_per_blocked_attacker() {
    let p = Player::P1;
    let q = p.other();
    let mut g = scenario(p);
    let source = put(&mut g, p, "Labyrinth Raptor", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let plain = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.add_counter(other, CounterKind::Menace, 1);
    let blockers = [0; 5].map(|_| put(&mut g, q, "Bear Cub", Zone::Battlefield));
    g.add_counter(blockers[0], CounterKind::Menace, 1);
    g.state.players[p.index()].mana = [0, 0, 1, 1, 0, 0];
    act(&mut g, activation(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, source), (3, 2));
    assert_eq!(stats(&g, other), (3, 2));
    assert_eq!(stats(&g, plain), (2, 2));
    assert_eq!(stats(&g, blockers[0]), (2, 2));
    let mut clean = g.clone();
    clean.finish_cleanup();
    assert_eq!(stats(&clean, source), (2, 2));
    attack(&mut g, &[source, other, plain]);
    resolve(&mut g);
    for (index, blocker) in blockers.into_iter().enumerate() {
        let attacker = [source, other, plain][index / 2];
        act(&mut g, Action::Block { attacker, blocker });
        if index == 0 {
            reject(&mut g, Action::FinishBlockers);
        }
    }
    act(&mut g, Action::FinishBlockers);
    triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    let mut gone = g.clone();
    for id in &blockers[..4] {
        gone.move_object(*id, Zone::Exile);
    }
    settle(&mut gone);
    assert!(gone.on_battlefield(blockers[4]));
    let (menace_pairs, single) = blockers.as_chunks::<2>();
    assert_eq!(single, &[blockers[4]]);
    for _ in 0..2 {
        resolve(&mut g);
        assert_eq!(g.actor(), Some(q));
        let unrelated = g.object_ref(blockers[4]);
        reject(&mut g, Action::Sacrifice { object: unrelated });
        reject(&mut g, Action::DeclineEffectPayment);
        let options: Vec<_> = g
            .legal_actions()
            .into_iter()
            .filter_map(|a| match a {
                Action::Sacrifice { object } => Some(object),
                _ => None,
            })
            .collect();
        assert_eq!(options.len(), 2);
        assert!(
            menace_pairs
                .iter()
                .any(|pair| options.iter().all(|r| pair.contains(&r.card)))
        );
        branch(&mut g, Action::Sacrifice { object: options[0] });
    }
    settle(&mut g);
    for pair in menace_pairs {
        assert_eq!(pair.iter().filter(|&&id| g.on_battlefield(id)).count(), 1);
    }
    assert!(g.on_battlefield(blockers[4]));
}

#[test]
fn quartzwood_sizes_one_token_per_step_from_actual_trample_combat_damage_to_a_player() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Quartzwood Crasher", Zone::Battlefield);
    let other = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let plain = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 7);
    g.add_counter(other, CounterKind::Trample, 1);
    let mut off_player = g.clone();
    off_player.state.step = Step::Attackers;
    off_player.state.pending = Pending::Attackers;
    let defender = off_player.object_ref(walker);
    act(
        &mut off_player,
        Action::AttackPlaneswalker {
            card: source,
            defender,
        },
    );
    act(&mut off_player, Action::FinishAttackers);
    resolve(&mut off_player);
    act(&mut off_player, Action::FinishBlockers);
    resolve(&mut off_player);
    assert_eq!(off_player.counter_count(walker, CounterKind::Loyalty), 1);
    assert!(off_player.state.stack.is_empty());
    let mut split = g.clone();
    split.add_counter(other, CounterKind::FirstStrike, 1);
    for child in [&mut g, &mut split] {
        attack(child, &[source, other, plain]);
        resolve(child);
        act(child, Action::FinishBlockers);
        resolve(child);
        assert_eq!(child.state.stack.len(), 1);
        settle(child);
    }
    assert_eq!(g.state.players[p.other().index()].life, 10);
    let beasts = tokens(&g, p);
    assert_eq!(beasts.len(), 1);
    let beast = &beasts[0];
    assert_eq!(stats(&g, beast.id), (8, 8));
    assert!(beast.has_subtype("Dinosaur") && beast.has_subtype("Beast"));
    assert!(beast.keywords.contains(Keywords::TRAMPLE));
    assert_eq!(beast.colors, 16);
    assert_eq!(stats(&split, tokens(&split, p)[0].id), (2, 2));
    resolve(&mut split);
    settle(&mut split);
    let sizes: Vec<_> = tokens(&split, p)
        .iter()
        .map(|o| stats(&split, o.id))
        .collect();
    assert_eq!(sizes, [(2, 2), (6, 6)]);
}

#[test]
fn skycat_counts_other_live_flyers_including_the_cat_bird_it_creates() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Skycat Sovereign", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Skycat Sovereign", Zone::Battlefield);
    assert_eq!(stats(&g, source), (1, 1));
    assert!(g.keywords(source).contains(Keywords::FLYING));
    g.add_counter(bear, CounterKind::Flying, 2);
    assert_eq!(stats(&g, source), (2, 2));
    g.state.players[p.index()].mana = [1, 1, 0, 0, 0, 2];
    act(&mut g, activation(source, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    let flock = tokens(&g, p);
    assert_eq!(flock.len(), 1);
    let bird = &flock[0];
    assert_eq!(stats(&g, bird.id), (1, 1));
    assert_eq!(bird.colors, 1);
    assert!(bird.has_subtype("Cat") && bird.has_subtype("Bird"));
    assert!(bird.keywords.contains(Keywords::FLYING));
    assert_eq!(stats(&g, source), (3, 3));
    g.remove_all_counters(bear);
    assert_eq!(stats(&g, source), (2, 2));
    g.record_control(g.object_ref(bird.id), p.other(), None);
    assert_eq!(stats(&g, source), (1, 1));
}
