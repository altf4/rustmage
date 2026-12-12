use super::*;

#[test]
fn ecstatic_awakener_and_heirloom_mirror_pay_before_transforming() {
    let p = Player::P1;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Ecstatic Awakener", Zone::Battlefield);
    reject(&mut g, activation(source, 0));
    let bear = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    act(&mut g, activation(source, 0));
    costs(&mut g, &[bear]);
    put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    reject(&mut g, activation(source, 0));
    assert_eq!(g.object_view(bear).zone, Zone::Graveyard);
    settle(&mut g);
    let back = g.object_view(source).card;
    assert_eq!(back, Card::from_name("Awoken Demon").unwrap());
    assert!(!back.has_rules_abilities());
    assert_eq!((stats(&g, source), g.hand_count(p)), ((4, 4), 1));
    let mut g = scenario(p);
    let mirror = put(&mut g, p, "Heirloom Mirror", Zone::Battlefield);
    reject(&mut g, activation(mirror, 0));
    g.add_counter(mirror, CounterKind::PlusOne, 1);
    for i in 1..=3 {
        g.state.objects[mirror as usize].tapped = false;
        let card = put(&mut g, p, "Island", Zone::Hand);
        let library = g.state.players[p.index()].library.len();
        act(&mut g, activation(mirror, 0));
        costs(&mut g, &[card]);
        assert_eq!(life(&g, p), 20 - i);
        assert!(g.object_view(mirror).tapped);
        assert_eq!(g.object_view(card).zone, Zone::Graveyard);
        settle(&mut g);
        assert_eq!(g.state.players[p.index()].library.len(), library - 2);
        assert_eq!(
            g.counter_count(mirror, CounterKind::Ritual),
            if i == 3 { 0 } else { i as u64 }
        );
    }
    assert_eq!(
        g.object_view(mirror).card,
        Card::from_name("Inherited Fiend").unwrap()
    );
    assert!(g.keywords(mirror).contains(Keywords::FLYING));
    assert_eq!(stats(&g, mirror), (5, 5));
    let exiled = put(&mut g, p.other(), "Hill Giant", Zone::Graveyard);
    act(&mut g, activation(mirror, 0));
    choose_target(&mut g, Target::Card(exiled));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(
        (g.object_view(exiled).zone, stats(&g, mirror)),
        (Zone::Exile, (6, 6))
    );
}

#[test]
fn jerren_creates_humans_grants_lifelink_and_transforms_only_at_thirteen() {
    let p = Player::P0;
    let mut g = scenario(p);
    let jerren = cast_named(&mut g, p, "Jerren, Corrupted Bishop", None);
    settle(&mut g);
    let first = tokens(&g, p, 5254)[0];
    assert_eq!(life(&g, p), 19);
    act(&mut g, activation(jerren, 0));
    choose_target(&mut g, Target::Card(first));
    pay(&mut g);
    settle(&mut g);
    assert!(g.keywords(first).contains(Keywords::LIFELINK));
    g.move_object(first, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(life(&g, p), 19);
    let kindred = put(&mut g, p, "Firdoch Core", Zone::Battlefield);
    g.move_object(kindred, Zone::Graveyard);
    g.prepare_triggers();
    settle(&mut g);
    assert_eq!(life(&g, p), 18);
    let second = tokens(&g, p, 5254)[0];
    step(&mut g, Step::End);
    assert!(g.state.stack.is_empty());
    g.state.players[p.index()].life = 13;
    step(&mut g, Step::End);
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionMana);
    settle(&mut decline);
    assert_eq!(stats(&decline, jerren), (2, 3));
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    settle(&mut g);
    assert_eq!(
        g.object_view(jerren).card,
        Card::from_name("Ormendahl, the Corrupter").unwrap()
    );
    assert!(
        g.keywords(jerren).contains(
            Keywords::FLYING
                .union(Keywords::LIFELINK)
                .union(Keywords::TRAMPLE)
        )
    );
    act(&mut g, activation(jerren, 0));
    costs(&mut g, &[second]);
    settle(&mut g);
    assert_eq!((g.hand_count(p), tokens(&g, p, 5254).len()), (1, 0));
}

#[test]
fn mask_of_griselbrand_pays_the_bearers_last_known_power_and_draws_that_many() {
    let p = Player::P0;
    let mut g = scenario(p);
    let mask = put(&mut g, p, "Mask of Griselbrand", Zone::Battlefield);
    let bearer = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    act(&mut g, activation(mask, 0));
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    choose_target(&mut g, Target::Card(bearer));
    pay(&mut g);
    settle(&mut g);
    assert!(
        g.keywords(bearer)
            .contains(Keywords::FLYING.union(Keywords::LIFELINK))
    );
    cast_named(&mut g, p, "Giant Growth", Some(Target::Card(bearer)));
    settle(&mut g);
    g.move_object(bearer, Zone::Graveyard);
    g.give_priority();
    g.prepare_triggers();
    pair(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::DeclineResolutionLife);
    settle(&mut decline);
    assert_eq!((life(&decline, p), decline.hand_count(p)), (20, 0));
    act(&mut g, Action::PayResolutionLife);
    settle(&mut g);
    assert_eq!((life(&g, p), g.hand_count(p)), (14, 6));
}

