use super::*;

#[test]
fn bound_werewolves_transform_together_and_keep_face_specific_spells_and_stats() {
    let p = Player::P0;
    let mut g = scenario(p);
    let villager = cast_named(&mut g, p, "Fearful Villager", None);
    settle(&mut g);
    let raconteur = cast_named(&mut g, p, "Lambholt Raconteur", None);
    settle(&mut g);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Day));
    assert_eq!(stats(&g, villager), (2, 3));
    assert!(g.keywords(villager).contains(Keywords::MENACE));
    let devils = put(&mut g, p, "Frenzied Devils", Zone::Battlefield);
    put(&mut g, p, "Kessig Flamebreather", Zone::Battlefield);
    assert!(g.keywords(devils).contains(Keywords::HASTE));
    cast_named(&mut g, p, "Grizzly Bears", None);
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 20);
    cast_named(&mut g, p, "Into the Night", None);
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    while g.state.stack.len() > 1 {
        pass_pair(&mut g);
    }
    assert_eq!(stats(&g, devils), (5, 5));
    assert_eq!(life_total(&g, p.other()), 18);
    let draws = g.state.players[p.index()].cards_drawn_this_turn;
    pass_pair(&mut g);
    if g.legal_actions().contains(&Action::DeclineEffectPayment) {
        act(&mut g, Action::DeclineEffectPayment);
    }
    settle(&mut g);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draws + 1);
    assert_eq!(g.observe(p).day_night, Some(DayNight::Night));
    assert_eq!(g.object_view(raconteur).name, "Lambholt Ravager");
    assert_eq!(g.object_view(villager).name, "Fearsome Werewolf");
    assert_eq!(stats(&g, villager), (4, 3));
    assert!(g.keywords(villager).contains(Keywords::MENACE));
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    while matches!(g.state.pending, Pending::OrderTriggers { .. }) {
        choose(&mut g, |a| matches!(a, Action::PutTrigger { .. }));
    }
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 13);
    assert_eq!(stats(&g, devils), (7, 7));
}

#[test]
fn watcher_and_loner_use_the_current_face_for_damage_costs_and_echoes() {
    let p = Player::P0;
    let mut g = scenario(p);
    let watcher = cast_named(&mut g, p, "Ballista Watcher", None);
    settle(&mut g);
    let loner = cast_named(&mut g, p, "Ill-Tempered Loner", None);
    settle(&mut g);
    let blocker = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    reject(&mut g, activation(watcher, 0));
    g.state.objects[watcher as usize].summoning_sick = false;
    act(&mut g, activation(watcher, 0));
    choose_target(&mut g, Target::Card(loner));
    pay(&mut g);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert!(g.object_view(watcher).tapped);
    assert_eq!(life_total(&g, p.other()), 19);
    act(&mut g, activation(loner, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, loner), (5, 3));
    g.become_day_night(DayNight::Night);
    assert_eq!(g.object_view(loner).name, "Howlpack Avenger");
    assert_eq!(g.object_view(watcher).name, "Ballista Wielder");
    act(&mut g, activation(watcher, 0));
    choose_target(&mut g, Target::Card(blocker));
    pay(&mut g);
    settle(&mut g);
    let attacker = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    let mut combat = g.clone();
    declared_attack(&mut combat, &[attacker]);
    pass_pair(&mut combat);
    assert!(
        !combat
            .legal_actions()
            .contains(&Action::Block { blocker, attacker })
    );
    let bearer = put(&mut g, p, "Ajani, Caller of the Pride", Zone::Battlefield);
    g.add_counter(bearer, CounterKind::Loyalty, 5);
    damage(&mut g, blocker, Target::Card(bearer), 2, false);
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 17);
    act(&mut g, activation(loner, 0));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, loner), (8, 4));
}
#[test]
fn arsonist_and_anarchist_attack_with_three_independently_optional_recipients() {
    let p = Player::P0;
    for night in [false, true] {
        let mut g = scenario(p);
        let source = cast_named(&mut g, p, "Volatile Arsonist", None);
        settle(&mut g);
        if night {
            g.become_day_night(DayNight::Night);
        }
        let amount = if night { 2 } else { 1 };
        assert!(
            g.keywords(source)
                .contains(Keywords::HASTE.union(Keywords::MENACE))
        );
        assert_eq!(stats(&g, source), if night { (5, 5) } else { (4, 4) });
        let creature = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
        let walker = put(
            &mut g,
            p.other(),
            "Ajani, Caller of the Pride",
            Zone::Battlefield,
        );
        g.add_counter(walker, CounterKind::Loyalty, 5);
        declared_attack(&mut g, &[source]);
        let mut none = g.clone();
        while matches!(none.state.pending, Pending::Targets { .. }) {
            act(&mut none, Action::FinishTargets);
        }
        settle(&mut none);
        assert_eq!(life_total(&none, p.other()), 20);
        for target in [
            Target::Card(creature),
            Target::Player(p.other()),
            Target::Card(walker),
        ] {
            act(&mut g, Action::ChooseTarget { target });
        }
        while matches!(g.state.pending, Pending::Targets { .. }) {
            act(&mut g, Action::FinishTargets);
        }
        settle(&mut g);
        assert_eq!(g.object_view(creature).damage, amount);
        assert_eq!(life_total(&g, p.other()), 20 - amount);
        assert_eq!(
            g.counter_count(walker, CounterKind::Loyalty),
            5 - amount as u64
        );
    }
}
