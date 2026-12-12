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

#[test]
fn strangler_returns_under_its_controller_on_an_opposing_creature_or_planeswalker() {
    let p = Player::P1;
    let mut g = scenario(p);
    let strangler = put(&mut g, p.other(), "Vengeful Strangler", Zone::Battlefield);
    g.record_control(g.object_ref(strangler), p, None);
    let own = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    let enemy = put(&mut g, p.other(), "Grizzly Bears", Zone::Battlefield);
    let walker = put(
        &mut g,
        p.other(),
        "Ajani, Caller of the Pride",
        Zone::Battlefield,
    );
    g.add_counter(walker, CounterKind::Loyalty, 3);
    let mut combat = g.clone();
    combat.state.active = p.other();
    attack(&mut combat, &[enemy]);
    pair(&mut combat);
    reject(
        &mut combat,
        Action::Block {
            blocker: strangler,
            attacker: enemy,
        },
    );
    g.move_object(strangler, Zone::Graveyard);
    g.prepare_triggers();
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(own),
        },
    );
    for id in [walker, enemy] {
        let mut branch = g.clone();
        choose_target(&mut branch, Target::Card(id));
        let mut gone = branch.clone();
        gone.move_object(strangler, Zone::Exile);
        gone.move_object(strangler, Zone::Graveyard);
        settle(&mut gone);
        assert_eq!(gone.object_view(strangler).zone, Zone::Graveyard);
        settle(&mut branch);
        let aura = branch.object_view(strangler);
        assert_eq!(
            (aura.card, aura.zone, aura.owner, aura.controller),
            (
                Card::from_name("Strangling Grasp").unwrap(),
                Zone::Battlefield,
                p.other(),
                p
            )
        );
        assert_eq!(aura.attached_to, Some(branch.object_ref(id)));
        step(&mut branch, Step::Upkeep);
        pair(&mut branch);
        assert_eq!(branch.actor(), Some(p.other()));
        let object = branch.object_ref(id);
        act(&mut branch, Action::Sacrifice { object });
        settle(&mut branch);
        assert_eq!(
            (
                branch.object_view(id).zone,
                branch.object_view(strangler).zone,
                life(&branch, p.other())
            ),
            (Zone::Graveyard, Zone::Graveyard, 19)
        );
    }
}

#[test]
fn spectral_adversary_can_phase_the_grasps_bearer_in_response_to_its_upkeep() {
    let p = Player::P0;
    let mut g = scenario(p);
    let bearer = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let strangler = put(&mut g, p, "Vengeful Strangler", Zone::Battlefield);
    g.move_object(strangler, Zone::Graveyard);
    g.prepare_triggers();
    choose_target(&mut g, Target::Card(bearer));
    settle(&mut g);
    assert_eq!(
        g.object_view(strangler).attached_to,
        Some(g.object_ref(bearer))
    );
    step(&mut g, Step::Upkeep);
    act(&mut g, Action::Pass);
    let adversary = cast_named(&mut g, p.other(), "Spectral Adversary", None);
    pair(&mut g);
    pair(&mut g);
    act(&mut g, Action::ChooseX { value: 1 });
    choose(&mut g, |a| matches!(a, Action::PayResolutionMana { .. }));
    choose_target(&mut g, Target::Card(bearer));
    pair(&mut g);
    assert_eq!(g.counter_count(adversary, CounterKind::PlusOne), 1);
    assert_eq!(
        (g.object_view(bearer).zone, g.object_view(strangler).zone),
        (Zone::PhasedOut, Zone::PhasedOut)
    );
    assert_eq!(g.state.stack.len(), 1);
    let mut returned = g.clone();
    returned.phase_in_for_untap(p.other());
    returned.record_control(returned.object_ref(bearer), p, None);
    returned.state_based_actions();
    assert_eq!(returned.object_view(strangler).zone, Zone::Graveyard);
    pair(&mut returned);
    assert_eq!(returned.actor(), Some(p));
    let object = returned.object_ref(bearer);
    act(&mut returned, Action::Sacrifice { object });
    settle(&mut returned);
    assert_eq!((life(&returned, p), life(&returned, p.other())), (19, 20));

    pair(&mut g);
    let missing = g.object_ref(bearer);
    reject(&mut g, Action::Sacrifice { object: missing });
    let object = g.object_ref(adversary);
    let choice = Action::Sacrifice { object };
    let start = g.snapshot();
    let mut indexed = g.clone();
    let index = indexed
        .legal_actions()
        .iter()
        .position(|a| *a == choice)
        .unwrap();
    indexed
        .apply_index(p.other(), indexed.revision(), index)
        .unwrap();
    act(&mut g, choice.clone());
    assert_eq!(g.snapshot(), indexed.snapshot());
    g.restore(&start).unwrap();
    act(&mut g, choice);
    settle(&mut g);
    assert_eq!(
        (
            g.object_view(adversary).zone,
            life(&g, p),
            life(&g, p.other())
        ),
        (Zone::Graveyard, 20, 19)
    );
}

