use super::*;

#[test]
fn change_of_fortune_counts_the_whole_turn_and_daybreak_pumps_only_its_target() {
    let p = Player::P0;
    let mut g = scenario(p);
    let before = put(&mut g, p, "Shock", Zone::Hand);
    g.discard_batch(&[before], None);
    let hand = ["Mountain", "Island"].map(|s| put(&mut g, p, s, Zone::Hand));
    cast_named(&mut g, p, "Change of Fortune", None);
    pass_pair(&mut g);
    for card in hand {
        act(&mut g, Action::Discard { card });
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 3);
    for id in hand {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let warrior = cast_named(&mut g, p, "Daybreak Combatants", None);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Card(bear));
    settle(&mut g);
    assert_eq!(stats(&g, bear), (4, 2));
    assert_eq!(stats(&g, warrior), (2, 2));
    assert!(g.keywords(warrior).contains(Keywords::HASTE));
}

#[test]
fn festival_bolt_pyres_and_rending_flame_observe_permanent_types_and_controllers() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "The Wandering Emperor",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 4);
    cast_named(&mut g, p, "End the Festivities", None);
    settle(&mut g);
    assert_eq!(g.object_view(mine).damage, 0);
    assert_eq!(g.object_view(theirs).damage, 1);
    assert_eq!(g.counter_count(walker, CounterKind::Loyalty), 3);
    assert_eq!(life_total(&g, p.other()), 19);
    cast_named(&mut g, p, "Flame-Blessed Bolt", Some(Target::Card(theirs)));
    settle(&mut g);
    assert_eq!(g.object_view(theirs).zone, Zone::Exile);
    let spirit = put(
        &mut g,
        p.other(),
        "Kami of Terrible Secrets",
        Zone::Battlefield,
    );
    cast_named(&mut g, p, "Rending Flame", Some(Target::Card(spirit)));
    settle(&mut g);
    assert_eq!(g.object_view(spirit).zone, Zone::Graveyard);
    assert_eq!(life_total(&g, p.other()), 17);
    cast_named(&mut g, p, "Rending Flame", Some(Target::Card(walker)));
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 17);
    let fire = put(&mut g, p, "Pyre Spawn", Zone::Battlefield);
    g.move_object(fire, Zone::Graveyard);
    g.prepare_triggers();
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 14);
}

