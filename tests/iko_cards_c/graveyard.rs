use super::*;

#[test]
fn bond_assigns_each_target_to_the_right_mode_and_recovers_surviving_targets() {
    let p = Player::P1;
    for mode in 0..=2 {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Survivors' Bond", Zone::Hand);
        let human = put(&mut g, p, "Novice Inspector", Zone::Graveyard);
        let all = put(&mut g, p, "Three Tree Mascot", Zone::Graveyard);
        let bear = put(&mut g, p, "Bear Cub", Zone::Graveyard);
        let enemy = put(&mut g, p.other(), "Novice Inspector", Zone::Graveyard);
        let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
        act(&mut g, Action::AnnounceCast { card: spell });
        branch(&mut g, Action::ChooseMode { mode });
        if mode != 1 {
            reject(&mut g, target(bear));
            reject(&mut g, target(enemy));
            assert!(g.legal_actions().contains(&target(human)));
            act(&mut g, target(all));
        }
        if mode != 0 {
            reject(&mut g, target(human));
            reject(&mut g, target(all));
            reject(&mut g, target(foreign));
            act(&mut g, target(bear));
        }
        pay(&mut g);
        if mode == 2 {
            for (old, live) in [(all, bear), (bear, all)] {
                let mut stale = g.clone();
                stale.move_object(old, Zone::Exile);
                stale.move_object(old, Zone::Graveyard);
                settle(&mut stale);
                assert_eq!(stale.object_view(old).zone, Zone::Graveyard);
                assert_eq!(stale.object_view(live).zone, Zone::Hand);
            }
        }
        settle(&mut g);
        assert_eq!(g.object_view(all).zone == Zone::Hand, mode != 1);
        assert_eq!(g.object_view(bear).zone == Zone::Hand, mode != 0);
    }
}

#[test]
fn back_for_more_binds_the_returned_creature_before_choosing_an_optional_fight() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Back for More", Zone::Hand);
    let fighter = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let other = put(&mut g, p.other(), "Bear Cub", Zone::Graveyard);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(other));
    reject(&mut g, target(enemy));
    aim(&mut g, Target::Card(fighter));
    pay(&mut g);
    let mut blocked = g.clone();
    put(
        &mut blocked,
        p.other(),
        "Soulless Jailer",
        Zone::Battlefield,
    );
    settle(&mut blocked);
    assert_eq!(blocked.object_view(fighter).zone, Zone::Graveyard);
    resolve(&mut g);
    assert!(g.on_battlefield(fighter));
    assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
    reject(&mut g, target(ally));
    reject(&mut g, target(fighter));
    let mut skip = g.clone();
    act(&mut skip, Action::FinishTargets);
    settle(&mut skip);
    assert_eq!(skip.object_view(fighter).damage, 0);
    assert!(skip.on_battlefield(enemy));
    aim(&mut g, Target::Card(enemy));
    for id in [fighter, enemy] {
        let mut missed = g.clone();
        missed.move_object(id, Zone::Exile);
        missed.move_object(id, Zone::Battlefield);
        settle(&mut missed);
        assert!(missed.on_battlefield(enemy));
        assert_eq!(missed.object_view(fighter).damage, 0);
    }
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Graveyard);
    assert_eq!(g.object_view(fighter).damage, 2);
}