#[test]
fn the_meathook_massacre_uses_its_cast_x_and_each_death_controller() {
    let p = Player::P1;
    let mut g = scenario(p);
    let mine = put(&mut g, p, "Bear Cub", Zone::Battlefield);
    let theirs = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let big = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let enchantment = put(&mut g, p, "The Meathook Massacre", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card: enchantment });
    act(&mut g, Action::ChooseX { value: 2 });
    pay(&mut g);
    resolve(&mut g);
    assert_eq!(
        (g.object_view(mine).zone, g.object_view(theirs).zone),
        (Zone::Graveyard, Zone::Graveyard)
    );
    assert_eq!(stats(&g, big), (1, 1));
    assert_eq!((life(&g, p), life(&g, p.other())), (21, 19));
}

#[test]
fn necrosynthesis_grants_the_bearer_counters_and_uses_its_last_power_for_a_private_choice() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let other = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    cast_named(&mut g, p, "Necrosynthesis", Some(Target::Card(bearer)));
    settle(&mut g);
    g.move_object(other, Zone::Graveyard);
    g.prepare_triggers();
    assert_eq!(g.state.stack.last().unwrap().controller, p.other());
    settle(&mut g);
    assert_eq!(g.counter_count(bearer, CounterKind::PlusOne), 1);
    g.move_object(bearer, Zone::Graveyard);
    g.give_priority();
    g.prepare_triggers();
    pair(&mut g);
    assert!(
        g.observe(p.other())
            .library_selection
            .is_none_or(|v| v.candidates.is_empty())
    );
    assert_eq!(g.observe(p).library_selection.unwrap().candidates.len(), 3);
    choose(&mut g, |a| matches!(a, Action::SelectLibrary { .. }));
    if g.legal_actions().contains(&Action::FinishLibrarySelection) {
        act(&mut g, Action::FinishLibrarySelection);
    }
    settle(&mut g);
    assert_eq!(g.hand_count(p), 1);
}

#[test]
fn flame_channeler_and_geistflame_reservoir_turn_spell_events_into_spendable_counters() {
    let p = Player::P0;
    let mut g = scenario(p);
    let source = put(&mut g, p, "Flame Channeler", Zone::Battlefield);
    let reservoir = put(&mut g, p, "Geistflame Reservoir", Zone::Battlefield);
    for _ in 0..2 {
        cast_named(&mut g, p, "Shock", Some(Target::Player(p)));
        resolve(&mut g);
    }
    assert_eq!(
        g.object_view(source).card,
        Card::from_name("Embodiment of Flame").unwrap()
    );
    assert_eq!(
        (
            g.counter_count(source, CounterKind::Flame),
            g.counter_count(reservoir, CounterKind::Charge)
        ),
        (1, 2)
    );
    let land = put(&mut g, p, "Mountain", Zone::Library);
    act(
        &mut g,
        Action::AnnounceActivate {
            card: source,
            ability: 0,
            counter_payment: Counters::of(CounterKind::Flame, 1),
        },
    );
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(land).zone, Zone::Exile);
    act(&mut g, Action::PlayLand { card: land });
    assert_eq!(g.counter_count(source, CounterKind::Flame), 0);
    let mut impulse = g.clone();
    let other = put(&mut impulse, p, "Shock", Zone::Library);
    act(&mut impulse, activation(reservoir, 1));
    pay(&mut impulse);
    settle(&mut impulse);
    assert_eq!(
        (
            impulse.object_view(other).zone,
            impulse.counter_count(reservoir, CounterKind::Charge)
        ),
        (Zone::Exile, 2)
    );
    act(&mut impulse, Action::AnnounceExile { card: other });
    choose_target(&mut impulse, Target::Player(p.other()));
    pay(&mut impulse);
    resolve(&mut impulse);
    assert_eq!(life(&impulse, p.other()), 18);
    act(&mut g, activation(reservoir, 0));
    reject(&mut g, Action::ChooseSourceCounterAmount { amount: 3 });
    act(&mut g, Action::ChooseSourceCounterAmount { amount: 2 });
    choose_target(&mut g, Target::Player(p.other()));
    pay(&mut g);
    assert_eq!(g.counter_count(reservoir, CounterKind::Charge), 0);
    g.move_object(reservoir, Zone::Graveyard);
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 18);
}

#[test]
fn smoldering_egg_counts_only_mana_spent_and_ashmouth_burns_on_later_spell_casts() {
    let p = Player::P1;
    let mut g = scenario(p);
    let egg = put(&mut g, p, "Smoldering Egg", Zone::Battlefield);
    g.add_counter(egg, CounterKind::PlusOne, 1);
    assert!(g.keywords(egg).contains(Keywords::DEFENDER));
    for expected in [3, 6] {
        cast_named(&mut g, p, "Divination", None);
        settle(&mut g);
        assert_eq!(g.counter_count(egg, CounterKind::Ember), expected);
    }
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    settle(&mut g);
    assert_eq!(
        g.object_view(egg).card,
        Card::from_name("Ashmouth Dragon").unwrap()
    );
    assert_eq!(g.counter_count(egg, CounterKind::Ember), 0);
    assert_eq!(stats(&g, egg), (5, 5));
    assert!(g.keywords(egg).contains(Keywords::FLYING));
    cast_named(&mut g, p, "Shock", Some(Target::Player(p.other())));
    choose_target(&mut g, Target::Player(p.other()));
    settle(&mut g);
    assert_eq!(life(&g, p.other()), 14);
}
