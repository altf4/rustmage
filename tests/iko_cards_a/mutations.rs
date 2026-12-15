use super::*;

#[test]
fn casting_mutators_as_normal_creatures_neither_merges_nor_fires_a_mutation_trigger() {
    let p = Player::P0;
    for (name, price, body, keyword) in [
        ("Cubwarden", [1, 0, 0, 0, 0, 3], (3, 5), Keywords::LIFELINK),
        (
            "Huntmaster Liger",
            [1, 0, 0, 0, 0, 3],
            (3, 4),
            Keywords::NONE,
        ),
        (
            "Majestic Auricorn",
            [1, 0, 0, 0, 0, 4],
            (4, 4),
            Keywords::VIGILANCE,
        ),
        ("Vulpikeet", [1, 0, 0, 0, 0, 3], (2, 3), Keywords::FLYING),
        ("Archipelagore", [0, 2, 0, 0, 0, 5], (7, 7), Keywords::NONE),
        (
            "Dreamtail Heron",
            [0, 1, 0, 0, 0, 4],
            (3, 4),
            Keywords::FLYING,
        ),
        (
            "Pouncing Shoreshark",
            [0, 1, 0, 0, 0, 4],
            (4, 3),
            Keywords::FLASH,
        ),
        (
            "Sea-Dasher Octopus",
            [0, 2, 0, 0, 0, 1],
            (2, 2),
            Keywords::FLASH,
        ),
    ] {
        let mut g = scenario(p);
        let host = field(&mut g, p, "Mysterious Egg");
        let foe = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
        let id = deploy(&mut g, name, price);
        assert_eq!(stats(&g, id), body, "{name}");
        assert_eq!(g.keywords(id), Keywords::MUTATE.union(keyword));
        assert_eq!(g.state.objects.len(), id as usize + 1);
        assert_eq!(g.state.players[p.index()].life, STARTING_LIFE);
        assert_eq!(g.hand_count(p), 0);
        assert_eq!(stats(&g, host), (0, 2));
        assert!(!g.object_view(foe).tapped);
        assert!(g.observe(p).merged_permanents.is_empty());
    }
}

#[test]
fn both_sides_of_the_egg_and_vulpikeet_pair_add_separate_counters_on_each_merge() {
    let p = Player::P0;
    let mut root = scenario(p);
    let egg = deploy(&mut root, "Mysterious Egg", [0, 0, 0, 0, 0, 1]);
    assert_eq!(stats(&root, egg), (0, 2));
    assert_eq!(root.keywords(egg), Keywords::NONE);
    let bird = hand(&mut root, p, "Vulpikeet");
    let human = field(&mut root, p, "Checkpoint Officer");
    let enemy = put(&mut root, p.other(), "Bear Cub", Zone::Battlefield);
    root.state.players[p.index()].mana = [1, 0, 0, 0, 0, 2];
    act(&mut root, mutate_action(bird, white(2)));
    reject(&mut root, target(human));
    reject(&mut root, target(enemy));
    act(&mut root, target(egg));
    complete(&mut root);
    pass_pair(&mut root);
    let original = root.object_ref(egg);
    for viewer in [p, p.other()] {
        assert_eq!(
            root.observe(viewer).mutation_placement.unwrap().target,
            original
        );
    }
    for on_top in [true, false] {
        let mut g = branch(root.clone(), Action::ChooseMutationPlacement { on_top });
        order_triggers(&mut g);
        assert_eq!(g.state.stack.len(), 2);
        settle(&mut g);
        assert_eq!(g.counter_count(egg, CounterKind::PlusOne), 2);
        assert_eq!(stats(&g, egg), if on_top { (4, 5) } else { (2, 4) });
        assert!(g.keywords(egg).contains(Keywords::FLYING));
        merge(&mut g, egg, "Majestic Auricorn", white(3), true);
        assert_eq!(g.state.stack.len(), 3);
        settle(&mut g);
        assert_eq!(g.object_ref(egg), original);
        assert_eq!(g.mutation_count(original), 2);
        assert_eq!(g.counter_count(egg, CounterKind::PlusOne), 4);
        assert_eq!(stats(&g, egg), (8, 8));
        assert!(
            g.keywords(egg)
                .contains(Keywords::FLYING.union(Keywords::VIGILANCE))
        );
        assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 4);
    }
}