#[test]
fn oasis_checks_nontoken_deaths_and_can_recover_a_newly_milled_cheaper_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Death's Oasis", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let token = spawn(&mut g, p, Card::from_catalogue_id(5271), Zone::Battlefield);
    assert!(g.object_view(token).is_token());
    for id in [foreign, token] {
        g.move_object(id, Zone::Graveyard);
        g.prepare_triggers();
        assert!(g.state.stack.is_empty());
    }
    let old = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    let dead = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let stop = put(&mut g, p, "Island", Zone::Library);
    let equal = put(&mut g, p, "Gemrazer", Zone::Library);
    let cheaper = put(&mut g, p, "Glowstone Recluse", Zone::Library);
    let kill = put(&mut g, p, "Murder", Zone::Hand);
    cast(&mut g, kill, Some(Target::Card(dead)));
    resolve(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    resolve(&mut g);
    assert_eq!(g.top_library_card(p), Some(stop));
    assert!(g.legal_actions().contains(&recover(&g, old)));
    for id in [dead, equal, foreign, kill] {
        let bad = recover(&g, id);
        reject(&mut g, bad);
    }
    reject(&mut g, Action::FinishGraveyardReturn);
    let pick = recover(&g, cheaper);
    branch(&mut g, pick);
    settle(&mut g);
    assert_eq!(g.object_view(cheaper).zone, Zone::Hand);
    assert_eq!(g.object_view(old).zone, Zone::Graveyard);
}

#[test]
fn oasis_triggers_per_death_and_samples_the_greatest_mana_value_only_on_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let oasis = put(&mut g, p, "Death's Oasis", Zone::Battlefield);
    put(&mut g, p, "Savannah Lions", Zone::Battlefield);
    put(&mut g, p, "Healer's Hawk", Zone::Battlefield);
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, sweep, None);
    resolve(&mut g);
    triggers(&mut g);
    assert_eq!(g.state.stack.len(), 2);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), 4);
    assert_eq!(g.hand_count(p), 0);
    let big = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let small = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    put(&mut g, p.other(), "Honey Mammoth", Zone::Battlefield);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    act(&mut g, activation(oasis, 0));
    pay(&mut g);
    assert_eq!(g.object_view(oasis).zone, Zone::Graveyard);
    for (remove, amount) in [(0, 4), (1, 2), (2, 0)] {
        let mut child = g.clone();
        for id in [big, small].into_iter().take(remove) {
            child.move_object(id, Zone::Hand);
        }
        settle(&mut child);
        assert_eq!(child.state.players[p.index()].life_gained_this_turn, amount);
    }
}

#[test]
fn dire_tactics_samples_toughness_before_exile_but_humans_after_exile() {
    let p = Player::P0;
    let mut g = scenario(p);
    let human = put(&mut g, p, "Novice Inspector", Zone::Battlefield);
    let spell = put(&mut g, p, "Dire Tactics", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(human)));
    let boost = put(&mut g, p, "Giant Growth", Zone::Hand);
    cast(&mut g, boost, Some(Target::Card(human)));
    resolve(&mut g);
    assert_eq!(stats(&g, human).1, 5);
    let mut protected = g.clone();
    put(&mut protected, p, "Three Tree Mascot", Zone::Battlefield);
    settle(&mut protected);
    assert_eq!(protected.object_view(human).zone, Zone::Exile);
    assert_eq!(protected.state.players[p.index()].life, 20);
    let mut missed = g.clone();
    missed.move_object(human, Zone::Hand);
    settle(&mut missed);
    assert_eq!(missed.state.players[p.index()].life, 20);
    settle(&mut g);
    assert_eq!(g.object_view(human).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 15);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let second = put(&mut g, p, "Dire Tactics", Zone::Hand);
    cast(&mut g, second, Some(Target::Card(enemy)));
    settle(&mut g);
    assert_eq!(g.object_view(enemy).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].life, 12);
}

#[test]
fn dire_tactics_exiles_every_component_but_charges_only_the_merged_toughness() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let part = put(&mut g, p, "Glowstone Recluse", Zone::Hand);
    mutate(&mut g, part, host, 3, [0, 0, 0, 0, 1, 0], true);
    settle(&mut g);
    let spell = put(&mut g, p, "Dire Tactics", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(host)));
    resolve(&mut g);
    let order = g.observe(p).merge_ordering_choice.unwrap();
    assert_eq!(order.destination, Zone::Exile);
    let first = *order.components.iter().find(|o| o.card == part).unwrap();
    branch(&mut g, Action::ChooseMergeOrder { first });
    settle(&mut g);
    for id in [host, part] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(g.state.players[p.index()].life, 15);
}