#[test]
fn a_flail_copying_vengeful_strangler_returns_as_equipment_on_a_creature_or_unattached_for_a_walker()
 {
    let p = Player::P1;
    let mut g = scenario(p);
    let flail = put(&mut g, p.other(), "Dire Flail", Zone::Battlefield);
    let bear = put(&mut g, p.other(), "Bear Cub", Zone::Battlefield);
    let walker = put(&mut g, p.other(), "Ajani, Caller of the Pride", Zone::Hand);
    g.move_object(walker, Zone::Battlefield);
    let naga = put(&mut g, p, "Naga Fleshcrafter", Zone::Graveyard);
    let strangler = cast_named(&mut g, p, "Vengeful Strangler", None);
    settle(&mut g);

    let glyph = cast_named(&mut g, p, "Zoetic Glyph", Some(Target::Card(flail)));
    settle(&mut g);
    assert_eq!(stats(&g, flail), (5, 4));
    cast_named(&mut g, p, "Pack's Betrayal", Some(Target::Card(flail)));
    settle(&mut g);
    assert_eq!(
        (g.object_view(flail).owner, g.object_view(flail).controller),
        (p.other(), p)
    );

    act(&mut g, activation(naga, 0));
    choose_target(&mut g, Target::Card(strangler));
    pay(&mut g);
    settle(&mut g);
    assert_eq!(g.object_view(naga).zone, Zone::Exile);
    assert_eq!(g.object_view(flail).name, "Vengeful Strangler");
    assert!(g.keywords(flail).contains(Keywords::CANT_BLOCK));
    assert_eq!(g.object_view(glyph).zone, Zone::Graveyard);

    cast_named(&mut g, p, "Infernal Grasp", Some(Target::Card(flail)));
    pair(&mut g);
    assert_eq!(g.object_view(flail).zone, Zone::Graveyard);
    let corpse = g.object_ref(flail);
    assert!(!g.object_view(walker).is_creature());
    for (target, attached) in [(bear, true), (walker, false)] {
        let mut branch = g.clone();
        choose_target(&mut branch, Target::Card(target));
        settle(&mut branch);
        let back = branch.object_view(flail);
        assert_eq!(
            (back.zone, back.name),
            (Zone::Battlefield, "Dire Blunderbuss")
        );
        assert_ne!(branch.object_ref(flail), corpse);
        assert_eq!((back.owner, back.controller), (p.other(), p));
        assert!(branch.has_subtype(flail, "Equipment"));
        assert_eq!(back.attached_to, attached.then(|| branch.object_ref(bear)));
        assert_eq!(stats(&branch, bear), if attached { (5, 2) } else { (2, 2) });
        assert!(branch.on_battlefield(walker));
    }
}