#[test]
fn wolves_count_each_wolf_once_and_wolfrider_exiles_three_exact_cards() {
    let p = Player::P1;
    let mut g = scenario(p);
    let hungry = put(&mut g, p, "Hungry Ridgewolf", Zone::Battlefield);
    assert_eq!(stats(&g, hungry), (2, 2));
    let rune = put(&mut g, p, "Runebound Wolf", Zone::Battlefield);
    assert_eq!(stats(&g, hungry), (3, 2));
    assert!(g.keywords(hungry).contains(Keywords::TRAMPLE));
    put(&mut g, p, "Three Tree Mascot", Zone::Battlefield);
    act(&mut g, activation(rune, 0));
    choose_target(&mut g, Target::Player(p.other()));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 17);
    let rider = put(&mut g, p, "Kessig Wolfrider", Zone::Battlefield);
    reject(&mut g, activation(rider, 0));
    let graves = ["Forest", "Swamp", "Island"].map(|n| put(&mut g, p, n, Zone::Graveyard));
    act(&mut g, activation(rider, 0));
    pay_with(&mut g, &graves);
    settle(&mut g);
    assert!(g.object_view(rider).tapped);
    for id in graves {
        assert_eq!(g.object_view(id).zone, Zone::Exile);
    }
    assert_eq!(tokens(&g, p, Card::from_catalogue_id(7805)).len(), 1);
    let wolf = put(&mut g, p, "Lightning Wolf", Zone::Battlefield);
    let mut off = g.clone();
    off.state.step = Step::Upkeep;
    reject(&mut off, activation(wolf, 0));
    act(&mut g, activation(wolf, 0));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(wolf).contains(Keywords::FIRST_STRIKE));
}
#[test]
fn olivias_attendants_and_lacerate_flesh_create_blood_from_actual_damage() {
    let p = Player::P0;
    let mut g = scenario(p);
    let a = put(&mut g, p, "Olivia's Attendants", Zone::Battlefield);
    assert!(g.keywords(a).contains(Keywords::MENACE));
    act(&mut g, activation(a, 0));
    choose_target(&mut g, Target::Player(p.other()));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(life_total(&g, p.other()), 19);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
    for shield in [true, false] {
        let bear = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
        if shield {
            g.add_counter(bear, CounterKind::Shield, 1);
        }
        cast_named(&mut g, p, "Lacerate Flesh", Some(Target::Card(bear)));
        settle(&mut g);
        assert_eq!(tokens(&g, p, BLOOD).len(), if shield { 1 } else { 3 });
    }
}
#[test]
fn the_hearse_taps_exactly_two_creatures_and_statuette_animates_after_a_blood_sacrifice() {
    let p = Player::P1;
    let mut g = scenario(p);
    let vehicle = put(&mut g, p, "Honeymoon Hearse", Zone::Battlefield);
    let a = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    reject(&mut g, activation(vehicle, 0));
    let b = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.state.objects[b as usize].summoning_sick = true;
    act(&mut g, activation(vehicle, 0));
    pay_with(&mut g, &[a, b]);
    settle(&mut g);
    assert!(g.object_view(a).tapped && g.object_view(b).tapped);
    assert_eq!(stats(&g, vehicle), (5, 5));
    assert!(g.keywords(vehicle).contains(Keywords::TRAMPLE));
    let statue = cast_named(&mut g, p, "Sanguine Statuette", None);
    settle(&mut g);
    let blood = tokens(&g, p, BLOOD)[0];
    g.sacrifice_batch(&[(p, blood)]);
    g.prepare_triggers();
    pass_pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert!(!decline.has_subtype(statue, "Vampire"));
    act(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(stats(&g, statue), (3, 3));
    assert!(g.has_subtype(statue, "Vampire"));
    assert!(g.keywords(statue).contains(Keywords::HASTE));
}
#[test]
fn blood_hypnotist_limits_blocking_once_and_celebrant_has_first_strike_only_while_attacking() {
    let p = Player::P1;
    let mut g = scenario(p);
    let vampire = put(&mut g, p, "Blood Petal Celebrant", Zone::Battlefield);
    let hypnotist = put(&mut g, p, "Blood Hypnotist", Zone::Battlefield);
    assert!(g.keywords(hypnotist).contains(Keywords::CANT_BLOCK));
    assert!(!g.keywords(vampire).contains(Keywords::FIRST_STRIKE));
    let blocker = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let b = spawn(&mut g, p, BLOOD, Zone::Battlefield);
    g.sacrifice_batch(&[(p, b)]);
    g.prepare_triggers();
    choose_target(&mut g, Target::Card(blocker));
    settle(&mut g);
    let other = spawn(&mut g, p, BLOOD, Zone::Battlefield);
    g.sacrifice_batch(&[(p, other)]);
    g.prepare_triggers();
    assert!(g.state.stack.is_empty());
    declared_attack(&mut g, &[vampire]);
    assert!(g.keywords(vampire).contains(Keywords::FIRST_STRIKE));
    pass_pair(&mut g);
    reject(
        &mut g,
        Action::Block {
            blocker,
            attacker: vampire,
        },
    );
    g.move_object(vampire, Zone::Graveyard);
    g.state.pending = Pending::Priority;
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(tokens(&g, p, BLOOD).len(), 1);
}
#[test]
fn magma_pummeler_spends_real_counters_and_manaform_tracks_the_exact_illusion() {
    let p = Player::P0;
    let mut g = scenario(p);
    let magma = put(&mut g, p, "Magma Pummeler", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: magma });
    act(&mut g, Action::ChooseX { value: 3 });
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.counter_count(magma, CounterKind::PlusOne), 3);
    cast_named(&mut g, p, "Rending Flame", Some(Target::Card(magma)));
    pass_pair(&mut g);
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(g.object_view(magma).zone, Zone::Graveyard);
    assert_eq!(life_total(&g, p.other()), 17);
    let dragon = put(&mut g, p, "Manaform Hellkite", Zone::Battlefield);
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    settle(&mut g);
    let token = tokens(&g, p, Card::from_catalogue_id(7803))[0];
    assert_eq!(stats(&g, token), (1, 1));
    assert!(
        g.keywords(token)
            .contains(Keywords::FLYING.union(Keywords::HASTE))
    );
    g.move_object(dragon, Zone::Graveyard);
    step(&mut g, Step::End);
    settle(&mut g);
    assert_ne!(g.object_view(token).zone, Zone::Battlefield);
}
#[test]
fn dominating_vampire_checks_live_mana_value_and_markov_retribution_pumps_before_the_bite() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Blood Hypnotist", Zone::Battlefield);
    let prey = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    g.state.objects[prey as usize].tapped = true;
    let lord = cast_named(&mut g, p, "Dominating Vampire", None);
    pass_pair(&mut g);
    choose_target(&mut g, Target::Card(prey));
    let mut lost = g.clone();
    lost.move_object(source, Zone::Graveyard);
    settle(&mut lost);
    assert_eq!(lost.object_view(prey).controller, p.other());
    settle(&mut g);
    assert_eq!(g.object_view(prey).controller, p);
    assert!(!g.object_view(prey).tapped);
    assert!(g.keywords(prey).contains(Keywords::HASTE));
    let giant = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let spell = put(&mut g, p, "Markov Retribution", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: spell });
    act(&mut g, Action::ChooseMode { mode: 2 });
    choose_target(&mut g, Target::Card(lord));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(lord),
        },
    );
    choose_target(&mut g, Target::Card(giant));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(stats(&g, lord), (4, 3));
    assert_eq!(g.object_view(giant).zone, Zone::Graveyard);
}
#[test]
fn stensia_uprising_counts_after_its_human_enters_and_targets_only_after_sacrifice() {
    let p = Player::P0;
    for lands in [10, 11, 12] {
        let mut g = scenario(p);
        let enchantment = put(&mut g, p, "Stensia Uprising", Zone::Battlefield);
        for _ in 0..lands {
            put(&mut g, p, "Mountain", Zone::Battlefield);
        }
        step(&mut g, Step::End);
        pass_pair(&mut g);
        assert_eq!(tokens(&g, p, Card::from_catalogue_id(7804)).len(), 1);
        if lands == 11 {
            let object = g.object_ref(enchantment);
            act(&mut g, Action::Sacrifice { object });
            choose_target(&mut g, Target::Player(p.other()));
            settle(&mut g);
            assert_eq!(life_total(&g, p.other()), 13);
            assert_eq!(g.object_view(enchantment).zone, Zone::Graveyard);
        } else {
            assert!(matches!(g.state.pending, Pending::Priority));
            assert_eq!(life_total(&g, p.other()), 20);
        }
    }
}