#[test]
fn cubwarden_makes_two_lifelink_cats_per_merge_and_retains_its_keyword_underneath() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let cost = ManaCost {
        generic: 2,
        colored: [2, 0, 0, 0, 0, 0],
    };
    let cubwarden = merge(&mut g, host, "Cubwarden", cost, false);
    settle(&mut g);
    assert_eq!(stats(&g, host), (2, 2));
    assert!(g.keywords(host).contains(Keywords::LIFELINK));
    let cats = [cubwarden + 1, cubwarden + 2];
    assert_eq!(g.state.objects.len(), cubwarden as usize + 3);
    for id in cats {
        let cat = g.object_view(id);
        assert!(cat.is_token() && cat.has_subtype("Cat") && !cat.tapped);
        assert_eq!(
            (cat.power, cat.toughness, cat.colors, cat.controller),
            (1, 1, 1, p)
        );
        assert!(cat.keywords.contains(Keywords::LIFELINK));
        g.state.objects[id as usize].summoning_sick = false;
    }
    let second = merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
    settle(&mut g);
    assert_eq!(g.state.objects.len(), second as usize + 3);
    declare(&mut g, &[host, cats[0], cats[1]]);
    advance(&mut g, |game| game.state.step == Step::Main2);
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE + 4);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn auricorn_rewards_the_permanent_controller_but_does_not_reward_fallback_entry() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    g.change_controller(g.object_ref(host), p.other());
    let auricorn = hand(&mut g, p, "Majestic Auricorn");
    announce_mutate(&mut g, auricorn, host, white(3));
    let mut stale = g.clone();
    stale.move_object(host, Zone::Exile);
    stale.move_object(host, Zone::Battlefield);
    settle(&mut stale);
    assert_eq!(stale.object_view(auricorn).zone, Zone::Battlefield);
    assert_eq!(stale.state.players[p.index()].life, STARTING_LIFE);
    assert_eq!(stale.state.players[p.other().index()].life, STARTING_LIFE);
    pass_pair(&mut g);
    assert_eq!(g.actor(), Some(p));
    act(&mut g, Action::ChooseMutationPlacement { on_top: false });
    settle(&mut g);
    assert_eq!(g.object_view(host).controller, p.other());
    assert_eq!(g.state.players[p.index()].life, STARTING_LIFE);
    assert_eq!(g.state.players[p.other().index()].life, STARTING_LIFE + 4);
}

#[test]
fn liger_uses_the_new_mutation_total_for_queued_triggers_even_if_the_permanent_leaves() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let friend = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let opponent = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    merge(&mut g, host, "Huntmaster Liger", white(2), true);
    assert_eq!(g.state.stack.len(), 1);
    merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
    assert_eq!(g.state.stack.len(), 2);
    let mut gone = g.clone();
    let unsummon = put(&mut gone, p, "Unsummon", Zone::Hand);
    gone.state.players[p.index()].mana = [0, 1, 0, 0, 0, 0];
    cast(&mut gone, unsummon, Some(Target::Card(host)));
    pass_pair(&mut gone);
    assert_eq!(gone.object_view(host).zone, Zone::Hand);
    settle(&mut gone);
    assert_eq!(stats(&gone, friend), (6, 6));
    pass_pair(&mut g);
    assert_eq!(stats(&g, friend), (4, 4));
    let late = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(stats(&g, friend), (6, 6));
    assert_eq!(stats(&g, late), (4, 4));
    assert_eq!(stats(&g, opponent), (2, 2));
    assert_eq!(stats(&g, host), (3, 4));
    next_main(&mut g);
    assert_eq!(stats(&g, friend), (2, 2));
    assert_eq!(stats(&g, late), (2, 2));
}

