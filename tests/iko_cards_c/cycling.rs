use super::*;

fn cycle(g: &mut Game, card: CardId) {
    act(g, activation(card, 0));
    pay(g);
    assert_eq!(g.object_view(card).zone, Zone::Graveyard);
}

#[test]
fn the_hand_abilities_pay_the_printed_cost_before_drawing_even_with_no_other_creatures() {
    let p = Player::P1;
    for name in [
        "Barrier Breach",
        "Greater Sandwurm",
        "Migration Path",
        "Monstrous Step",
        "Titanoth Rex",
        "Wilt",
    ] {
        let mut g = scenario(p);
        let card = put(&mut g, p, name, Zone::Hand);
        let top = put(&mut g, p, "Forest", Zone::Library);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 1];
        reject(&mut g, activation(card, 0));
        g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 2];
        if name == "Titanoth Rex" {
            reject(&mut g, activation(card, 0));
            g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 1];
        }
        cycle(&mut g, card);
        assert_eq!(g.state.players[p.index()].mana, [0; 6], "{name}");
        assert_eq!(g.object_view(top).zone, Zone::Library);
        assert_eq!(g.observe(p.other()).cycling_history.len(), 1);
        settle(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Hand, "{name}");
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 1);
    }
}

#[test]
fn rex_gives_a_counter_before_the_draw_and_tramples_when_cast() {
    let p = Player::P0;
    let mut g = scenario(p);
    let rex = put(&mut g, p, "Titanoth Rex", Zone::Hand);
    let friendly = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let mut ordinary = g.clone();
    ordinary.state.players[p.index()].mana = [0, 0, 0, 0, 2, 7];
    cast(&mut ordinary, rex, None);
    settle(&mut ordinary);
    assert_eq!(stats(&ordinary, rex), (11, 11));
    assert!(ordinary.keywords(rex).contains(Keywords::TRAMPLE));
    assert_eq!(ordinary.counter_count(friendly, CounterKind::Trample), 0);
    cycle(&mut g, rex);
    reject(&mut g, target(enemy));
    aim(&mut g, Target::Card(friendly));
    resolve(&mut g);
    assert_eq!(g.counter_count(friendly, CounterKind::Trample), 1);
    assert_eq!(g.hand_count(p), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn thundermane_requires_payment_then_aims_a_new_trigger_above_the_draw() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Savai Thundermane", Zone::Battlefield);
    let victim = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let spell = put(&mut g, p, "Wilt", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 0, 4];
    cycle(&mut g, spell);
    assert_eq!(g.state.stack.len(), 2);
    assert!(g.state.stack.last().unwrap().targets.is_empty());
    resolve(&mut g);
    reject(&mut g, target(victim));
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(decline.hand_count(p), 1);
    assert_eq!(decline.state.players[p.index()].life_gained_this_turn, 0);
    assert!(decline.on_battlefield(victim));
    branch(
        &mut g,
        Action::PayResolutionMana {
            payment: [0, 0, 0, 0, 0, 2],
        },
    );
    aim(&mut g, Target::Card(victim));
    let mut stale = g.clone();
    stale.move_object(victim, Zone::Hand);
    settle(&mut stale);
    assert_eq!(stale.state.players[p.index()].life_gained_this_turn, 0);
    resolve(&mut g);
    assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
    assert_eq!(g.state.players[p.index()].life_gained_this_turn, 2);
    assert_eq!(g.hand_count(p), 0);
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn flare_counts_own_typecycling_and_a_late_cycling_card_once_each() {
    let p = Player::P0;
    let mut g = scenario(p);
    let flare = put(&mut g, p, "Zenith Flare", Zone::Hand);
    let wilt = put(&mut g, p, "Wilt", Zone::Hand);
    put(&mut g, p, "Shock", Zone::Graveyard);
    put(&mut g, p.other(), "Barrier Breach", Zone::Graveyard);
    let mut zero = g.clone();
    cast(&mut zero, flare, Some(Target::Player(p.other())));
    settle(&mut zero);
    assert_eq!(zero.state.players[p.other().index()].life_lost_this_turn, 0);
    assert_eq!(zero.state.players[p.index()].life_gained_this_turn, 0);
    put(&mut g, p, "Timberland Ancient", Zone::Graveyard);
    cast(&mut g, flare, Some(Target::Player(p.other())));
    cycle(&mut g, wilt);
    settle(&mut g);
    assert_eq!(g.state.players[p.other().index()].life_lost_this_turn, 2);
    assert_eq!(g.state.players[p.index()].life_gained_this_turn, 2);
}

#[test]
fn breach_exiles_up_to_three_distinct_enchantments_and_wilt_destroys_only_matching_types() {
    let p = Player::P0;
    let mut g = scenario(p);
    let spell = put(&mut g, p, "Barrier Breach", Zone::Hand);
    let art = put(&mut g, p, "Gingerbrute", Zone::Battlefield);
    let land = put(&mut g, p, "Island", Zone::Battlefield);
    let enchantments =
        [p, p.other(), p].map(|owner| put(&mut g, owner, "Doubling Season", Zone::Battlefield));
    for id in [art, enchantments[1]] {
        let mut child = g.clone();
        let wilt = put(&mut child, p, "Wilt", Zone::Hand);
        act(&mut child, Action::AnnounceCast { card: wilt });
        reject(&mut child, target(land));
        act(&mut child, target(id));
        pay(&mut child);
        settle(&mut child);
        assert_eq!(child.object_view(id).zone, Zone::Graveyard);
    }
    let mut none = g.clone();
    announce(&mut none, spell, &[]);
    settle(&mut none);
    assert!(enchantments.iter().all(|&card| none.on_battlefield(card)));
    act(&mut g, Action::AnnounceCast { card: spell });
    reject(&mut g, target(art));
    act(&mut g, target(enchantments[0]));
    reject(&mut g, target(enchantments[0]));
    for card in &enchantments[1..] {
        act(&mut g, target(*card));
    }
    pay(&mut g);
    g.move_object(enchantments[1], Zone::Graveyard);
    g.move_object(enchantments[1], Zone::Battlefield);
    settle(&mut g);
    assert!(g.on_battlefield(enchantments[1]));
    for id in [enchantments[0], enchantments[2]] {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
}

#[test]
fn migration_search_stays_private_and_shuffles_even_if_nothing_is_taken() {
    let p = Player::P1;
    for count in 0..=2 {
        let mut g = scenario(p);
        let spell = put(&mut g, p, "Migration Path", Zone::Hand);
        let lands = ["Island", "Mountain"].map(|name| put(&mut g, p, name, Zone::Library));
        let nonbasic = put(&mut g, p, "Evolving Wilds", Zone::Library);
        cast(&mut g, spell, None);
        resolve(&mut g);
        reject(&mut g, Action::ChooseSearch { card: nonbasic });
        for &card in &lands[..count] {
            act(&mut g, Action::ChooseSearch { card });
            assert!(g.observe(p.other()).search_choice.is_none());
            assert_eq!(g.object_view(card).zone, Zone::Library);
        }
        let mut expected = g.state.players[p.index()].library.clone();
        expected.retain(|id| !lands[..count].contains(id));
        let mut rng = g.state.rng;
        rng.shuffle(&mut expected);
        branch(&mut g, Action::FinishSearch);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].library, expected);
        for &id in &lands[..count] {
            assert!(g.on_battlefield(id));
            assert!(g.object_view(id).tapped);
        }
    }
}

#[test]
fn sandwurm_checks_live_blocker_power_and_step_needs_a_distinct_able_blocker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bear = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let worm = put(&mut g, p, "Greater Sandwurm", Zone::Hand);
    g.state.players[p.index()].mana = [0, 0, 0, 0, 3, 9];
    cast(&mut g, worm, None);
    settle(&mut g);
    g.state.objects[worm as usize].summoning_sick = false;
    assert_eq!(stats(&g, worm), (7, 7));
    let mut plain = g.clone();
    attack(&mut plain, &[worm]);
    resolve(&mut plain);
    let block = Action::Block {
        blocker,
        attacker: worm,
    };
    reject(&mut plain, block.clone());
    plain.add_counter(blocker, CounterKind::PlusOne, 1);
    act(&mut plain, block);
    let spell = put(&mut g, p, "Monstrous Step", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, target(bear));
    reject(&mut g, target(bear));
    for choice in [false, true] {
        let mut child = g.clone();
        if choice {
            act(&mut child, target(blocker));
        } else {
            act(&mut child, Action::FinishTargets);
        }
        pay(&mut child);
        if choice {
            for gone in [bear, blocker] {
                let mut stale = child.clone();
                stale.move_object(gone, Zone::Hand);
                stale.move_object(gone, Zone::Battlefield);
                settle(&mut stale);
                assert_eq!(stats(&stale, blocker), (2, 2));
                assert_eq!(
                    stats(&stale, bear),
                    if gone == bear { (2, 2) } else { (9, 9) }
                );
            }
        }
        settle(&mut child);
        assert_eq!(stats(&child, bear), (9, 9));
        assert_eq!(stats(&child, blocker), (2, 2));
        attack(&mut child, &[bear]);
        resolve(&mut child);
        if choice {
            reject(&mut child, Action::FinishBlockers);
            act(
                &mut child,
                Action::Block {
                    blocker,
                    attacker: bear,
                },
            );
        }
        act(&mut child, Action::FinishBlockers);
    }
}
