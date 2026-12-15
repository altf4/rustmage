use super::*;

#[test]
fn artisan_counts_only_friendly_creature_cards_and_searches_with_both_hybrid_payments() {
    check_hybrid("Fiend Artisan", [2, 4], 2, 0);
    let mut g = scenario(P);
    put(&mut g, P, "Forest", Zone::Graveyard);
    put(&mut g, Q, "Hill Giant", Zone::Graveyard);
    let artisan = put(&mut g, P, "Fiend Artisan", Zone::Battlefield);
    let enemy = put(&mut g, Q, "Grizzly Bears", Zone::Battlefield);
    let previous = put(&mut g, P, "Bear Cub", Zone::Graveyard);
    let cheap = put(&mut g, P, "Grizzly Bears", Zone::Library);
    let dear = put(&mut g, P, "Hill Giant", Zone::Library);
    let spell = put(&mut g, P, "Shock", Zone::Library);
    let start = activate(artisan, 0);
    assert_eq!(stats(&g, artisan), (2, 2));
    reject(&mut g, start.clone());
    let spare = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    let mut fast = g.clone();
    fast.state.step = Step::End;
    reject(&mut fast, start.clone());
    for (cost, color) in [(0, 2), (1, 4)] {
        let mut child = g.clone();
        child.state.players[0].mana = [0, 0, 0, 0, 0, 2];
        child.state.players[0].mana[color] = 1;
        act(&mut child, start.clone());
        reject(&mut child, Action::ChooseX { value: 3 });
        act(&mut child, Action::ChooseX { value: 2 });
        reject(&mut child, Action::ChooseActivationCost { cost: 1 - cost });
        act(&mut child, Action::ChooseActivationCost { cost });
        for id in [enemy, artisan] {
            reject(
                &mut child,
                Action::ChooseAdditionalCost {
                    object: g.object_ref(id),
                },
            );
        }
        branch(
            &mut child,
            Action::ChooseAdditionalCost {
                object: g.object_ref(spare),
            },
        );
        pay(&mut child);
        assert_eq!(child.state.players[0].mana, [0; 6]);
        assert!(child.object_view(artisan).tapped);
        assert_eq!(child.object_view(spare).zone, Zone::Graveyard);
        assert_eq!(stats(&child, artisan), (3, 3));
        child.move_object(previous, Zone::Exile);
        assert_eq!(stats(&child, artisan), (2, 2));
        resolve(&mut child);
        assert!(child.observe(Q).search_choice.is_none());
        assert!(child.observe(Q).objects.iter().all(|o| o.id != cheap));
        reject(&mut child, Action::ChooseSearch { card: dear });
        reject(&mut child, Action::ChooseSearch { card: spell });
        let mut failed = child.clone();
        act(&mut failed, Action::FinishSearch);
        settle(&mut failed);
        assert_eq!(failed.object_view(cheap).zone, Zone::Library);
        branch(&mut child, Action::ChooseSearch { card: cheap });
        if child.legal_actions().contains(&Action::FinishSearch) {
            act(&mut child, Action::FinishSearch);
        }
        settle(&mut child);
        assert!(child.on_battlefield(cheap) && !child.object_view(cheap).tapped);
    }
}

#[test]
fn zilortha_applies_live_power_to_both_new_and_prior_damage_only_for_its_controller() {
    let mut g = scenario(P);
    let dino = put(&mut g, P, "Zilortha, Strength Incarnate", Zone::Hand);
    let weak = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    let other = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let fragile = put(&mut g, P, "Yargle, Glutton of Urborg", Zone::Battlefield);
    let shock = put(&mut g, P, "Shock", Zone::Hand);
    cast(&mut g, shock, Some(Target::Card(weak)));
    settle(&mut g);
    assert_eq!(g.object_view(weak).damage, 2);
    cast(&mut g, dino, None);
    settle(&mut g);
    assert_eq!(g.object_view(weak).zone, Zone::Graveyard);
    assert!(g.keywords(dino).contains(Keywords::TRAMPLE));
    let zero = put(&mut g, P, "Aegis Turtle", Zone::Battlefield);
    for target in [dino, other, fragile] {
        let spell = put(&mut g, P, "Lightning Strike", Zone::Hand);
        cast(&mut g, spell, Some(Target::Card(target)));
        settle(&mut g);
        assert_eq!(g.object_view(target).damage, 3);
        assert!(g.on_battlefield(target));
    }
    assert!(g.on_battlefield(zero));
    g.move_object(dino, Zone::Exile);
    g.state_based_actions();
    assert_eq!(g.object_view(fragile).zone, Zone::Graveyard);
    assert!(g.on_battlefield(other));
}

#[test]
fn zilortha_requires_a_first_mark_before_spell_damage_is_excess() {
    let mut g = scenario(P);
    put(&mut g, Q, "Zilortha, Strength Incarnate", Zone::Battlefield);
    let turtle = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let spell = put(&mut g, P, "Flame Spill", Zone::Hand);
    cast(&mut g, spell, Some(Target::Card(turtle)));
    for counters in [0, 1] {
        let mut child = g.clone();
        if counters > 0 {
            child.add_counter(turtle, CounterKind::MinusOne, counters);
        }
        settle(&mut child);
        assert_eq!(child.state.players[1].life, 17);
        assert_eq!(child.object_view(turtle).zone, Zone::Graveyard);
    }
    // If one point is already marked, all four can spill over.
    g.state.objects[turtle as usize].gained_keywords = Keywords::INDESTRUCTIBLE;
    g.state.objects[turtle as usize].damage = 1;
    settle(&mut g);
    assert_eq!(g.state.players[1].life, 16);
    assert_eq!(g.object_view(turtle).damage, 1);
}

#[test]
fn zilortha_requires_one_damage_on_an_undamaged_zero_power_blocker() {
    let mut g = scenario(P);
    put(&mut g, Q, "Zilortha, Strength Incarnate", Zone::Battlefield);
    let blocker = put(&mut g, Q, "Aegis Turtle", Zone::Battlefield);
    let attacker = put(&mut g, P, "Zilortha, Strength Incarnate", Zone::Battlefield);
    let mut spell = g.clone();
    let ram = put(&mut spell, P, "Ram Through", Zone::Hand);
    announce(
        &mut spell,
        ram,
        &[Target::Card(attacker), Target::Card(blocker)],
    );
    settle(&mut spell);
    assert_eq!(spell.state.players[1].life, 14);
    assert_eq!(spell.object_view(blocker).zone, Zone::Graveyard);

    attack(&mut g, attacker);
    act(&mut g, Action::Block { attacker, blocker });
    act(&mut g, Action::FinishBlockers);
    resolve(&mut g);
    let range = g.damage_assignment_range().unwrap();
    assert_eq!((range.minimum, range.maximum), (1, 7));
    let assign = |amount| Action::AssignDamage {
        target: Target::Card(blocker),
        amount,
    };
    reject(&mut g, assign(0));
    branch(&mut g, assign(1));
    assert_eq!(g.state.players[1].life, 14);
    assert_eq!(g.object_view(blocker).zone, Zone::Graveyard);
}