#[test]
fn herons_draw_even_if_the_merged_cat_dies_and_only_one_soldier_is_created() {
    let p = Player::P0;
    for top in [true, false] {
        let mut g = scenario(p);
        let host = field(&mut g, p, "Garrison Cat");
        let heron = merge(&mut g, host, "Dreamtail Heron", blue(3), top);
        assert!(g.keywords(host).contains(Keywords::FLYING));
        assert_eq!(g.state.stack.len(), 1);
        let murder = put(&mut g, p.other(), "Murder", Zone::Hand);
        let count = g.state.objects.len();
        act(&mut g, Action::Pass);
        cast(&mut g, murder, Some(Target::Card(host)));
        pass_pair(&mut g);
        order_departure(&mut g);
        settle(&mut g);
        assert_eq!(g.object_view(heron).zone, Zone::Graveyard);
        assert_eq!(g.object_view(host).zone, Zone::Graveyard);
        assert_eq!(g.hand_count(p), 1);
        assert_eq!(g.state.objects.len(), count + 1);
        assert!(g.object_view(count as CardId).has_subtype("Soldier"));
    }
}

#[test]
fn archipelagore_can_choose_zero_or_up_to_the_actual_mutation_count() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let a = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let b = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let extra = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    merge(&mut g, host, "Archipelagore", blue(5), true);
    let mut one = g.clone();
    act(&mut one, target(a));
    reject(&mut one, target(b));
    complete(&mut one);
    settle(&mut one);
    assert!(one.object_view(a).tapped);
    act(&mut g, Action::FinishTargets);
    settle(&mut g);
    assert!(!g.object_view(a).tapped && !g.object_view(b).tapped);
    g.state.objects[b as usize].tapped = true;
    merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
    act(&mut g, target(a));
    reject(&mut g, target(a));
    act(&mut g, target(b));
    reject(&mut g, target(extra));
    complete(&mut g);
    let mut partial = g.clone();
    partial.move_object(b, Zone::Exile);
    partial.move_object(b, Zone::Battlefield);
    settle(&mut partial);
    assert!(!partial.object_view(b).tapped && partial.object_view(a).tapped);
    settle(&mut g);
    assert!(g.object_view(a).tapped && g.object_view(b).tapped);
    next_main(&mut g);
    assert!(g.object_view(b).tapped);
    next_main(&mut g);
    assert!(g.object_view(a).tapped);
    next_main(&mut g);
    assert!(!g.object_view(b).tapped);
    next_main(&mut g);
    assert!(!g.object_view(a).tapped);
}

#[test]
fn shoreshark_uses_flash_and_binds_an_opposing_target_before_the_optional_return() {
    let p = Player::P1;
    let mut g = scenario(p.other());
    let host = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let stolen = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    g.change_controller(g.object_ref(stolen), p.other());
    act(&mut g, Action::Pass);
    merge(&mut g, host, "Pouncing Shoreshark", blue(3), true);
    assert_eq!(stats(&g, host), (4, 3));
    reject(&mut g, target(host));
    reject(&mut g, Action::ChooseOptional { accept: false });
    act(&mut g, target(stolen));
    complete(&mut g);
    let mut stale = g.clone();
    stale.change_controller(stale.object_ref(stolen), p);
    settle(&mut stale);
    assert_eq!(stale.object_view(stolen).zone, Zone::Battlefield);
    pass_pair(&mut g);
    for accept in [false, true] {
        let mut result = g.clone();
        act(&mut result, Action::ChooseOptional { accept });
        settle(&mut result);
        assert_eq!(result.hand_count(p), usize::from(accept));
        assert_eq!(result.hand_count(p.other()), 0);
        assert_eq!(
            result.object_view(stolen).zone,
            if accept {
                Zone::Hand
            } else {
                Zone::Battlefield
            }
        );
    }
}

