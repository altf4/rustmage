use super::*;
fn resolve_with(g: &mut Game, decision: impl Fn(&Action) -> bool) {
    for _ in 0..64 {
        if g.state.pending == Pending::Priority
            && g.state.stack.is_empty()
            && g.state.resolving.is_none()
        {
            return;
        }
        choose(g, |a| {
            matches!(a, Action::Pass | Action::PutTrigger { .. }) || decision(a)
        });
    }
    panic!("resolution did not finish");
}
fn use_ability(g: &mut Game, id: CardId, index: u16, target: Option<CardId>) {
    act(g, activate(id, index));
    if let Some(id) = target {
        target_card(g, id);
    }
    pay(g);
    settle(g);
}

#[test]
fn quartermaster_distributes_counters_only_to_other_creatures() {
    let p = Player::P1;
    let mut g = scenario(p);
    let angel = put(&mut g, p, "Angelic Quartermaster", Zone::Hand);
    let own = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let foe = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    cast(&mut g, angel, None);
    choose_trigger_target(&mut g, Target::Card(own));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(angel),
        },
    );
    target_card(&mut g, foe);
    settle(&mut g);
    for id in [own, foe] {
        assert_eq!(g.counter_count(id, CounterKind::PlusOne), 1);
    }
    assert!(g.object_view(angel).keywords.contains(Keywords::FLYING));
}

#[test]
fn enchantment_spells_gain_life_and_life_events_grow_the_blessed() {
    let p = Player::P0;
    let mut g = scenario(p);
    put(&mut g, p, "Dawnhart Geist", Zone::Battlefield);
    let heron = put(&mut g, p, "Heron of Hope", Zone::Battlefield);
    let voice = put(&mut g, p, "Voice of the Blessed", Zone::Battlefield);
    use_ability(&mut g, heron, 0, None);
    assert!(
        g.object_view(heron)
            .keywords
            .contains(Keywords::LIFELINK.union(Keywords::FLYING))
    );
    g.add_counter(voice, CounterKind::PlusOne, 3);
    for (i, initial) in [(0, 3), (1, 9)] {
        if i > 0 {
            g.add_counter(voice, CounterKind::PlusOne, 5);
        }
        let life = g.state.players[p.index()].life;
        let ench = put(&mut g, p, "Sigarda's Summons", Zone::Hand);
        cast(&mut g, ench, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].life, life + 3);
        assert_eq!(g.counter_count(voice, CounterKind::PlusOne), initial + 1);
        assert!(
            g.object_view(voice)
                .keywords
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
        assert_eq!(
            g.object_view(voice)
                .keywords
                .contains(Keywords::INDESTRUCTIBLE),
            i == 1
        );
        g.move_object(ench, Zone::Graveyard);
    }
}

#[test]
fn training_counts_stronger_attackers_and_moves_actual_death_counters() {
    let p = Player::P0;
    for name in ["Gryff Rider", "Parish-Blade Trainee", "Gryffwing Cavalry"] {
        let mut g = scenario(p);
        let trainee = put(&mut g, p, name, Zone::Battlefield);
        let giant = put(&mut g, p, "Hill Giant", Zone::Battlefield);
        g.add_counter(giant, CounterKind::PlusOne, 3);
        begin_attack(&mut g, &[trainee, giant]);
        resolve_with(&mut g, |a| {
            matches!(a,Action::ChooseTarget{target:Target::Card(c)} if *c==giant)
                || matches!(a, Action::PayResolutionMana { .. })
        });
        assert_eq!(g.counter_count(trainee, CounterKind::PlusOne), 1);
        if name == "Gryffwing Cavalry" {
            assert!(g.object_view(giant).keywords.contains(Keywords::FLYING));
        }
        if name == "Parish-Blade Trainee" {
            g.add_counter(trainee, CounterKind::Charge, 3);
            g.move_object(trainee, Zone::Graveyard);
            g.prepare_triggers();
            choose_trigger_target(&mut g, Target::Card(giant));
            settle(&mut g);
            assert_eq!(g.counter_count(giant, CounterKind::Charge), 3);
            assert_eq!(g.counter_count(giant, CounterKind::PlusOne), 4);
        } else {
            assert!(g.object_view(trainee).keywords.contains(Keywords::FLYING));
        }
    }
}

#[test]
fn white_tap_and_sacrifice_abilities_check_timing_targets_and_payment() {
    let p = Player::P1;
    let mut g = scenario(p);
    let grow = put(&mut g, p, "Unholy Officiant", Zone::Battlefield);
    let tap = put(&mut g, p, "Nebelgast Beguiler", Zone::Battlefield);
    let escort = put(&mut g, p, "Ollenbock Escort", Zone::Battlefield);
    let minister = put(&mut g, p, "Traveling Minister", Zone::Battlefield);
    reject(&mut g, activate(escort, 0));
    assert!(g.object_view(escort).keywords.contains(Keywords::VIGILANCE));
    use_ability(&mut g, grow, 0, None);
    assert!(g.object_view(grow).keywords.contains(Keywords::VIGILANCE));
    assert_eq!(g.counter_count(grow, CounterKind::PlusOne), 1);
    use_ability(&mut g, tap, 0, Some(grow));
    assert!(g.object_view(tap).tapped && g.object_view(grow).tapped);
    let before = stats(&g, grow);
    let life = g.state.players[p.index()].life;
    use_ability(&mut g, minister, 0, Some(grow));
    assert_eq!(stats(&g, grow), (before.0 + 1, before.1));
    assert_eq!(g.state.players[p.index()].life, life + 1);
    use_ability(&mut g, escort, 0, Some(grow));
    assert_eq!(g.object_view(escort).zone, Zone::Graveyard);
    assert!(
        g.object_view(grow)
            .keywords
            .contains(Keywords::LIFELINK.union(Keywords::INDESTRUCTIBLE))
    );
}

