use super::*;

#[test]
fn brushwagg_pays_for_every_boost_and_the_goriak_attacks_untapped() {
    let p = Player::P1;
    let mut g = scenario(p);
    let brush = put(&mut g, p, "Almighty Brushwagg", Zone::Battlefield);
    let vigilant = put(&mut g, p, "Mosscoat Goriak", Zone::Battlefield);
    assert_eq!(stats(&g, brush), (1, 1));
    assert!(g.keywords(brush).contains(Keywords::TRAMPLE));
    assert_eq!(stats(&g, vigilant), (2, 4));
    g.state.players[p.index()].mana = [0, 0, 0, 0, 2, 6];
    for _ in 0..2 {
        act(&mut g, activation(brush, 0));
        pay(&mut g);
    }
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
    reject(&mut g, activation(brush, 0));
    settle(&mut g);
    assert_eq!(stats(&g, brush), (7, 7));
    let mut expired = g.clone();
    expired.finish_cleanup();
    assert_eq!(stats(&expired, brush), (1, 1));
    attack(&mut g, &[brush, vigilant]);
    assert!(g.object_view(brush).tapped);
    assert!(!g.object_view(vigilant).tapped);
}

#[test]
fn boar_rejects_a_second_blocker() {
    let p = Player::P0;
    let mut g = scenario(p);
    let attacker = put(&mut g, p, "Bristling Boar", Zone::Battlefield);
    let first = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let second = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    attack(&mut g, &[attacker]);
    resolve(&mut g);
    act(
        &mut g,
        Action::Block {
            attacker,
            blocker: first,
        },
    );
    reject(
        &mut g,
        Action::Block {
            attacker,
            blocker: second,
        },
    );
    act(&mut g, Action::FinishBlockers);
}

#[test]
fn mole_mills_its_own_top_three_and_mammoth_gains_life_even_if_it_leaves() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mole = put(&mut g, p, "Excavation Mole", Zone::Hand);
    let mammoth = put(&mut g, p, "Honey Mammoth", Zone::Hand);
    let top = ["Shock", "Mountain", "Bear Cub"].map(|name| put(&mut g, p, name, Zone::Library));
    let other = g.state.players[p.other().index()].library.clone();
    cast(&mut g, mole, None);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].library.len(), 8);
    for card in top {
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
    }
    assert_eq!(g.state.players[p.other().index()].library, other);
    assert!(g.keywords(mole).contains(Keywords::TRAMPLE));
    cast(&mut g, mammoth, None);
    resolve(&mut g);
    assert_eq!(stats(&g, mammoth), (6, 6));
    g.move_object(mammoth, Zone::Hand);
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].life_gained_this_turn, 4);
    assert_eq!(g.state.players[p.other().index()].life_gained_this_turn, 0);
}

#[test]
fn giraffid_chooses_one_counter_before_doubling_and_ivy_tracks_paid_x() {
    let p = Player::P1;
    let mut g = scenario(p);
    put(&mut g, p, "Doubling Season", Zone::Battlefield);
    let giraffe = put(&mut g, p, "Flycatcher Giraffid", Zone::Hand);
    cast(&mut g, giraffe, None);
    resolve(&mut g);
    let mode = |index| Action::ChooseEntryValue {
        value: EntryChoiceValue::NamedMode(index),
    };
    reject(&mut g, mode(2));
    for (index, kind, other, keyword) in [
        (
            0,
            CounterKind::Reach,
            CounterKind::Vigilance,
            Keywords::REACH,
        ),
        (
            1,
            CounterKind::Vigilance,
            CounterKind::Reach,
            Keywords::VIGILANCE,
        ),
    ] {
        let mut child = g.clone();
        branch(&mut child, mode(index));
        settle(&mut child);
        assert_eq!(child.counter_count(giraffe, kind), 2);
        assert_eq!(child.counter_count(giraffe, other), 0);
        assert!(child.keywords(giraffe).contains(keyword));
        child.pay_counters(giraffe, &Counters::of(kind, 2));
        assert!(!child.keywords(giraffe).contains(keyword));
    }
    for value in [0, 3] {
        let mut g = scenario(p);
        let ivy = put(&mut g, p, "Ivy Elemental", Zone::Hand);
        g.state.players[p.index()].mana = [0, 0, 0, 0, 1, 3];
        act(&mut g, Action::AnnounceCast { card: ivy });
        reject(&mut g, Action::ChooseX { value: 4 });
        act(&mut g, Action::ChooseX { value });
        pay(&mut g);
        settle(&mut g);
        if value == 0 {
            assert_eq!(g.object_view(ivy).zone, Zone::Graveyard);
        } else {
            assert_eq!(g.counter_count(ivy, CounterKind::PlusOne), 3);
            assert_eq!(stats(&g, ivy), (3, 3));
        }
    }
}

#[test]
fn combat_tricks_keep_only_the_keyword_counter_after_cleanup() {
    let p = Player::P1;
    for (name, boosted, kind, keyword, tapped) in [
        (
            "Sudden Spinnerets",
            (3, 5),
            CounterKind::Reach,
            Keywords::REACH,
            false,
        ),
        (
            "Fully Grown",
            (5, 5),
            CounterKind::Trample,
            Keywords::TRAMPLE,
            true,
        ),
    ] {
        let mut g = scenario(p);
        let body = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
        g.state.objects[body as usize].tapped = true;
        let trick = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, trick, Some(Target::Card(body)));
        let mut stale = g.clone();
        stale.move_object(body, Zone::Exile);
        stale.move_object(body, Zone::Battlefield);
        settle(&mut stale);
        assert_eq!(stats(&stale, body), (2, 2));
        assert_eq!(stale.counter_count(body, kind), 0);
        settle(&mut g);
        assert_eq!(stats(&g, body), boosted);
        assert_eq!(g.object_view(body).tapped, tapped);
        g.finish_cleanup();
        assert_eq!(stats(&g, body), (2, 2));
        assert_eq!(g.counter_count(body, kind), 1);
        assert!(g.keywords(body).contains(keyword));
    }
}

#[test]
fn mentor_rejects_humans_and_counts_intrinsic_and_acquired_trample_on_resolution() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mentor = put(&mut g, p, "Hornbash Mentor", Zone::Hand);
    let natural = put(&mut g, p, "Almighty Brushwagg", Zone::Battlefield);
    let creature = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let all_types = put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    let foreign = put(&mut g, p.other(), "Excavation Mole", Zone::Battlefield);
    cast(&mut g, mentor, None);
    resolve(&mut g);
    for id in [mentor, all_types, foreign] {
        reject(&mut g, target(id));
    }
    aim(&mut g, Target::Card(creature));
    settle(&mut g);
    assert_eq!(g.counter_count(creature, CounterKind::Trample), 1);
    reject(&mut g, activation(mentor, 0));
    g.state.objects[mentor as usize].summoning_sick = false;
    act(&mut g, activation(mentor, 0));
    pay(&mut g);
    assert!(g.object_view(mentor).tapped);
    let trick = put(&mut g, p, "Fully Grown", Zone::Hand);
    cast(&mut g, trick, Some(Target::Card(mentor)));
    settle(&mut g);
    for card in [natural, creature, mentor] {
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 1);
    }
    for card in [foreign, all_types] {
        assert_eq!(g.counter_count(card, CounterKind::PlusOne), 0);
    }
}
