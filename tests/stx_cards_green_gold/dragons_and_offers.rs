use super::*;
use crate::support::{put, reject, scenario, stats};
fn attack(g: &mut Game, id: CardId) {
    reach(g, |g| g.state.pending == Pending::Attackers);
    act(g, Action::Attack { card: id });
    act(g, Action::FinishAttackers);
}
fn free(g: &Game, id: CardId, face: CastFace) -> Action {
    Action::CastExiledDuringResolution {
        object: g.object_ref(id),
        face,
    }
}
fn finish_free(g: &mut Game) {
    if matches!(g.state.pending, Pending::PayCosts { .. }) {
        pay(g);
    }
    if g.legal_actions().contains(&Action::FinishResolutionCasts) {
        act(g, Action::FinishResolutionCasts);
    }
    finish(g);
}

#[test]
fn the_current_attackers_power_sets_the_private_seven_card_free_cast_ceiling() {
    let p = Player::P1;
    let mut g = scenario(p);
    let dragon = put(&mut g, p, "Velomachus Lorehold", Zone::Hand);
    begin_cast(&mut g, dragon, None, None, &[]);
    finish(&mut g);
    assert!(
        g.keywords(dragon).contains(
            Keywords::HASTE
                .union(Keywords::FLYING)
                .union(Keywords::VIGILANCE)
        )
    );
    put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let cards = [
        "Hearth Elemental",
        "Divination",
        "Magma Opus",
        "Shivan Dragon",
        "Island",
        "Short Bow",
        "Grizzly Bears",
    ]
    .map(|n| put(&mut g, p, n, Zone::Library));
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    attack(&mut g, dragon);
    assert!(!g.object_view(dragon).tapped);
    let mut large = g.clone();
    let buff = put(&mut large, p, "Giant Growth", Zone::Hand);
    checked(&mut large, Action::TapMana { card: forest });
    begin_cast(&mut large, buff, None, None, &[Target::Card(dragon)]);
    reach(&mut large, |g| g.observe(p).library_cast_look.is_some());
    assert!(
        large
            .legal_actions()
            .contains(&free(&large, cards[2], CastFace::Normal))
    );
    reach(&mut g, |g| g.observe(p).library_cast_look.is_some());
    assert_eq!(g.observe(p).library_cast_look.unwrap().cards.len(), 7);
    assert!(g.observe(p.other()).library_cast_look.is_none());
    assert!(
        g.observe(p.other())
            .objects
            .iter()
            .all(|o| !cards.contains(&o.id))
    );
    for &id in &[cards[0], cards[2], cards[3], cards[4], cards[5], cards[6]] {
        let no = free(&g, id, CastFace::Normal);
        reject(&mut g, no);
    }
    let mut decline = g.clone();
    checked(&mut decline, Action::FinishResolutionCasts);
    finish(&mut decline);
    for id in cards {
        assert!(decline.state.players[p.index()].library[..7].contains(&id));
    }
    g.state.players[p.index()].mana = [0; 6];
    let action = free(&g, cards[0], CastFace::Adventure);
    checked(&mut g, action);
    finish_free(&mut g);
    assert_eq!(g.object_view(cards[0]).zone, Zone::Exile);
    assert_eq!(g.state.players[p.index()].cards_drawn_this_turn, 2);
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn doubling_entry_counters_and_the_optional_attack_form_apply_to_other_friendly_creatures_only() {
    let p = Player::P0;
    let mut g = scenario(p);
    let ally = put(&mut g, p, "Grizzly Bears", Zone::Battlefield);
    g.add_counter(ally, CounterKind::PlusOne, 2);
    g.add_counter(ally, CounterKind::Charge, 3);
    let enemy = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    let dragon = put(&mut g, p, "Tanazir Quandrix", Zone::Hand);
    begin_cast(&mut g, dragon, None, None, &[]);
    reach(&mut g, |g| {
        matches!(g.state.pending, Pending::Targets { .. })
    });
    reject(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(enemy),
        },
    );
    checked(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(ally),
        },
    );
    finish(&mut g);
    assert_eq!(g.counter_count(ally, CounterKind::PlusOne), 4);
    assert_eq!(g.counter_count(ally, CounterKind::Charge), 3);
    assert!(
        g.keywords(dragon)
            .contains(Keywords::FLYING.union(Keywords::TRAMPLE))
    );
    next_main(&mut g);
    next_main(&mut g);
    let forest = put(&mut g, p, "Forest", Zone::Battlefield);
    attack(&mut g, dragon);
    let buff = put(&mut g, p, "Giant Growth", Zone::Hand);
    checked(&mut g, Action::TapMana { card: forest });
    begin_cast(&mut g, buff, None, None, &[Target::Card(dragon)]);
    reach(&mut g, |g| {
        g.legal_actions()
            .contains(&Action::ChooseOptional { accept: true })
    });
    let mut no = g.clone();
    checked(&mut no, Action::ChooseOptional { accept: false });
    finish(&mut no);
    assert_eq!(stats(&no, ally), (6, 6));
    checked(&mut g, Action::ChooseOptional { accept: true });
    finish(&mut g);
    assert_eq!(stats(&g, ally), (11, 11));
    assert_eq!(stats(&g, dragon), (7, 7));
    assert_eq!(stats(&g, enemy), (3, 3));
    let late = put(&mut g, p, "Hill Giant", Zone::Battlefield);
    assert_eq!(stats(&g, late), (3, 3));
    next_main(&mut g);
    assert_eq!(stats(&g, ally), (6, 6));
}