#[test]
fn militia_and_shieldbasher_attack_with_their_printed_restrictions_and_costs() {
    let p = Player::P0;
    let mut g = scenario(p);
    let militia = put(&mut g, p, "Militia Rallier", Zone::Battlefield);
    let shield = put(&mut g, p, "Estwald Shieldbasher", Zone::Battlefield);
    g.state.step = Step::Attackers;
    g.state.pending = Pending::Attackers;
    act(&mut g, Action::Attack { card: militia });
    reject(&mut g, Action::FinishAttackers);
    act(&mut g, Action::Attack { card: shield });
    act(&mut g, Action::FinishAttackers);
    resolve_with(&mut g, |a| {
        matches!(a,Action::ChooseTarget{target:Target::Card(id)} if *id==militia)
            || matches!(a, Action::PayResolutionMana { .. })
    });
    assert!(!g.object_view(militia).tapped);
    assert!(
        g.object_view(shield)
            .keywords
            .contains(Keywords::INDESTRUCTIBLE)
    );
}

#[test]
fn the_spirit_in_the_graveyard_requires_an_enchantment_and_creates_two_fliers() {
    let p = Player::P1;
    let mut g = scenario(p);
    let geist = put(&mut g, p, "Heron-Blessed Geist", Zone::Graveyard);
    reject(&mut g, activate(geist, 0));
    put(&mut g, p, "Sigarda's Summons", Zone::Battlefield);
    g.state.step = Step::End;
    reject(&mut g, activate(geist, 0));
    g.state.step = Step::Main2;
    use_ability(&mut g, geist, 0, None);
    assert_eq!(g.object_view(geist).zone, Zone::Exile);
    let spirits: Vec<_> = (0..g.state.objects.len() as CardId)
        .filter(|&id| g.object_view(id).zone == Zone::Battlefield && g.object_view(id).is_token())
        .collect();
    assert_eq!(spirits.len(), 2);
    for id in spirits {
        let v = g.object_view(id);
        assert_eq!((stats(&g, id), v.colors), ((1, 1), 1));
        assert!(g.has_subtype(id, "Spirit") && v.keywords.contains(Keywords::FLYING));
    }
}

#[test]
fn resistance_squad_rechecks_another_human_and_welcoming_vampire_triggers_once() {
    let p = Player::P0;
    let mut g = scenario(p);
    for (name, draws) in [
        ("Resistance Squad", 0),
        ("Resistance Squad", 1),
        ("Welcoming Vampire", 1),
        ("Bear Cub", 2),
        ("Bear Cub", 2),
    ] {
        let id = put(&mut g, p, name, Zone::Hand);
        cast(&mut g, id, None);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, draws);
        if name == "Welcoming Vampire" {
            assert!(g.object_view(id).keywords.contains(Keywords::FLYING));
        }
    }
}

#[test]
fn sanctify_gains_three_and_the_slayer_destroys_the_damaged_vampire() {
    let p = Player::P0;
    let mut g = scenario(p);
    let slayer = put(&mut g, p, "Vampire Slayer", Zone::Battlefield);
    let vampire = put(&mut g, p.other(), "Welcoming Vampire", Zone::Battlefield);
    let human = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    for target in [human, vampire] {
        g.apply_damage_batch(&[DamageEvent {
            source: g.damage_source(slayer),
            target: Target::Card(target),
            amount: 1,
            combat: false,
            preventable: true,
        }]);
        g.prepare_triggers();
        settle(&mut g);
    }
    assert_eq!(g.object_view(vampire).zone, Zone::Graveyard);
    assert_eq!(g.object_view(human).zone, Zone::Battlefield);
    for name in ["Short Bow", "Sigarda's Summons"] {
        let victim = put(&mut g, p.other(), name, Zone::Battlefield);
        let spell = put(&mut g, p, "Sanctify", Zone::Hand);
        let life = g.state.players[p.index()].life;
        cast(&mut g, spell, Some(Target::Card(victim)));
        settle(&mut g);
        assert_eq!(g.object_view(victim).zone, Zone::Graveyard);
        assert_eq!(g.state.players[p.index()].life, life + 3);
    }
}

#[test]
fn a_counterless_trainee_still_targets_heartfire_hero_on_death() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Parish-Blade Trainee", Zone::Battlefield);
    let hero = put(&mut g, p, "Heartfire Hero", Zone::Battlefield);
    g.move_object(source, Zone::Graveyard);
    g.prepare_triggers();
    choose_trigger_target(&mut g, Target::Card(hero));
    settle(&mut g);
    assert_eq!(g.counter_count(hero, CounterKind::PlusOne), 1);
}
