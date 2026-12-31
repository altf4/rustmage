//! Blue zone, type and library effects.
use crate::ogw_wu_support::*;

#[test]
fn tusks_preserves_artifact_type_and_counters_and_allows_a_later_flying_grant() {
    let mut g = scenario(P);
    let foe = put(&mut g, Q, "Ornithopter", Zone::Battlefield);
    g.add_counter(foe, CounterKind::PlusOne, 1);
    cast_from_hand(&mut g, "Gift of Tusks", Some(Target::Card(foe)));
    settle(&mut g);
    let body = g.object_view(foe);
    assert_eq!(
        (body.power, body.toughness, body.colors),
        (4, 4, colors::GREEN)
    );
    assert!(body.has_subtype("Elephant") && !body.has_subtype("Thopter"));
    assert_ne!(body.kinds & ARTIFACT_KIND, 0);
    assert!(!body.keywords.contains(Keywords::FLYING));
    cast_from_hand(&mut g, "Mighty Leap", Some(Target::Card(foe)));
    settle(&mut g);
    assert!(g.keywords(foe).contains(Keywords::FLYING));
    assert_eq!(stats(&g, foe), (6, 6));
    g.finish_cleanup();
    let original = g.object_view(foe);
    assert_eq!(
        (original.power, original.toughness, original.colors),
        (1, 3, 0)
    );
    assert!(original.has_subtype("Thopter") && !original.has_subtype("Elephant"));
    assert!(original.keywords.contains(Keywords::FLYING));
}

#[test]
fn alignment_has_hexproof_scries_privately_and_can_reveal_the_entire_hand_to_win() {
    let mut g = scenario(Q);
    let name = "Hedron Alignment";
    let source = cast_from_hand(&mut g, name, None);
    settle(&mut g);
    assert!(g.keywords(source).contains(Keywords::HEXPROOF));
    let top = put(&mut g, Q, "Shock", Zone::Library);
    g.state.players[1].mana = [0, 1, 0, 0, 0, 1];
    act(&mut g, activate(source));
    pay(&mut g);
    passes(&mut g);
    assert_eq!(g.state.players[1].mana, [0; 6]);
    assert!(g.observe(P).library_choice.is_none());
    assert_eq!(g.observe(Q).library_choice.unwrap().remaining.len(), 1);
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    settle(&mut g);
    assert_eq!(g.state.players[1].library[0], top);
    let [hand, _, exiled] =
        [Zone::Hand, Zone::Graveyard, Zone::Exile].map(|zone| named(&mut g, Q, name, zone));
    let other = put(&mut g, Q, "Island", Zone::Hand);
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    passes(&mut g);
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    assert!(decline.observe(P).known_hand.is_empty());
    assert_eq!(decline.outcome(), None);
    let mut hidden = g.clone();
    hidden.remember_face_down_exile(hidden.object_ref(exiled), 1 << Q.index(), None);
    for (world, expected) in [(&mut hidden, None), (&mut g, Some(Outcome::Winner(Q)))] {
        branch(world, Action::ChooseOptional { accept: true });
        assert_eq!(world.outcome(), expected);
        let known = world.observe(P).known_hand;
        for id in [hand, other] {
            assert!(known.contains(&world.object_ref(id)));
        }
    }
}

#[test]
fn jace_draws_three_discards_two_then_scries_for_walkers_still_present_at_resolution() {
    let mut g = scenario(P);
    let [keep, a, b] =
        ["Island", "Bear Cub", "Plains"].map(|name| put(&mut g, P, name, Zone::Library));
    cast_from_hand(&mut g, "Oath of Jace", None);
    passes(&mut g);
    passes(&mut g);
    assert_eq!(g.hand_count(P), 3);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 3);
    assert!(
        g.observe(Q)
            .objects
            .iter()
            .all(|o| ![keep, a, b].contains(&o.id))
    );
    act(&mut g, Action::Discard { card: a });
    reject(&mut g, Action::Discard { card: a });
    act(&mut g, Action::Discard { card: b });
    settle(&mut g);
    assert_eq!(g.object_view(keep).zone, Zone::Hand);
    for id in [a, b] {
        assert_eq!(g.object_view(id).zone, Zone::Graveyard);
    }
    let walkers = ["Jace, Wielder of Mysteries", "Jace, Arcane Strategist"].map(|name| {
        let id = put(&mut g, P, name, Zone::Battlefield);
        g.add_counter(id, CounterKind::Loyalty, 4);
        id
    });
    let enemy = put(&mut g, Q, "Jace, Arcane Strategist", Zone::Battlefield);
    g.add_counter(enemy, CounterKind::Loyalty, 4);
    let [second, top] = ["Mountain", "Island"].map(|name| put(&mut g, P, name, Zone::Library));
    g.begin_step(Step::Upkeep);
    g.prepare_triggers();
    let mut none = g.clone();
    for id in walkers {
        none.move_object(id, Zone::Graveyard);
    }
    settle(&mut none);
    assert!(none.observe(P).library_choice.is_none());
    passes(&mut g);
    assert_eq!(g.observe(P).library_choice.unwrap().remaining.len(), 2);
    assert!(g.observe(Q).library_choice.is_none());
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: top,
            destination: LibraryDestination::Bottom,
        },
    );
    act(
        &mut g,
        Action::ArrangeLibrary {
            card: second,
            destination: LibraryDestination::Top,
        },
    );
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(second));
    assert_eq!(g.state.players[0].library[0], top);
}