#[test]
fn a_flash_octopus_joins_an_attacker_and_only_combat_damage_to_a_player_draws() {
    let p = Player::P1;
    let mut g = scenario(p);
    let host = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    declare(&mut g, &[host]);
    pass_pair(&mut g);
    act(&mut g, Action::FinishBlockers);
    merge(&mut g, host, "Sea-Dasher Octopus", blue(1), false);
    assert!(g.object_view(host).attacking);
    assert_eq!(stats(&g, host), (3, 3));
    let mut other = g.clone();
    let walker = put(
        &mut other,
        p.other(),
        "The Eternal Wanderer",
        Zone::Battlefield,
    );
    other.add_counter(walker, CounterKind::Loyalty, 5);
    other.apply_damage_batch(&[
        DamageEvent {
            source: other.damage_source(host),
            target: Target::Card(walker),
            amount: 1,
            combat: true,
            preventable: true,
        },
        DamageEvent {
            source: other.damage_source(host),
            target: Target::Player(p.other()),
            amount: 1,
            combat: false,
            preventable: true,
        },
    ]);
    other.prepare_triggers();
    assert!(other.state.stack.is_empty());
    advance(&mut g, |game| game.state.step == Step::Main2);
    assert_eq!(g.state.players[p.other().index()].life, STARTING_LIFE - 3);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn symbiote_reduces_either_casting_route_and_loots_even_when_the_creature_is_countered() {
    let p = Player::P0;
    for alternative in [false, true] {
        let mut g = scenario(p);
        let frog = deploy(&mut g, "Pollywog Symbiote", [0, 1, 0, 0, 0, 1]);
        assert_eq!(stats(&g, frog), (1, 3));
        let host = deploy(&mut g, "Bear Cub", [0, 0, 0, 0, 1, 1]);
        let reserve = put(&mut g, p, "Forest", Zone::Hand);
        let incoming = put(&mut g, p, "Island", Zone::Library);
        let spell = hand(&mut g, p, "Vulpikeet");
        let answer = put(&mut g, p.other(), "Essence Scatter", Zone::Hand);
        g.state.players[p.index()].mana = [1, 0, 0, 0, 0, if alternative { 1 } else { 2 }];
        if alternative {
            announce_mutate(&mut g, spell, host, white(2));
        } else {
            cast(&mut g, spell, None);
        }
        assert_eq!(g.state.players[p.index()].mana, [0; 6]);
        assert_eq!(g.state.stack.len(), 2);
        act(&mut g, Action::Pass);
        cast(&mut g, answer, Some(Target::Spell(spell)));
        pass_pair(&mut g);
        assert_eq!(g.object_view(spell).zone, Zone::Graveyard);
        pass_pair(&mut g);
        assert_eq!(g.object_view(incoming).zone, Zone::Hand);
        assert!(
            !g.observe(p.other())
                .objects
                .iter()
                .any(|o| o.id == incoming || o.id == reserve)
        );
        act(&mut g, Action::Discard { card: incoming });
        settle(&mut g);
        assert_eq!(g.object_view(incoming).zone, Zone::Graveyard);
        assert_eq!(g.object_view(reserve).zone, Zone::Hand);
        assert_eq!(g.hand_count(p), 1);
    }
}

#[test]
fn two_symbiotes_reduce_only_generic_mana_and_loot_twice_in_order_before_merging() {
    let p = Player::P0;
    let mut g = scenario(p);
    let host = field(&mut g, p, "Pollywog Symbiote");
    field(&mut g, p, "Pollywog Symbiote");
    let spell = hand(&mut g, p, "Vulpikeet");
    let cost = white(2);
    g.state.players[0].mana = [0, 0, 0, 0, 0, 1];
    reject(&mut g, mutate_action(spell, cost));
    g.state.players[0].mana = [1, 0, 0, 0, 0, 0];
    put(&mut g, p, "Forest", Zone::Hand);
    announce_mutate(&mut g, spell, host, cost);
    order_triggers(&mut g);
    assert_eq!(g.state.players[0].mana, [0; 6]);
    assert_eq!(g.state.stack.len(), 3);
    for _ in 0..2 {
        let drawn = g.top_library_card(p).unwrap();
        pass_pair(&mut g);
        act(&mut g, Action::Discard { card: drawn });
    }
    assert_eq!(g.object_view(spell).zone, Zone::Stack);
    pass_pair(&mut g);
    act(&mut g, Action::ChooseMutationPlacement { on_top: false });
    settle(&mut g);
    assert_eq!(g.counter_count(host, CounterKind::PlusOne), 1);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 2);
}
