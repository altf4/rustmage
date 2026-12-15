use super::*;

fn pay_additional(g: &mut Game) {
    pay(g);
    let stage = g.observe(g.actor().unwrap()).cast_costs.unwrap();
    let clause = stage
        .clauses
        .iter()
        .position(|item| item.clause == CastCostClause::Additional && !item.paid)
        .unwrap() as u16;
    act(g, Action::ChooseCastCost { clause });
}

fn cost(g: &Game, id: CardId) -> Action {
    Action::ChooseAdditionalCost {
        object: g.object_ref(id),
    }
}

fn duplicate(g: &mut Game, p: Player, spell: CardId) {
    let engine = put(g, p, "Lithoform Engine", Zone::Battlefield);
    act(g, activation(engine, 1));
    aim(g, Target::Spell(spell));
    pay(g);
    resolve(g);
    act(g, Action::FinishStackTargets);
    assert!(g.state.stack.last().unwrap().is_copy);
}

#[test]
fn charge_reveals_only_the_paid_hand_card_and_copies_track_the_same_incarnation() {
    let p = Player::P1;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Charge of the Forever-Beast", Zone::Hand);
    let hidden = put(&mut g, p, "Island", Zone::Hand);
    let ally = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Bear Cub", Zone::Hand);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    g.add_counter(enemy, CounterKind::PlusOne, 5);
    let walker = put(&mut g, p, "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    reject(&mut g, Action::AnnounceCast { card: spell });
    let revealed = put(&mut g, p, "Ashaya, Soul of the Wild", Zone::Hand);
    for _ in 0..2 {
        put(&mut g, p, "Forest", Zone::Battlefield);
    }
    let exact = g.object_ref(revealed);
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(g.legal_actions().contains(&target(walker)));
    act(&mut g, target(enemy));
    pay_additional(&mut g);
    for id in [hidden, foreign, ally, enemy] {
        let bad = cost(&g, id);
        reject(&mut g, bad);
    }
    assert_eq!(g.observe(p).additional_cost.unwrap().candidates, [exact]);
    assert!(g.observe(p.other()).additional_cost.is_none());
    assert!(g.observe(p.other()).known_hand.is_empty());
    let payment = cost(&g, revealed);
    branch(&mut g, payment);
    assert!(g.observe(p.other()).known_hand.contains(&exact));
    assert!(!g.observe(p.other()).objects.iter().any(|o| o.id == hidden));
    assert_eq!(g.object_view(revealed).zone, Zone::Hand);
    let mut missed = g.clone();
    missed.move_object(enemy, Zone::Hand);
    settle(&mut missed);
    assert_eq!(missed.object_view(spell).zone, Zone::Graveyard);
    duplicate(&mut g, p, spell);
    let mut moved = g.clone();
    moved.move_object(revealed, Zone::Library);
    moved.move_object(revealed, Zone::Hand);
    assert!(
        !moved
            .observe(p.other())
            .known_hand
            .contains(&moved.object_ref(revealed))
    );
    for child in [&mut g, &mut moved] {
        put(child, p, "Forest", Zone::Battlefield);
        settle(child);
    }
    assert_eq!(g.object_view(enemy).damage, 6);
    assert_eq!(moved.object_view(enemy).damage, 4);
}

#[test]
fn force_can_choose_zero_or_skip_the_damage_target_and_uses_one_discard_batch() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Channeled Force", Zone::Hand);
    let first = put(&mut g, p, "Shock", Zone::Hand);
    let second = put(&mut g, p, "Island", Zone::Hand);
    let foreign = put(&mut g, p.other(), "Shock", Zone::Hand);
    let victim = put(&mut g, p.other(), "Honey Mammoth", Zone::Battlefield);
    let walker = put(&mut g, p, "Chandra, Flameshaper", Zone::Battlefield);
    g.add_counter(walker, CounterKind::Loyalty, 5);
    put(&mut g, p, "Rielle, the Everwise", Zone::Battlefield);
    g.state.players[p.index()].mana = [0, 1, 0, 1, 0, 1];
    reject(&mut g, Action::AnnounceCast { card: spell });
    g.state.players[p.index()].mana[5] = 2;
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, Action::ChooseX { value: 3 });
    let mut zero = g.clone();
    act(&mut zero, Action::ChooseX { value: 0 });
    aim(&mut zero, Target::Player(p));
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.state.players[p.index()].cards_discarded_this_turn, 0);
    assert_eq!(zero.state.players[p.index()].cards_drawn_this_turn, 0);

    branch(&mut g, Action::ChooseX { value: 2 });
    reject(&mut g, target(victim));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p.other()),
        },
    );
    assert!(g.legal_actions().contains(&target(walker)));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(p),
        },
    );
    for damage in [true, false] {
        let mut child = g.clone();
        act(
            &mut child,
            if damage {
                target(victim)
            } else {
                Action::FinishTargets
            },
        );
        pay_additional(&mut child);
        let bad = cost(&child, foreign);
        reject(&mut child, bad);
        let a = cost(&child, first);
        let b = cost(&child, second);
        act(&mut child, a.clone());
        assert_eq!(child.object_view(first).zone, Zone::Hand);
        assert!(child.observe(p.other()).additional_cost.is_none());
        reject(&mut child, a);
        let mut stale = child.clone();
        stale.move_object(second, Zone::Library);
        stale.move_object(second, Zone::Hand);
        reject(&mut stale, b.clone());
        branch(&mut child, b);
        assert_eq!(child.state.players[p.index()].cards_discarded_this_turn, 2);
        assert_eq!(child.state.stack.len(), 2);
        resolve(&mut child);
        assert_eq!(child.hand_count(p), 2);
        let original = child.state.stack.last().unwrap();
        assert_eq!(original.x, Some(2));
        assert_eq!(original.mana_value(), 4);
        assert_eq!(child.state.players[p.index()].mana, [0; 6]);
        if damage {
            let mut stale = child.clone();
            stale.move_object(victim, Zone::Exile);
            settle(&mut stale);
            assert_eq!(
                stale.state.players[p.other().index()].cards_drawn_this_turn,
                2
            );
            child.state.players[p.index()].mana[5] = 3;
            duplicate(&mut child, p, spell);
            assert_eq!(child.state.stack.last().unwrap().x, Some(2));
        }
        settle(&mut child);
        assert_eq!(child.object_view(victim).damage, if damage { 4 } else { 0 });
        assert_eq!(
            child.state.players[p.other().index()].cards_drawn_this_turn,
            if damage { 4 } else { 2 }
        );
        assert_eq!(child.state.players[p.index()].cards_discarded_this_turn, 2);
    }
}