#[test]
fn waters_requires_a_player_even_for_zero_creatures_and_checks_each_group_independently() {
    let mut g = scenario(P);
    let own = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let borrowed = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    g.record_control(g.object_ref(borrowed), Q, None);
    let foe = put(&mut g, Q, "Bear Cub", Zone::Battlefield);
    let card = named(&mut g, P, "Roiling Waters", Zone::Hand);
    act(&mut g, Action::AnnounceCast { card });
    reject(&mut g, target(own));
    let mut zero = g.clone();
    act(&mut zero, Action::FinishTargets);
    reject(&mut zero, Action::FinishTargets);
    act(
        &mut zero,
        Action::ChooseTarget {
            target: Target::Player(P),
        },
    );
    finish_targets(&mut zero);
    pay(&mut zero);
    settle(&mut zero);
    assert_eq!(zero.hand_count(P), 2);
    assert!(zero.on_battlefield(foe));
    act(&mut g, target(foe));
    reject(&mut g, target(foe));
    act(&mut g, target(borrowed));
    act(
        &mut g,
        Action::ChooseTarget {
            target: Target::Player(Q),
        },
    );
    finish_targets(&mut g);
    pay(&mut g);
    let mut partial = g.clone();
    partial.move_object(foe, Zone::Exile);
    settle(&mut partial);
    assert_eq!(partial.object_view(borrowed).zone, Zone::Hand);
    assert_eq!(partial.hand_count(P), 1);
    assert_eq!(partial.hand_count(Q), 2);
    put(&mut g, Q, "Leyline of Sanctity", Zone::Battlefield);
    settle(&mut g);
    assert_eq!(g.state.players[1].cards_drawn_this_turn, 0);
    assert_eq!(g.state.players[0].cards_drawn_this_turn, 0);
    assert_eq!(g.hand_count(Q), 1);
    assert_eq!(g.hand_count(P), 1);
}

#[test]
fn sweep_lets_the_caster_choose_the_owners_library_only_for_a_live_attacker() {
    let mut g = scenario(P);
    let attacker = put(&mut g, P, "Hill Giant", Zone::Battlefield);
    let idle = put(&mut g, P, "Bear Cub", Zone::Battlefield);
    attack(&mut g, &[attacker]);
    act(&mut g, Action::Pass);
    g.state.players[1].mana = [0, 1, 0, 0, 0, 2];
    let mut normal = g.clone();
    cast_from_hand(&mut normal, "Sweep Away", Some(Target::Card(idle)));
    settle(&mut normal);
    assert_eq!(normal.object_view(idle).zone, Zone::Hand);
    cast_from_hand(&mut g, "Sweep Away", Some(Target::Card(attacker)));
    let mut safe = g.clone();
    safe.remove_from_combat(attacker, safe.object_ref(attacker));
    settle(&mut safe);
    assert_eq!(safe.object_view(attacker).zone, Zone::Hand);
    passes(&mut g);
    assert_eq!(g.actor(), Some(Q));
    let mut decline = g.clone();
    act(&mut decline, Action::ChooseOptional { accept: false });
    settle(&mut decline);
    assert_eq!(decline.object_view(attacker).zone, Zone::Hand);
    branch(&mut g, Action::ChooseOptional { accept: true });
    settle(&mut g);
    assert_eq!(g.top_library_card(P), Some(attacker));
    assert_eq!(g.hand_count(P), 0);
}