#[test]
fn a_random_upkeep_allowance_requires_payment_reexiles_its_spell_and_lifelink_uses_damage_dealt() {
    let q = Player::P0;
    let p = q.other();
    let mut g = scenario(q);
    put(&mut g, p, "Radiant Scrollwielder", Zone::Battlefield);
    let a = put(&mut g, p, "Shock", Zone::Graveyard);
    let b = put(&mut g, p, "Shock", Zone::Graveyard);
    let wrong = put(&mut g, p, "Hill Giant", Zone::Graveyard);
    let foreign = put(&mut g, q, "Shock", Zone::Graveyard);
    next_main(&mut g);
    let rows = g.observe(p).paid_exile_allowances;
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    let object = row.objects[0];
    assert_eq!(row.objects.len(), 1);
    assert!([a, b].contains(&object.card));
    assert!(row.cast_then_exile);
    assert_eq!(g.object_view(wrong).zone, Zone::Graveyard);
    assert_eq!(g.object_view(foreign).zone, Zone::Graveyard);
    let cast = Action::AnnounceExileAllowance {
        object,
        allowance: row.id,
        face: CastFace::Normal,
        flash_surcharge: false,
    };
    reject(&mut g, cast.clone());
    let mut expired = g.clone();
    next_main(&mut expired);
    assert!(expired.observe(p).paid_exile_allowances.is_empty());
    g.state.players[p.index()].mana = [0, 0, 0, 1, 0, 0];
    checked(&mut g, cast);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(q),
        },
    );
    pay(&mut g);
    finish(&mut g);
    assert_eq!(g.object_view(object.card).zone, Zone::Exile);
    assert_eq!(
        (
            g.state.players[p.index()].life,
            g.state.players[q.index()].life
        ),
        (22, 18)
    );
    assert_eq!(g.state.players[p.index()].mana, [0; 6]);
}

#[test]
fn the_own_end_step_mills_the_top_card_and_the_graveyard_creature_is_exiled_before_a_spirit_appears()
 {
    let p = Player::P0;
    let mut root = scenario(p);
    let excavation = put(&mut root, p, "Lorehold Excavation", Zone::Battlefield);
    for (name, lives) in [("Mountain", (21, 20)), ("Hill Giant", (20, 19))] {
        let mut g = root.clone();
        let top = put(&mut g, p, name, Zone::Library);
        reach(&mut g, |g| {
            g.state.step == Step::End && g.state.pending == Pending::Priority
        });
        finish(&mut g);
        assert_eq!(g.object_view(top).zone, Zone::Graveyard);
        assert_eq!(
            (
                g.state.players[p.index()].life,
                g.state.players[p.other().index()].life
            ),
            lives
        );
    }
    let wrong = put(&mut root, p, "Shock", Zone::Graveyard);
    let foreign = put(&mut root, p.other(), "Hill Giant", Zone::Graveyard);
    root.state.players[p.index()].mana = [0, 0, 0, 0, 0, 5];
    reject(&mut root, ability(excavation, 0));
    let material = put(&mut root, p, "Grizzly Bears", Zone::Graveyard);
    act(&mut root, ability(excavation, 0));
    for id in [wrong, foreign] {
        let object = root.object_ref(id);
        reject(&mut root, Action::ChooseAdditionalCost { object });
    }
    let object = root.object_ref(material);
    checked(&mut root, Action::ChooseAdditionalCost { object });
    pay(&mut root);
    assert_eq!(root.object_view(material).zone, Zone::Exile);
    assert!(factory(&root, p, 5472).is_empty());
    finish(&mut root);
    let created = factory(&root, p, 5472);
    assert_eq!(created.len(), 1);
    assert_eq!(
        (created[0].power, created[0].toughness, created[0].tapped),
        (3, 2, true)
    );
}

