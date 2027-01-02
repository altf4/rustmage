use super::*;

#[test]
fn chevill_rechecks_for_opposing_bounties_and_pays_only_for_opposing_deaths() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Chevill, Bane of Monsters", Zone::Battlefield);
    assert!(g.keywords(source).contains(Keywords::DEATHTOUCH));
    let land = put(&mut g, p.other(), "Island", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Liliana of the Veil", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 2);
    g.add_counter(source, CounterKind::Bounty, 1);
    let mut denied = g.clone();
    denied.add_counter(land, CounterKind::Bounty, 1);
    step(&mut denied, Step::Upkeep);
    assert_eq!(denied.state.pending, Pending::Priority);
    assert!(denied.state.stack.is_empty());
    step(&mut g, Step::Upkeep);
    reject(&mut g, target(land));
    reject(&mut g, target(source));
    let mut stopped = g.clone();
    aim(&mut stopped, Target::Card(foe));
    stopped.add_counter(land, CounterKind::Bounty, 1);
    settle(&mut stopped);
    assert_eq!(stopped.counter_count(foe, CounterKind::Bounty), 0);

    for id in [foe, walker] {
        let mut child = g.clone();
        aim(&mut child, Target::Card(id));
        settle(&mut child);
        assert_eq!(child.counter_count(id, CounterKind::Bounty), 1);
        let mut exiled = child.clone();
        exiled.move_object(id, Zone::Exile);
        exiled.prepare_triggers();
        assert!(exiled.state.stack.is_empty());
        let kill = put(&mut child, p, "Shock", Zone::Hand);
        child.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
        cast(&mut child, kill, Some(Target::Card(id)));
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
        assert_eq!(child.state.players[p.index()].life, 23);
        assert_eq!(child.hand_count(p), 1);
    }

    aim(&mut g, Target::Card(foe));
    settle(&mut g);
    g.state.step = Step::Main1;
    g.state.players[p.index()].mana = [8; 6];
    let sweep = put(&mut g, p, "Day of Judgment", Zone::Hand);
    cast(&mut g, sweep, None);
    resolve(&mut g);
    assert_eq!(g.state.stack.len(), 1);
    assert_eq!(g.object_view(source).zone, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life, 23);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn revenge_copies_the_exiled_card_as_one_one_and_only_the_original_group_receives_temporary_haste()
{
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Offspring's Revenge", Zone::Battlefield);
    let doubler = put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let card = put(&mut g, p, "Phyrexian Rager", Zone::Graveyard);
    let red = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let white = put(&mut g, p, "Healer's Hawk", Zone::Graveyard);
    let mixed = put(&mut g, p, "Lore Drakkis", Zone::Graveyard);
    let wrong = put(&mut g, p, "Bear Cub", Zone::Graveyard);
    let spell = put(&mut g, p, "Shock", Zone::Graveyard);
    let foreign = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    let mut away = g.clone();
    away.state.active = p.other();
    step(&mut away, Step::BeginCombat);
    assert!(away.state.stack.is_empty());
    assert_eq!(away.state.pending, Pending::Priority);
    step(&mut g, Step::BeginCombat);
    for id in [red, white, mixed] {
        assert!(g.legal_actions().contains(&target(id)));
    }
    for id in [wrong, spell, foreign] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(card));
    let mut stale = g.clone();
    stale.move_object(card, Zone::Hand);
    stale.move_object(card, Zone::Graveyard);
    settle(&mut stale);
    assert!(tokens(&stale, p).is_empty());
    resolve(&mut g);
    triggers(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(card).zone, Zone::Exile);
    assert_eq!(g.hand_count(p), 2);
    assert_eq!(g.state.players[p.index()].life, 18);
    let pair = tokens(&g, p);
    assert_eq!(pair.len(), 2);
    for token in &pair {
        assert_eq!(stats(&g, token.id), (1, 1));
        assert!(g.keywords(token.id).contains(Keywords::HASTE));
    }
    g.move_object(doubler, Zone::Graveyard);
    let copy = put(&mut g, p, "See Double", Zone::Hand);
    g.state.players[p.index()].mana = [8; 6];
    act(&mut g, Action::AnnounceCast { card: copy });
    act(&mut g, Action::ChooseMode { mode: 1 });
    aim(&mut g, Target::Card(pair[0].id));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 3);
    let group = tokens(&g, p);
    assert_eq!(group.len(), 3);
    assert_eq!(stats(&g, group[2].id), (1, 1));
    assert!(!g.keywords(group[2].id).contains(Keywords::HASTE));
    for expected in [true, false] {
        g.finish_cleanup();
        for token in &pair {
            assert_eq!(g.keywords(token.id).contains(Keywords::HASTE), expected);
            assert_eq!(stats(&g, token.id), (1, 1));
        }
    }
}

#[test]
fn primal_empathy_counts_ties_at_resolution_and_never_targets_the_smaller_creature() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Primal Empathy", Zone::Battlefield);
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.state.objects[bear as usize].gained_keywords = Keywords::PROTECTION_BLUE;
    let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let mut away = g.clone();
    away.state.active = p.other();
    step(&mut away, Step::Upkeep);
    assert!(away.state.stack.is_empty());
    step(&mut g, Step::Upkeep);
    let mut tied = g.clone();
    settle(&mut tied);
    assert_eq!(tied.hand_count(p), 1);
    assert_eq!(tied.counter_count(bear, CounterKind::PlusOne), 0);
    let mut empty = g.clone();
    empty.move_object(bear, Zone::Hand);
    settle(&mut empty);
    assert_eq!(empty.state.players[p.index()].cards_drawn_this_turn, 0);
    g.add_counter(foe, CounterKind::PlusOne, 1);
    g.move_object(source, Zone::Exile);
    resolve(&mut g);
    let invalid = pick(&g, foe);
    reject(&mut g, invalid);
    reject(&mut g, Action::FinishEffectChoice);
    let choose = pick(&g, bear);
    branch(&mut g, choose);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 0);
    assert_eq!(g.counter_count(bear, CounterKind::PlusOne), 1);
    assert_eq!(g.state.objects[bear as usize].turn_history.targeted_by(), 0);
}