#[test]
fn inherited_loyalty_uses_the_activating_walker_for_counters_colors_and_once_per_turn_limits() {
    let p = Player::P1;
    let mut g = scenario(p);
    let other = put(&mut g, p, "Lolth, Spider Queen", Zone::Battlefield);
    g.add_counter(other, CounterKind::Loyalty, 9);
    let enemy = put(&mut g, p.other(), "Mordenkainen", Zone::Battlefield);
    g.add_counter(enemy, CounterKind::Loyalty, 5);
    let donor = put(&mut g, p, "Kasmina, Enigma Sage", Zone::Hand);
    begin_cast(&mut g, donor, None, None, &[]);
    finish(&mut g);
    assert_eq!(g.counter_count(donor, CounterKind::Loyalty), 2);
    let grants = g.observe(p).inherited_abilities;
    let own: Vec<_> = grants
        .iter()
        .filter(|r| r.source.card == other && r.donor.card == donor)
        .collect();
    assert_eq!(own.len(), 3);
    assert!(
        !grants
            .iter()
            .any(|r| r.source.card == enemy || r.source.card == donor)
    );
    let cast = |slot| Action::AnnounceInheritedAbility {
        source: g.object_ref(other),
        slot,
        counter_payment: Counters::default(),
    };
    let abilities: Vec<_> = (0..3)
        .map(|i| cast(own.iter().find(|r| r.ability == i).unwrap().slot))
        .collect();
    let top = put(&mut g, p, "Shock", Zone::Library);
    let mut scry = g.clone();
    checked(&mut scry, abilities[0].clone());
    pay(&mut scry);
    resolve_top(&mut scry);
    checked(
        &mut scry,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    finish(&mut scry);
    assert_eq!(scry.counter_count(other, CounterKind::Loyalty), 11);
    assert_eq!(scry.counter_count(donor, CounterKind::Loyalty), 2);
    reject(&mut scry, abilities[1].clone());
    act(&mut scry, ability(donor, 1));
    act(&mut scry, Action::ChooseSourceCounterAmount { amount: 2 });
    pay(&mut scry);
    finish(&mut scry);
    assert_eq!(scry.object_view(donor).zone, Zone::Graveyard);
    let fractal = factory(&scry, p, 5347);
    assert_eq!(
        (fractal.len(), fractal[0].power, fractal[0].toughness),
        (1, 2, 2)
    );
    let mut minus = g.clone();
    act(&mut minus, abilities[1].clone());
    reject(&mut minus, Action::ChooseSourceCounterAmount { amount: 10 });
    checked(&mut minus, Action::ChooseSourceCounterAmount { amount: 3 });
    pay(&mut minus);
    finish(&mut minus);
    assert_eq!(minus.counter_count(other, CounterKind::Loyalty), 6);
    assert_eq!(factory(&minus, p, 5347)[0].power, 3);
    let eligible = put(&mut g, p, "Murder", Zone::Library);
    let off = put(&mut g, p, "Divination", Zone::Library);
    let creature = put(&mut g, p, "Vampire Spawn", Zone::Library);
    let target = put(&mut g, p.other(), "Hill Giant", Zone::Battlefield);
    act(&mut g, abilities[2].clone());
    pay(&mut g);
    resolve_top(&mut g);
    assert_eq!(g.counter_count(other, CounterKind::Loyalty), 1);
    assert!(g.observe(p.other()).search_choice.is_none());
    for card in [off, creature] {
        reject(&mut g, Action::ChooseSearch { card });
    }
    checked(&mut g, Action::ChooseSearch { card: eligible });
    act(&mut g, Action::FinishSearch);
    let mut no = g.clone();
    checked(&mut no, Action::FinishResolutionCasts);
    finish(&mut no);
    assert_eq!(no.object_view(eligible).zone, Zone::Exile);
    g.state.players[p.index()].mana = [0; 6];
    let offer = free(&g, eligible, CastFace::Normal);
    checked(&mut g, offer);
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Card(target),
        },
    );
    finish_free(&mut g);
    assert_eq!(g.object_view(eligible).zone, Zone::Graveyard);
    assert_eq!(g.object_view(target).zone, Zone::Graveyard);
}
